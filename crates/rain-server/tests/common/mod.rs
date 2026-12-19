//! Loopback server and client shared by the route tests.
#![allow(dead_code)]

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use rain_core::{Session, Shared};
use rain_server::{ServerHandle, ServerOptions, start_with};
use serde_json::Value;
use ureq::Agent;

pub fn read(rel: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures").join(rel)).unwrap()
}

pub struct TestServer {
    pub shared: Arc<Shared>,
    pub server: ServerHandle,
    pub agent: Agent,
}

pub fn serve(opts: ServerOptions, timeout: Duration) -> TestServer {
    let shared = Arc::new(Shared::new(Session::default()));
    let server = start_with(
        shared.clone(),
        ServerOptions {
            preferred: Some(0),
            ..opts
        },
    )
    .unwrap();
    let agent = Agent::config_builder()
        .http_status_as_error(false)
        .proxy(None)
        .timeout_global(Some(timeout))
        .build()
        .into();
    TestServer { shared, server, agent }
}

impl TestServer {
    pub fn url(&self, path: &str) -> String {
        format!("{}{path}", self.server.url)
    }

    pub fn send(&self, method: &str, path: &str, body: &str) -> (u16, Value) {
        let url = self.url(path);
        let json = "application/json";
        let mut r = match method {
            "POST" => self.agent.post(&url).header("Content-Type", json).send(body),
            "PUT" => self.agent.put(&url).header("Content-Type", json).send(body),
            _ => self.agent.delete(&url).call(),
        }
        .unwrap();
        let text = r.body_mut().read_to_string().unwrap();
        (r.status().as_u16(), serde_json::from_str(&text).unwrap())
    }
}
