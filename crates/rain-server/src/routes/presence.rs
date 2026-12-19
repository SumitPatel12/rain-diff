//! `POST /api/presence`: what the attached agent is doing. A `for=agent` long poll is a
//! heartbeat too. See [`clock::presence_status`] for how long the heartbeat stays current.

use rain_comments::clock;
use rain_core::{EventKind, Presence, PresenceState};
use serde_json::{Value, json};
use tiny_http::Method;

use super::events::push;
use crate::{Ctx, Reply, Req, error, value};

pub(crate) fn route(ctx: &Ctx, r: &Req) -> Option<Reply> {
    Some(match (r.method, r.path) {
        (Method::Post, "/api/presence") => post(ctx, r.body),
        (Method::Get, "/api/presence") => value(200, &view(ctx)),
        _ => return None,
    })
}

fn post(ctx: &Ctx, body: &str) -> Reply {
    let Ok(Value::Object(o)) = serde_json::from_str::<Value>(body) else {
        return error(400, "Invalid presence data");
    };
    let Some(state) = o.get("state").and_then(|v| serde_json::from_value::<PresenceState>(v.clone()).ok()) else {
        return error(400, "Invalid presence field: state");
    };
    let text = |k: &str| {
        o.get(k)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
    };
    set(
        ctx,
        Presence {
            state,
            on: text("on"),
            reason: text("reason"),
            seen_at: Some(clock::now_iso()),
        },
    );
    value(200, &json!({ "success": true }))
}

/// Stores `next`; a change of state, subject or reason is an event and wakes the window.
fn set(ctx: &Ctx, next: Presence) {
    let changed = ctx.shared.update_presence(|p| {
        let changed = (p.state, &p.on, &p.reason) != (next.state, &next.on, &next.reason);
        *p = next.clone();
        changed
    });
    announce(ctx, changed.then_some(next));
}

fn announce(ctx: &Ctx, changed: Option<Presence>) {
    if let Some(p) = changed {
        push(ctx, EventKind::Presence, Some("claude".into()), p.on.clone(), json!(p));
        ctx.shared.notify();
    }
}

/// The caller is the attached agent: refresh `seenAt`, and wake an offline agent as idle.
pub(crate) fn heartbeat(ctx: &Ctx) {
    let woke = ctx.shared.update_presence(|p| {
        let wake = clock::presence_status(p).0 == PresenceState::Offline;
        let changed = wake && (p.state, &p.on, &p.reason) != (PresenceState::Idle, &None, &None);
        if wake {
            p.state = PresenceState::Idle;
            p.on = None;
            p.reason = None;
        }
        p.seen_at = Some(clock::now_iso());
        changed.then(|| p.clone())
    });
    announce(ctx, woke);
}

/// The agent state and age of the latest heartbeat.
pub(crate) fn view(ctx: &Ctx) -> Value {
    let p = ctx.shared.presence();
    let (state, ago) = clock::presence_status(&p);
    json!({ "state": state, "on": p.on, "reason": p.reason, "seenAt": p.seen_at, "seenAgo": ago })
}
