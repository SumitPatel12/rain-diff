mod common;

use common::TestServer;
use rain_comments::SessionFile;
use rain_core::EventKind;
use rain_server::ServerOptions;
use serde_json::{Value, json};
use std::time::Duration;

const APPROVE: &str = r#"{"verdict":"approve"}"#;

fn keyed(t: &TestServer, path: &str, key: &str, body: &str) -> (u16, Value) {
    let mut response = t
        .agent
        .post(t.url(path))
        .header("Content-Type", "application/json")
        .header("Idempotency-Key", key)
        .send(body)
        .unwrap();
    (
        response.status().as_u16(),
        serde_json::from_str(&response.body_mut().read_to_string().unwrap()).unwrap(),
    )
}

#[test]
fn concurrent_retries_and_a_restart_submit_one_round() {
    let dir = std::env::temp_dir().join(format!("rain-receipts-{}", std::process::id()));
    let file = dir.join("review.json");
    let open = || {
        common::serve(
            ServerOptions {
                session_file: Some(file.clone()),
                ..Default::default()
            },
            Duration::from_secs(10),
        )
    };
    let t = open();
    let send = |t: &TestServer| keyed(t, "/api/review", "round-1", APPROVE);
    let expected = (200, json!({"success":true,"round":1}));
    let gate = std::sync::Barrier::new(8);
    std::thread::scope(|workers| {
        for _ in 0..8 {
            workers.spawn(|| {
                gate.wait();
                assert_eq!(send(&t), expected);
            });
        }
    });
    assert_eq!(t.shared.events_since(0, &[EventKind::Submitted]).len(), 1);
    assert_eq!(t.shared.lock().rounds.len(), 1);
    assert_eq!(keyed(&t, "/api/review", "round-1", r#"{"verdict":"comment"}"#).0, 409);
    assert_eq!(keyed(&t, "/api/review?other=1", "round-1", APPROVE).0, 409);
    drop(t);
    let t = open();
    *t.shared.lock() = SessionFile::load(&file).unwrap();
    assert_eq!(send(&t), expected);
    assert_eq!(t.shared.event_seq(), 0);
    assert_eq!(t.shared.lock().rounds.len(), 1);
    drop(t);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_retry_after_storage_recovers_persists_without_reapplying() {
    let dir = std::env::temp_dir().join(format!("rain-save-retry-{}", std::process::id()));
    let file = dir.join("review.json");
    let t = common::serve(
        ServerOptions {
            session_file: Some(file.clone()),
            ..Default::default()
        },
        Duration::from_secs(10),
    );
    std::fs::create_dir_all(&file).unwrap();
    let submit = || keyed(&t, "/api/review", "retry", APPROVE);
    assert_eq!(submit().0, 503);
    assert_eq!(t.shared.lock().rounds.len(), 1);
    std::fs::remove_dir(&file).unwrap();
    assert_eq!(submit(), (200, json!({"success":true,"round":1})));
    assert_eq!(SessionFile::load(&file).unwrap().rounds.len(), 1);
    assert_eq!(t.shared.event_seq(), 1);
    drop(t);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn invalid_requests_do_not_consume_keys_and_retention_is_bounded() {
    let t = common::serve(Default::default(), Duration::from_secs(10));
    assert_eq!(keyed(&t, "/api/review", "a", "{}").0, 400);
    assert_eq!(keyed(&t, "/api/review", "a", APPROVE).0, 200);
    assert_eq!(keyed(&t, "/api/reload", "a", "{}").0, 400);
    assert_eq!(keyed(&t, "/api/review", &"x".repeat(129), APPROVE).0, 400);
    let body = common::read("difit/import.json");
    let import = || keyed(&t, "/api/comment-imports", "import", &body);
    let first = import();
    assert_eq!(first.0, 200);
    let head = t.shared.event_seq();
    assert_eq!(import(), first);
    assert_eq!(t.shared.event_seq(), head);
    assert_eq!(keyed(&t, "/api/review", "import", APPROVE).0, 409);
    for i in 0..128 {
        assert_eq!(keyed(&t, "/api/review", &format!("key-{i}"), APPROVE).0, 200);
    }
    let s = t.shared.lock();
    assert_eq!(s.receipts.len(), 128);
    assert_eq!(s.receipts.front().unwrap().key, "key-0");
}

#[test]
fn keyed_comments_omit_thread_history_and_bind_the_callers_trust() {
    let t = common::serve(Default::default(), Duration::from_secs(10));
    let body = r#"{"threads":[]}"#;
    let first = keyed(&t, "/api/comments", "empty", body);
    assert_eq!(first.0, 200);
    assert!(first.1.get("threads").is_none());
    assert_eq!(keyed(&t, "/api/comments", "empty", body), first);
    assert!(t.send("POST", "/api/comments", body).1["threads"].is_array());
    let other = t
        .agent
        .post(t.url("/api/comments"))
        .header("Content-Type", "application/json")
        .header("Idempotency-Key", "empty")
        .header(rain_server::TOKEN_HEADER, &t.server.token)
        .send(body)
        .unwrap();
    assert_eq!(other.status().as_u16(), 409);
}

#[test]
fn retrying_an_addressed_comment_preserves_a_later_reopen() {
    let t = common::serve(Default::default(), Duration::from_secs(10));
    let thread = r#"{"type":"thread","id":"a/b%20c","filePath":"a.rs","position":{"side":"new","line":1},"body":"why?"}"#;
    assert_eq!(t.send("POST", "/api/comment-imports", thread).0, 200);
    let path = "/api/comments/a%2Fb%2520c/state";
    let address = || keyed(&t, path, "address", r#"{"state":"addressed","sha":" abc123 ","author":" Pat "}"#);
    let first = address();
    assert_eq!(first.0, 200);
    assert_eq!(t.send("POST", path, r#"{"state":"open"}"#).0, 200);
    assert_eq!(address(), first);
    assert_eq!(t.shared.lock().threads[0].state, rain_core::ThreadState::Open);
    let events = t.shared.events_since(0, &[EventKind::State]);
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].author.as_deref(), Some("Pat"));
    assert_eq!(events[0].data["sha"], "abc123");
}

#[test]
fn overloaded_windows_reject_navigation_but_keep_controls() {
    let t = common::serve(Default::default(), Duration::from_secs(10));
    for _ in 0..64 {
        assert!(t.shared.push_request(rain_core::UiRequest::GotoThread("t".into())));
    }
    assert_eq!(t.send("POST", "/api/goto", r#"{"path":"a.rs"}"#).0, 503);
    assert_eq!(t.send("POST", "/api/highlight", r#"{"path":"a.rs","lines":[1,2]}"#).0, 503);
    for _ in 0..4 {
        assert_eq!(t.send("POST", "/api/reload", "{}").0, 200);
    }
    assert_eq!(t.shared.take_controls(), [rain_core::UiRequest::Reload]);
    assert_eq!(t.shared.take_requests().len(), 64);
}

#[test]
fn initialization_owns_the_file_and_a_failed_open_releases_it() {
    let dir = std::env::temp_dir().join(format!("rain-init-lock-{}", std::process::id()));
    let file = dir.join("review.json");
    let lock = rain_server::lock_path(&file);
    let open = |init| {
        rain_server::start_initialized(
            Default::default(),
            ServerOptions {
                session_file: Some(file.clone()),
                ..Default::default()
            },
            init,
        )
    };
    let init = |read_only: bool| {
        assert!(!read_only);
        assert!(lock.exists());
        Err(std::io::Error::other("injected initialization failure"))
    };
    assert!(open(init).is_err());
    assert!(!lock.exists());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn delete_replay_succeeds_even_after_the_note_is_gone() {
    let t = common::serve(Default::default(), Duration::from_secs(10));
    let (status, added) = keyed(&t, "/api/notes", "add", r#"{"kind":"story","body":"later"}"#);
    assert_eq!(status, 200);
    let path = format!("/api/notes/{}", added["ids"][0].as_str().unwrap());
    let delete = || {
        let mut r = t.agent.delete(t.url(&path)).header("Idempotency-Key", "remove").call().unwrap();
        (r.status().as_u16(), r.body_mut().read_to_string().unwrap())
    };
    let first = delete();
    assert_eq!(first.0, 200);
    let seq = t.shared.event_seq();
    assert_eq!(delete(), first);
    assert_eq!(seq, t.shared.event_seq());
    assert_eq!(t.send("DELETE", &path, "").0, 404);
}

#[test]
fn large_keyed_responses_are_compact_on_both_attempts() {
    let t = common::serve(Default::default(), Duration::from_secs(10));
    let body = json!({"type":"reply","body":"a","threadId":"z".repeat(9000)}).to_string();
    let send = || keyed(&t, "/api/comment-imports", "missing", &body);
    let first = send();
    assert_eq!(first.0, 200);
    assert_eq!(first.1["responseOmitted"], true);
    assert_eq!(send(), first);
    assert!(t.shared.lock().receipts[0].response.len() < 128);
}

#[test]
fn concurrent_brief_events_follow_mutation_order() {
    let t = common::serve(Default::default(), Duration::from_secs(10));
    let gate = std::sync::Barrier::new(8);
    std::thread::scope(|workers| {
        for _ in 0..8 {
            workers.spawn(|| {
                let body = common::read("brief/sample.json");
                gate.wait();
                assert_eq!(t.send("PUT", "/api/brief", &body).0, 200);
            });
        }
    });
    let events = t.shared.events_since(0, &[EventKind::Brief]);
    let versions: Vec<_> = events.iter().map(|e| e.data["briefVersion"].as_u64().unwrap()).collect();
    assert_eq!(versions, (1..=8).collect::<Vec<_>>());
}
