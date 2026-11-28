//! `rain https://github.com/<owner>/<repo>/pull/<n>`: the pull request's head against its base,
//! fetched into the clone Rain runs in, with its review threads, replies, conversation and
//! review summaries imported. `gh` does the talking, logged in as the user; its calls run side
//! by side, and the fetch is skipped when both commits are already there.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};

use crate::args::OpenArgs;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrRef {
    pub owner: String,
    pub repo: String,
    pub number: u64,
}

/// `https://github.com/o/r/pull/12`, with or without the scheme, a trailing `/files` or a `#…`.
pub fn parse_pr_url(s: &str) -> Option<PrRef> {
    let s = s.trim();
    let rest = s.strip_prefix("https://").or_else(|| s.strip_prefix("http://")).unwrap_or(s);
    let rest = rest.strip_prefix("www.").unwrap_or(rest).strip_prefix("github.com/")?;
    let rest = rest.split(['?', '#']).next()?;
    let mut parts = rest.split('/');
    let (owner, repo, pull, n) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
    let ok = |p: &str| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
    (ok(owner) && ok(repo) && pull == "pull").then_some(())?;
    Some(PrRef {
        owner: owner.to_owned(),
        repo: repo.to_owned(),
        number: n.parse().ok().filter(|n| *n > 0)?,
    })
}

/// When `o.target` is a pull request link: the target and base become its head and base commits
/// (compared from their merge base, as GitHub shows it), the session defaults to
/// `<repo>-pr-<n>`, and its comments join `o.comments`. Anything else passes through.
pub fn resolve(mut o: OpenArgs) -> Result<OpenArgs, String> {
    let Some(pr) = o.target.as_deref().and_then(parse_pr_url) else {
        return Ok(o);
    };
    if o.base.is_some() {
        return Err("A pull request link brings its own base; drop the second revision".into());
    }
    let dir = o.repos.first().cloned().unwrap_or_else(|| PathBuf::from("."));
    let remote = remote_for(&dir, &pr)?;
    let api = format!("repos/{}/{}", pr.owner, pr.repo);
    let n = pr.number;
    let (head, base, imports) = std::thread::scope(|sc| {
        let comments = sc.spawn(|| gh_pages(&format!("{api}/pulls/{n}/comments?per_page=100")));
        let issue = sc.spawn(|| gh_pages(&format!("{api}/issues/{n}/comments?per_page=100")));
        let reviews = sc.spawn(|| gh_pages(&format!("{api}/pulls/{n}/reviews?per_page=100")));
        let me = sc.spawn(gh_login);
        let pull = match gh_json(&format!("{api}/pulls/{n}")) {
            Ok(pull) => pull,
            Err(why) => {
                eprintln!("Warning: {why}");
                eprintln!("Rain: opening {} without its GitHub comments", pr_name(&pr));
                let (head, base) = fetch_without_gh(&dir, &remote, n)?;
                return Ok((head, base, Vec::new()));
            }
        };
        let sha = |side: &str| pull[side]["sha"].as_str().map(str::to_owned);
        let (Some(head), Some(base)) = (sha("head"), sha("base")) else {
            return Err(format!("GitHub sent no head or base for {}", pr_name(&pr)));
        };
        let base_ref = pull["base"]["ref"].as_str().unwrap_or_default().to_owned();
        fetch(&dir, &remote, n, &base_ref, &head, &base)?;
        let list = |h: std::thread::ScopedJoinHandle<'_, Result<Vec<Value>, String>>| match h.join() {
            Ok(Ok(v)) => v,
            Ok(Err(why)) => {
                eprintln!("Warning: {why}; those comments are left out");
                Vec::new()
            }
            Err(_) => Vec::new(),
        };
        let (comments, issue, reviews) = (list(comments), list(issue), list(reviews));
        let me = me.join().ok().flatten();
        Ok((head, base, to_imports(&comments, &issue, &reviews, me.as_deref())))
    })?;
    o.target = Some(head);
    o.base = Some(base);
    o.merge_base = true;
    o.session.get_or_insert_with(|| format!("{}-pr-{n}", pr.repo));
    if !imports.is_empty() {
        o.comments.push(Value::Array(imports).to_string());
    }
    Ok(o)
}

fn pr_name(pr: &PrRef) -> String {
    format!("{}/{}#{}", pr.owner, pr.repo, pr.number)
}

fn gh(args: &[&str]) -> Result<Vec<u8>, String> {
    let out = Command::new("gh")
        .args(args)
        .output()
        .map_err(|_| "Opening a pull request needs the GitHub CLI: install gh and run gh auth login".to_owned())?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!("gh {}: {}", args.join(" "), err.trim()));
    }
    Ok(out.stdout)
}

fn gh_json(path: &str) -> Result<Value, String> {
    serde_json::from_slice(&gh(&["api", path])?).map_err(|e| format!("gh api {path}: {e}"))
}

/// Every page of a list: `--paginate` prints one JSON array per page, back to back.
fn gh_pages(path: &str) -> Result<Vec<Value>, String> {
    let out = gh(&["api", "--paginate", path])?;
    let mut all = Vec::new();
    for page in serde_json::Deserializer::from_slice(&out).into_iter::<Vec<Value>>() {
        all.extend(page.map_err(|e| format!("gh api {path}: {e}"))?);
    }
    Ok(all)
}

/// The logged-in user's login, so their comments come in as their own.
pub fn gh_login() -> Option<String> {
    let out = gh(&["api", "user", "--jq", ".login"]).ok()?;
    let login = String::from_utf8(out).ok()?.trim().to_owned();
    (!login.is_empty()).then_some(login)
}

fn git(dir: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .map_err(|e| format!("git: {e}"))?;
    if !out.status.success() {
        return Err(format!("git {}: {}", args.join(" "), String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(out.stdout)
}

/// The remote of the clone at `dir` that is `pr`'s repository.
fn remote_for(dir: &Path, pr: &PrRef) -> Result<String, String> {
    let list = String::from_utf8_lossy(&git(dir, &["remote", "-v"])?).into_owned();
    list.lines()
        .find_map(|l| {
            let mut f = l.split_whitespace();
            let (name, url) = (f.next()?, f.next()?);
            is_repo_url(url, pr).then(|| name.to_owned())
        })
        .ok_or_else(|| {
            format!(
                "{} is not a clone of {}/{}: run Rain inside one, or pass --repo <dir>",
                dir.display(),
                pr.owner,
                pr.repo
            )
        })
}

/// `git@github.com:o/r.git`, `https://github.com/o/r(.git)`, `ssh://git@github.com/o/r`.
fn is_repo_url(url: &str, pr: &PrRef) -> bool {
    let lower = url.to_ascii_lowercase();
    let Some(at) = lower.find("github.com") else { return false };
    let path = lower[at + "github.com".len()..].trim_start_matches([':', '/']);
    let path = path.strip_suffix(".git").unwrap_or(path).trim_end_matches('/');
    path == format!("{}/{}", pr.owner, pr.repo).to_ascii_lowercase()
}

fn has_commit(dir: &Path, sha: &str) -> bool {
    git(dir, &["cat-file", "-e", &format!("{sha}^{{commit}}")]).is_ok()
}

/// Brings the head and base commits into the clone, under `refs/rain/pr/<n>/` so they stay
/// reachable; nothing when both are already there.
fn fetch(dir: &Path, remote: &str, n: u64, base_ref: &str, head: &str, base: &str) -> Result<(), String> {
    if has_commit(dir, head) && has_commit(dir, base) {
        return Ok(());
    }
    let mut refs = vec![format!("+refs/pull/{n}/head:refs/rain/pr/{n}/head")];
    if !base_ref.is_empty() {
        refs.push(format!("+refs/heads/{base_ref}:refs/rain/pr/{n}/base"));
    }
    let mut args = vec!["fetch", "--quiet", "--no-tags", remote];
    args.extend(refs.iter().map(String::as_str));
    git(dir, &args)?;
    if !has_commit(dir, base) {
        git(dir, &["fetch", "--quiet", "--no-tags", remote, base])?;
    }
    Ok(())
}

/// Without `gh`: the head from GitHub's `pull/<n>/head`, which any clone can fetch, against
/// the remote's default branch.
fn fetch_without_gh(dir: &Path, remote: &str, n: u64) -> Result<(String, String), String> {
    let head_ref = format!("refs/rain/pr/{n}/head");
    git(
        dir,
        &["fetch", "--quiet", "--no-tags", remote, &format!("+refs/pull/{n}/head:{head_ref}")],
    )?;
    let local = git(dir, &["symbolic-ref", "--quiet", &format!("refs/remotes/{remote}/HEAD")])
        .ok()
        .and_then(|o| String::from_utf8(o).ok())
        .map(|s| s.trim().to_owned());
    let base_ref = match local {
        Some(r) if !r.is_empty() => r,
        _ => {
            let out = String::from_utf8_lossy(&git(dir, &["ls-remote", "--symref", remote, "HEAD"])?).into_owned();
            let branch = out
                .lines()
                .find_map(|l| l.strip_prefix("ref: ")?.split_whitespace().next().map(str::to_owned))
                .ok_or_else(|| format!("{remote} names no default branch to compare the pull request with"))?;
            let r = format!("refs/rain/pr/{n}/base");
            git(dir, &["fetch", "--quiet", "--no-tags", remote, &format!("+{branch}:{r}")])?;
            r
        }
    };
    let sha = |r: &str| -> Result<String, String> {
        Ok(String::from_utf8_lossy(&git(dir, &["rev-parse", &format!("{r}^{{commit}}")])?)
            .trim()
            .to_owned())
    };
    Ok((sha(&head_ref)?, sha(&base_ref)?))
}

/// GitHub's `2024-05-01T10:00:00Z` as Rain stores times: `2024-05-01T10:00:00.000Z`.
fn rain_time(t: Option<&str>) -> Option<String> {
    let t = t?;
    Some(match t.strip_suffix('Z') {
        Some(head) if !head.contains('.') => format!("{head}.000Z"),
        _ => t.to_owned(),
    })
}

/// Someone else's comments sign as `@login`; the user's own carry no author, as Rain's do.
fn author(c: &Value, me: Option<&str>) -> Option<String> {
    let login = c["user"]["login"].as_str()?;
    (Some(login) != me).then(|| format!("@{login}"))
}

/// The lines a review comment is on, as `diff_hunk` ends with them, without the diff's marks.
fn snapshot(hunk: &str, left: bool, lines: u32) -> Option<String> {
    let keep = |l: &&str| l.starts_with(' ') || l.starts_with(if left { '-' } else { '+' });
    let mut got: Vec<&str> = hunk
        .lines()
        .rev()
        .take_while(|l| !l.starts_with("@@"))
        .filter(keep)
        .take(lines as usize)
        .map(|l| &l[1..])
        .collect();
    got.reverse();
    (!got.is_empty()).then(|| got.join("\n"))
}

fn base(kind: &str, id: String, body: &str, c: &Value, me: Option<&str>) -> Value {
    let mut v = json!({ "type": kind, "id": id, "body": body.trim() });
    if let Some(a) = author(c, me) {
        v["author"] = json!(a);
    }
    if let Some(t) = rain_time(c["created_at"].as_str().or(c["submitted_at"].as_str())) {
        v["createdAt"] = json!(t);
        v["updatedAt"] = json!(rain_time(c["updated_at"].as_str()).unwrap_or(t));
    }
    v
}

fn pr_level(mut v: Value) -> Value {
    v["filePath"] = json!(rain_core::comments::PR_PATH);
    v["position"] = json!({ "side": "new", "line": 1 });
    v["target"] = json!({ "kind": "pr" });
    v
}

/// The imports for a pull request's review comments (threads, then their replies, oldest
/// first), its conversation and the reviews that say something, with `gh-` ids so opening it
/// again adds only what is new.
pub fn to_imports(comments: &[Value], issue: &[Value], reviews: &[Value], me: Option<&str>) -> Vec<Value> {
    let mut sorted: Vec<&Value> = comments.iter().collect();
    sorted.sort_by(|a, b| a["created_at"].as_str().cmp(&b["created_at"].as_str()));
    let id = |c: &Value| c["id"].as_u64();
    let mut root_of: HashMap<u64, u64> = HashMap::new();
    let (mut threads, mut replies) = (Vec::new(), Vec::new());
    for c in sorted {
        let (Some(cid), Some(body)) = (id(c), c["body"].as_str().filter(|b| !b.trim().is_empty())) else {
            continue;
        };
        if let Some(parent) = c["in_reply_to_id"].as_u64() {
            let root = root_of.get(&parent).copied().unwrap_or(parent);
            root_of.insert(cid, root);
            let mut v = base("reply", format!("gh-{cid}"), body, c, me);
            v["threadId"] = json!(format!("gh-{root}"));
            replies.push(v);
            continue;
        }
        root_of.insert(cid, cid);
        let Some(path) = c["path"].as_str() else { continue };
        let mut v = base("thread", format!("gh-{cid}"), body, c, me);
        v["filePath"] = json!(path);
        if c["subject_type"].as_str() == Some("file") {
            v["position"] = json!({ "side": "new", "line": 1 });
            v["target"] = json!({ "kind": "file" });
            threads.push(v);
            continue;
        }
        let (line, start) = match c["line"].as_u64() {
            Some(l) => (l, c["start_line"].as_u64()),
            None => match c["original_line"].as_u64() {
                Some(l) => (l, c["original_start_line"].as_u64()),
                None => continue,
            },
        };
        let left = c["side"].as_str() == Some("LEFT");
        let start = start.filter(|s| *s < line).unwrap_or(line);
        v["position"] = if start == line {
            json!({ "side": if left { "old" } else { "new" }, "line": line })
        } else {
            json!({ "side": if left { "old" } else { "new" }, "line": { "start": start, "end": line } })
        };
        if let Some(text) = c["diff_hunk"].as_str().and_then(|h| snapshot(h, left, (line - start + 1) as u32)) {
            v["codeSnapshot"] = json!({ "content": text });
        }
        threads.push(v);
    }
    for c in issue {
        if let (Some(cid), Some(body)) = (id(c), c["body"].as_str().filter(|b| !b.trim().is_empty())) {
            threads.push(pr_level(base("thread", format!("gh-i{cid}"), body, c, me)));
        }
    }
    for r in reviews {
        let (Some(rid), Some(body)) = (id(r), r["body"].as_str().filter(|b| !b.trim().is_empty())) else {
            continue;
        };
        let said = match r["state"].as_str() {
            Some("APPROVED") => format!("**Approved.** {}", body.trim()),
            Some("CHANGES_REQUESTED") => format!("**Changes requested.** {}", body.trim()),
            _ => body.to_owned(),
        };
        threads.push(pr_level(base("thread", format!("gh-r{rid}"), &said, r, me)));
    }
    threads.extend(replies);
    threads
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pull_request_links_parse_and_others_do_not() {
        let want = PrRef {
            owner: "SumitPatel12".into(),
            repo: "rain-diff".into(),
            number: 42,
        };
        for s in [
            "https://github.com/SumitPatel12/rain-diff/pull/42",
            "https://github.com/SumitPatel12/rain-diff/pull/42/files",
            "github.com/SumitPatel12/rain-diff/pull/42#discussion_r1",
            "http://www.github.com/SumitPatel12/rain-diff/pull/42?w=1",
        ] {
            assert_eq!(parse_pr_url(s).as_ref(), Some(&want), "{s}");
        }
        for s in [
            "HEAD",
            "origin/main",
            "https://github.com/o/r/issues/4",
            "https://gitlab.com/o/r/pull/4",
            "https://github.com/o/r/pull/0",
            "https://github.com/o/r/pull/x",
        ] {
            assert_eq!(parse_pr_url(s), None, "{s}");
        }
    }

    #[test]
    fn remotes_match_by_owner_and_repo_in_any_url_form() {
        let pr = parse_pr_url("https://github.com/Acme/Widget/pull/1").unwrap();
        for url in [
            "git@github.com:acme/widget.git",
            "https://github.com/Acme/Widget",
            "https://github.com/Acme/Widget.git",
            "ssh://git@github.com/acme/widget/",
        ] {
            assert!(is_repo_url(url, &pr), "{url}");
        }
        assert!(!is_repo_url("git@github.com:acme/widget-old.git", &pr));
        assert!(!is_repo_url("https://gitlab.com/acme/widget", &pr));
    }

    #[test]
    fn review_comments_become_threads_with_replies_snapshots_and_stable_ids() {
        let comments = serde_json::json!([
            {"id": 3, "in_reply_to_id": 1, "body": "Done.", "user": {"login": "me"}, "created_at": "2024-05-01T11:00:00Z", "updated_at": "2024-05-01T11:00:00Z"},
            {"id": 1, "path": "src/a.rs", "line": 12, "side": "RIGHT", "body": "Why a clone here?", "user": {"login": "octocat"},
             "created_at": "2024-05-01T10:00:00Z", "updated_at": "2024-05-01T10:00:00Z",
             "diff_hunk": "@@ -10,3 +10,4 @@ fn a() {\n let x = 1;\n-let y = x;\n+let y = x.clone();"},
            {"id": 2, "path": "src/b.rs", "line": null, "original_line": 7, "original_start_line": 5, "side": "LEFT", "body": "Old range",
             "user": {"login": "hubot"}, "created_at": "2024-05-01T10:30:00Z", "updated_at": "2024-05-01T10:30:00Z", "diff_hunk": "@@ -1 +1 @@\n a\n-b\n c\n-d"},
            {"id": 4, "path": "README.md", "subject_type": "file", "body": "Whole file", "user": {"login": "octocat"}, "created_at": "2024-05-01T12:00:00Z"}
        ]);
        let issue = serde_json::json!([{"id": 9, "body": "Ship it", "user": {"login": "octocat"}, "created_at": "2024-05-02T00:00:00Z"}]);
        let reviews = serde_json::json!([
            {"id": 5, "state": "APPROVED", "body": "LGTM", "user": {"login": "hubot"}, "submitted_at": "2024-05-03T00:00:00Z"},
            {"id": 6, "state": "COMMENTED", "body": "", "user": {"login": "hubot"}}
        ]);
        let got = to_imports(
            comments.as_array().unwrap(),
            issue.as_array().unwrap(),
            reviews.as_array().unwrap(),
            Some("me"),
        );
        let ids: Vec<&str> = got.iter().map(|v| v["id"].as_str().unwrap()).collect();
        assert_eq!(
            ids,
            ["gh-1", "gh-2", "gh-4", "gh-i9", "gh-r5", "gh-3"],
            "threads first, then replies"
        );
        let t = &got[0];
        assert_eq!(t["author"], "@octocat");
        assert_eq!(t["position"], serde_json::json!({"side": "new", "line": 12}));
        assert_eq!(t["codeSnapshot"]["content"], "let y = x.clone();");
        assert_eq!(t["createdAt"], "2024-05-01T10:00:00.000Z");
        let old = &got[1];
        assert_eq!(old["position"], serde_json::json!({"side": "old", "line": {"start": 5, "end": 7}}));
        assert_eq!(old["codeSnapshot"]["content"], "b\nc\nd");
        assert_eq!(got[2]["target"]["kind"], "file");
        assert_eq!(got[3]["filePath"], rain_core::comments::PR_PATH);
        assert_eq!(got[4]["body"], "**Approved.** LGTM");
        let reply = &got[5];
        assert_eq!((reply["type"].as_str(), reply["threadId"].as_str()), (Some("reply"), Some("gh-1")));
        assert!(reply.get("author").is_none(), "the user's own reply is theirs");
        let parsed = rain_comments::import::from_value(Value::Array(got)).expect("every import is valid");
        assert_eq!(parsed.len(), 6);
    }

    #[test]
    fn opening_a_pull_request_again_adds_only_what_is_new() {
        let root = serde_json::json!({"id": 1, "path": "a.rs", "line": 2, "side": "RIGHT", "body": "Hm?", "user": {"login": "octocat"}, "created_at": "2024-05-01T10:00:00Z"});
        let reply = serde_json::json!({"id": 2, "in_reply_to_id": 1, "body": "Fixed.", "user": {"login": "me"}, "created_at": "2024-05-01T11:00:00Z"});
        let later = serde_json::json!({"id": 3, "in_reply_to_id": 1, "body": "Thanks!", "user": {"login": "octocat"}, "created_at": "2024-05-01T12:00:00Z"});
        let mut session = rain_core::Session::default();
        let apply = |s: &mut rain_core::Session, comments: &[Value]| {
            let imports = rain_comments::import::from_value(Value::Array(to_imports(comments, &[], &[], Some("me")))).unwrap();
            rain_comments::import::apply(s, imports, "");
        };
        apply(&mut session, &[root.clone(), reply.clone()]);
        apply(&mut session, &[root.clone(), reply.clone()]);
        assert_eq!(session.threads.len(), 1);
        assert_eq!(session.threads[0].messages.len(), 2, "the same comments twice are kept once");
        apply(&mut session, &[root, reply, later]);
        assert_eq!(session.threads[0].messages.len(), 3, "a new reply joins its thread");
        assert_eq!(session.threads[0].messages[1].author, None, "the user's own reply is theirs");
    }
}
