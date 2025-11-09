use std::process::Stdio;

use crate::{
    imp::{
        core::*,
        prelude::*
    }
};

/// BrowserServer represents a running browser instance that is connected to a Playwright client.
///
/// An example of using BrowserServer to create a custom browser driver:
///
/// ```js
/// // Launch the server
/// const server = await playwright.chromium.launchServer({ ... });
/// // Connect to it
/// const browser = await playwright.chromium.connect({ wsEndpoint: server.wsEndpoint() });
/// ```
#[derive(Clone)]
pub struct BrowserServer {
    inner: Arc<BrowserServerImpl>
}

pub(crate) struct BrowserServerImpl {
    process: std::process::Child,
    port: u16,
    pid: u32,
    ws_endpoint: String,
}

impl std::fmt::Debug for BrowserServer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BrowserServer")
            .field("port", &self.inner.port)
            .field("pid", &self.inner.pid)
            .field("ws_endpoint", &self.inner.ws_endpoint)
            .finish()
    }
}

impl BrowserServer {
    pub(crate) fn new(process: std::process::Child, port: u16, ws_endpoint: String) -> Self {
        let pid = process.id();
        let inner = Arc::new(BrowserServerImpl {
            process,
            port,
            pid,
            ws_endpoint,
        });
        Self { inner }
    }

    /// Returns the WebSocket endpoint for Playwright to connect to the browser instance.
    pub fn ws_endpoint(&self) -> &str {
        &self.inner.ws_endpoint
    }

    /// Terminates the browser process and releases the server instance.
    pub async fn close(&self) -> Result<(), Error> {
        // TODO: Implement graceful close
        // self.kill().await
        todo!()
    }

    /// Kills the browser process and waits for the process to exit.
    pub async fn kill(&self) -> Result<(), Error> {
        // TODO: Implement process kill
        // self.inner.process.kill()
        // self.inner.process.wait()
        todo!()
    }

    /// Returns a process of the browser instance.
    pub fn process(&self) -> &std::process::Child {
        &self.inner.process
    }

    /// Emitted when the browser server closes.
    pub fn on_close<F>(&self, mut callback: F)
    where
        F: FnMut(),
    {
        // TODO: Implement event listener
        let _ = callback;
    }
}
