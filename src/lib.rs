#[macro_use]
extern crate serde;
#[macro_use]
extern crate serde_with;

pub mod api;
mod imp;

// Re-export new API classes
pub use api::{
    android::{Android, AndroidDevice, AndroidServer},
    clock::Clock,
    coverage::Coverage,
    browser_server::BrowserServer,
    locator::{Locator, FrameLocator}
};

pub use crate::imp::core::{Driver, Error};
pub use api::playwright::Playwright;

#[doc(hidden)]
#[macro_export]
macro_rules! runtime_test {
    ($name:tt, $main:stmt) => {
        #[cfg(feature = "rt-tokio")]
        #[test]
        fn $name() {
            env_logger::builder().is_test(true).try_init().ok();
            tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap()
                .block_on(async { $main });
        }

        #[cfg(feature = "rt-actix")]
        #[test]
        fn $name() {
            env_logger::builder().is_test(true).try_init().ok();
            actix_rt::System::new().block_on(async { $main });
        }

        #[cfg(feature = "rt-async-std")]
        #[test]
        fn $name() {
            env_logger::builder().is_test(true).try_init().ok();
            async_std::task::block_on(async { $main });
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! setter {
    (
        $(
            $(#[$meta:ident $($args:tt)*])*
            $field:ident :  Option<$t:ty>
        ),+
    ) => {
        $(
            paste::paste! {
                #[allow(clippy::wrong_self_convention)]
                $(#[$meta $($args)*])*
                pub fn [<$field>](mut self, x:$t) -> Self {
                    self.args.$field = Some(x);
                    self
                }
            }
        )*
        $(
            paste::paste! {
                pub fn [<clear_$field>](mut self) -> Self {
                    self.args.$field = None;
                    self
                }
            }
        )*
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! subscribe_event {
    () => {
        pub fn subscribe_event(
            &self
        ) -> Result<
            impl futures::stream::Stream<
                Item = Result<Event, tokio_stream::wrappers::errors::BroadcastStreamRecvError>
            >,
            Error
        > {
            use futures::stream::StreamExt;
            use tokio_stream::wrappers::BroadcastStream;
            let stream = BroadcastStream::new(upgrade(&self.inner)?.subscribe_event());
            Ok(stream.map(|e| e.map(Event::from)))
        }
    };
}
