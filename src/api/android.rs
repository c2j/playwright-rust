use serde::{Serialize, Deserialize};

use crate::{
    api::page::Page,
    imp::{
        core::*,
        prelude::*,
    },
    Error
};

/// Playwright has **experimental** support for Android automation. This includes Chrome for Android and Android WebView.
///
/// *Requirements*
/// - Android device or AVD Emulator.
/// - [ADB daemon](https://developer.android.com/studio/command-line/adb) running and authenticated with your device.
///   Typically running `adb devices` is all you need to do.
/// - [`Chrome 87`](https://play.google.com/store/apps/details?id=com.android.chrome) or newer installed on the device
/// - "Enable command line on non-rooted devices" enabled in `chrome://flags`.
///
/// *Known limitations*
/// - Raw USB operation is not yet supported, so you need ADB.
/// - Device needs to be awake to produce screenshots. Enabling "Stay awake" developer mode will help.
/// - We didn't run all the tests against the device, so not everything works.
#[derive(Debug, Clone)]
pub struct Android {
    inner: Weak<Impl>
}

pub(crate) struct Impl;

impl Android {
    pub(crate) fn new(inner: Weak<Impl>) -> Self {
        Self { inner }
    }

    /// This methods attaches Playwright to an existing Android device. Use [`method: Android.launchServer`] to launch a
    /// new Android server instance.
    pub async fn connect(&self, ws_endpoint: &str) -> ArcResult<AndroidDevice> {
        // TODO: Implement connect()
        let _ = ws_endpoint;
        todo!()
    }

    /// Returns a list of connected Android devices.
    pub async fn devices(&self) -> ArcResult<Vec<AndroidDevice>> {
        // TODO: Implement devices()
        todo!()
    }

    /// Launches a server that exposes the Playwright niches in the Android device. This is the entry point for all Android
    /// operations. You can get the primary WebView through the device's [`method: AndroidDevice.webView`] method and the
    /// main browser through the device's [`method: AndroidDevice.launchBrowser`] method.
    pub async fn launch_server(&self) -> ArcResult<AndroidServer> {
        // TODO: Implement launch_server()
        todo!()
    }

    /// Deprecated. No longer supported.
    #[deprecated(since = "1.50.0", note = "No longer supported")]
    pub fn set_default_timeout(&self, timeout: f64) {
        // This method is deprecated and no longer supported in Playwright 1.50.0
        let _ = timeout;
        eprintln!("Warning: Android.set_default_timeout is deprecated and no longer supported");
    }
}

/// Represents an Android device.
#[derive(Debug, Clone)]
pub struct AndroidDevice {
    inner: Weak<AndroidDeviceImpl>
}

pub(crate) struct AndroidDeviceImpl;

impl AndroidDevice {
    pub(crate) fn new(inner: Weak<AndroidDeviceImpl>) -> Self {
        Self { inner }
    }

    /// Returns the device model.
    pub async fn model(&self) -> ArcResult<String> {
        // TODO: Implement model()
        todo!()
    }

    /// Returns the device serial number.
    pub async fn serial(&self) -> ArcResult<String> {
        // TODO: Implement serial()
        todo!()
    }

    /// Returns the current page in the foreground, if any.
    pub async fn page(&self) -> ArcResult<Option<Page>> {
        // TODO: Implement page()
        todo!()
    }

    /// Closes the device.
    pub async fn close(&self) -> ArcResult<()> {
        // TODO: Implement close()
        todo!()
    }
}

/// Represents an Android server.
#[derive(Debug, Clone)]
pub struct AndroidServer {
    inner: Weak<AndroidServerImpl>
}

pub(crate) struct AndroidServerImpl;

impl AndroidServer {
    pub(crate) fn new(inner: Weak<AndroidServerImpl>) -> Self {
        Self { inner }
    }

    /// Terminates the server.
    pub async fn close(&self) -> ArcResult<()> {
        // TODO: Implement close()
        todo!()
    }
}
