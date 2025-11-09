// Module declarations for all API files

// Macros and utilities
pub use crate::imp::{core::DateTime, utils::*};

// Core API modules
pub mod accessibility;
pub mod android;
pub mod browser;
pub mod browser_context;
pub mod browser_server;
pub mod browser_type;
pub mod clock;
pub mod console_message;
pub mod coverage;
pub mod dialog;
pub mod download;
pub mod element_handle;
pub mod file_chooser;
pub mod frame;
pub mod input_device;
pub mod js_handle;
pub mod locator;
pub mod page;
pub mod playwright;
pub mod request;
pub mod response;
pub mod route;
pub mod selectors;
pub mod video;
pub mod websocket;
pub mod worker;

// Re-export API types
pub use self::playwright::Playwright;
pub use accessibility::Accessibility;
pub use browser::Browser;
pub use browser_context::BrowserContext;
pub use browser_type::BrowserType;
pub use console_message::ConsoleMessage;
pub use dialog::Dialog;
pub use download::Download;
pub use element_handle::ElementHandle;
pub use file_chooser::FileChooser;
pub use frame::Frame;
pub use input_device::{Keyboard, Mouse, TouchScreen};
pub use js_handle::JsHandle;
pub use page::Page;
pub use request::Request;
pub use response::Response;
pub use route::Route;
pub use selectors::Selectors;
pub use video::Video;
pub use websocket::WebSocket;
pub use worker::Worker;
