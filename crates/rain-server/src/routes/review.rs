//! `GET /api/review`, `GET /api/review/:n`, `POST /api/review`: finished review rounds.

use rain_core::{EventKind, Verdict};
use serde_json::{Value, json};
use tiny_http::Method;

use super::events::push;
use crate::{Ctx, Reply, Req, error, value};

pub(crate) fn route(ctx: &Ctx, r: &Req) -> Option<Reply> {
    Some(match (r.method, r.path) {
        (Method::Get, "/api/review") => {
            let s = ctx.shared.lock();
            value(200, &json!({ "round": s.round(), "rounds": s.rounds }))
        }
        (Method::Get, p) if p.starts_with("/api/review/") => {
            let n = p["/api/review/".len()..].parse::<u32>().ok();
            let s = ctx.shared.lock();
            match n.and_then(|n| s.rounds.iter().find(|r| r.n == n)) {
                Some(round) => value(200, round),
                None => error(404, &format!("No review round {}", &p["/api/review/".len()..])),
            }
        }
        (Method::Post, "/api/review") => post(ctx, r.body),
        _ => return None,
    })
}

/// `{"verdict","summary"?,"target"?}` → appends a round; Finish review from the API. `target`
/// is the sha the reviewer read: 409 when the session has loaded another since, as the dialog
/// refuses after a reload.
fn post(ctx: &Ctx, body: &str) -> Reply {
    let Ok(Value::Object(o)) = serde_json::from_str::<Value>(body) else {
        return error(400, "Invalid review data");
    };
    let Some(verdict) = o.get("verdict").and_then(|v| serde_json::from_value::<Verdict>(v.clone()).ok()) else {
        return error(400, "Invalid review field: verdict");
    };
    let summary = o.get("summary").and_then(Value::as_str).unwrap_or_default().to_owned();
    let expected = match o.get("target") {
        None | Some(Value::Null) => None,
        Some(Value::String(t)) if !t.is_empty() => Some(t.clone()),
        Some(_) => return error(400, "Invalid review field: target"),
    };
    let mut s = ctx.shared.lock();
    if let Some(t) = expected
        && !s.repos.iter().any(|r| r.target.starts_with(&t))
    {
        let now: Vec<&str> = s.repos.iter().map(|r| r.target.as_str()).collect();
        return error(
            409,
            &format!(
                "The diff was reloaded since {t} (now at {}); read what changed and finish again",
                now.join(", ")
            ),
        );
    }
    let accepted = s.accepted.clone();
    let n = rain_comments::ops::submit_review(&mut s, verdict, summary, accepted);
    let saved = ctx.save(&s);
    drop(s);
    ctx.write(saved);
    push(ctx, EventKind::Submitted, None, None, json!({ "round": n, "verdict": verdict }));
    ctx.shared.notify();
    value(200, &json!({ "success": true, "round": n }))
}
