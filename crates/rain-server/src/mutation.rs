use rain_core::Session;
use rain_core::session::MutationReceipt;
use tiny_http::{Method, Request};

use crate::{Ctx, Reply, Req, error, json_reply};

const RECEIPTS: usize = 128;
const RESPONSE_BYTES: usize = 8192;

pub(super) struct Operation {
    key: String,
    fingerprint: String,
}

impl Operation {
    pub(super) fn parse(request: &Request, body: &str, markdown: bool, trusted: bool) -> Result<Option<Self>, Reply> {
        let mut fields = request.headers().iter().filter(|h| h.field.equiv("Idempotency-Key"));
        let Some(header) = fields.next() else { return Ok(None) };
        let key = header.value.as_str();
        if fields.next().is_some() || !(1..=128).contains(&key.len()) || !key.bytes().all(|c| c.is_ascii_graphic()) {
            return Err(error(400, "Expected one Idempotency-Key of 1 to 128 visible ASCII characters"));
        }
        let path = request.url().split('?').next().unwrap_or_default();
        let supported = match request.method() {
            Method::Post => {
                matches!(path, "/api/comment-imports" | "/api/comments" | "/api/notes" | "/api/review")
                    || (path.starts_with("/api/comments/") && (path.ends_with("/state") || path.ends_with("/claim")))
            }
            Method::Put => matches!(path, "/api/brief" | "/api/overview"),
            Method::Delete => path.starts_with("/api/comments/") || path.starts_with("/api/notes/"),
            _ => false,
        };
        if !supported {
            return Err(error(400, "Idempotency-Key is only supported on session mutations"));
        }
        let mut hash = blake3::Hasher::new();
        hash.update(&[markdown as u8, trusted as u8]);
        for part in [request.method().as_str(), request.url(), body] {
            hash.update(&(part.len() as u64).to_le_bytes());
            hash.update(part.as_bytes());
        }
        Ok(Some(Self {
            key: key.to_owned(),
            fingerprint: hash.finalize().to_hex().to_string(),
        }))
    }
}

impl Ctx {
    /// Apply a mutation or replay its receipt under the session lock. Persist the snapshot after unlocking.
    pub(crate) fn change(&self, req: &Req, apply: impl FnOnce(&mut Session) -> Reply) -> Reply {
        let mut s = self.shared.lock();
        let before = s.version;
        let op = req.operation.as_ref();
        let existing = op.and_then(|o| s.receipts.iter().find(|r| r.key == o.key).map(|r| (o, r)));
        let reply = if let Some((operation, receipt)) = existing {
            if receipt.fingerprint != operation.fingerprint {
                return error(409, "Idempotency-Key already used for a different request");
            }
            let reply = json_reply(200, receipt.response.clone());
            if !receipt.pending {
                return reply;
            }
            reply
        } else {
            let mut reply = apply(&mut s);
            if reply.status != 200 {
                debug_assert_eq!(s.version, before);
                return reply;
            }
            if let Some(operation) = op {
                if reply.body.len() > RESPONSE_BYTES {
                    reply = crate::value(
                        200,
                        &serde_json::json!({"success":true, "responseOmitted":true, "sessionVersion":s.version}),
                    );
                }
                while s.receipts.len() >= RECEIPTS {
                    s.receipts.pop_front();
                }
                s.receipts.push_back(MutationReceipt {
                    key: operation.key.clone(),
                    fingerprint: operation.fingerprint.clone(),
                    response: reply.body.clone(),
                    pending: self.session_file.is_some(),
                });
            }
            reply
        };
        let changed = before != s.version;
        let snapshot = self
            .session_file
            .as_ref()
            .filter(|_| changed || op.is_some())
            .map(|path| rain_comments::SessionFile::snapshot(path, &s));
        drop(s);
        if changed {
            self.shared.notify();
        }
        if let Some(snap) = snapshot {
            if let Err(e) = snap.and_then(rain_comments::Snapshot::write) {
                eprintln!("Rain: saving session failed: {e}");
                if op.is_some() {
                    return error(503, "Applied in memory, save failed. Retry with the same Idempotency-Key");
                }
            } else if let Some(operation) = op
                && let Some(record) = self
                    .shared
                    .lock()
                    .receipts
                    .iter_mut()
                    .find(|r| r.key == operation.key && r.fingerprint == operation.fingerprint)
            {
                record.pending = false;
            }
        }
        reply
    }
}
