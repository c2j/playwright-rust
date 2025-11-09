use crate::imp::{core::*, page::Page, prelude::*, page::Page as PageImpl};

/// Clock can be used to control time in the page. It allows to:
/// - Pause and resume time
/// - Change flow of time
/// - Advance time
/// - Trigger time-related events like timeouts and intervals
#[derive(Debug, Clone)]
pub struct Clock {
    pub(crate) inner: Weak<PageImpl>
}

impl Clock {
    pub(crate) fn new(inner: Weak<PageImpl>) -> Self {
        Self { inner }
    }

    /// Install the clock and use the current time as the starting point.
    ///
    /// **NOTE** [`method: Clock.install`] must be called before the first page navigation.
    pub async fn install(&self) -> ArcResult<()> {
        let page: Arc<Page> = upgrade(&self.inner)?;
        page.clock_install().await
    }

    /// Installs the clock with the specified time.
    ///
    /// **NOTE** [`method: Clock.install`] must be called before the first page navigation.
    pub async fn install_time(&self, time: f64) -> ArcResult<()> {
        let page: Arc<Page> = upgrade(&self.inner)?;
        page.clock_install_time(time).await
    }

    /// Advances the clock by the specified number of milliseconds.
    pub async fn advance(&self, milliseconds: f64) -> ArcResult<()> {
        let page: Arc<Page> = upgrade(&self.inner)?;
        page.clock_advance(milliseconds).await
    }

    /// Waits for the next animation frame.
    pub async fn next_frame(&self) -> ArcResult<()> {
        let page: Arc<Page> = upgrade(&self.inner)?;
        page.clock_next_frame().await
    }

    /// Pauses the clock. After pausing, time will move backwards in real time.
    pub async fn pause(&self) -> ArcResult<()> {
        let page: Arc<Page> = upgrade(&self.inner)?;
        page.clock_pause().await
    }

    /// Resumes the clock.
    pub async fn resume(&self) -> ArcResult<()> {
        let page: Arc<Page> = upgrade(&self.inner)?;
        page.clock_resume().await
    }

    /// Runs all pending timers and microtasks in the same order they would be invoked by the real clock.
    pub async fn run_for(&self, milliseconds: f64) -> ArcResult<()> {
        let page: Arc<Page> = upgrade(&self.inner)?;
        page.clock_run_for(milliseconds).await
    }

    /// Sets the time and calls the provided callback.
    pub async fn set_time<T>(&self, time: f64, _callback: impl FnOnce()) -> ArcResult<()>
    where
        T: Serialize
    {
        let page: Arc<Page> = upgrade(&self.inner)?;
        page.clock_set_time(time).await
    }

    /// Unpins all pinned timers.
    pub async fn unpin_all(&self) -> ArcResult<()> {
        let page: Arc<Page> = upgrade(&self.inner)?;
        page.clock_unpin_all().await
    }
}
