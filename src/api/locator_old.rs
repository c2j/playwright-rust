use crate::{
    api::{element_handle::ElementHandle, frame::Frame, js_handle::JsHandle, page::Page},
    imp::{
        core::*,
        locator::{FilterArgs, FrameLocator as FrameLocatorImpl, Locator as LocatorImpl},
        prelude::*,
        utils::FloatRect
    },
    Error
};


#[derive(Debug, Clone)]
pub struct Locator {
    pub(crate) inner: Weak<LocatorImpl>
}

impl Default for Locator {
    fn default() -> Self {
        Self::default()
    }
}

#[derive(Debug, Clone)]
pub struct FrameLocator {
    pub(crate) inner: Weak<FrameLocatorImpl>
}

impl Default for FrameLocator {
    fn default() -> Self {
        Self::default()
    }
}

#[derive(Debug, Clone, Default)]
pub struct LocatorOptions {
    pub has: Option<Locator>,
    pub has_text: Option<String>
}


impl Into<FilterArgs> for LocatorOptions {
    fn into(self) -> FilterArgs {
        FilterArgs {
            has: self.has.map(|l| l.inner),
            has_text: self.has_text,
            timeout: None,
            strict: None
        }
    }
}

impl Locator {
    pub fn and(&self, locator: &Locator) -> Locator {
        // TODO: Implement and()
        todo!()
    }

    pub fn content_frame(&self) -> Option<Frame> {
        // TODO: Implement content_frame()
        None
    }

    pub fn filter(&self, options: impl Into<Option<FilterOptions>>) -> Locator {
        let inner = upgrade(&self.inner).expect("Failed to upgrade Locator inner reference");

        if let Some(options) = options.into() {
            let mut selector = inner.selector.clone();

            // Apply has filter
            if let Some(has_locator) = options.has {
                let has_inner = upgrade(&has_locator.inner).expect("Failed to upgrade has locator");
                selector = format!("{} >> {}", selector, has_inner.selector);
            }

            // Apply has_text filter
            if let Some(has_text) = options.has_text {
                selector = format!("{}:has-text(\"{}\")", selector, has_text);
            }

            Locator::new(inner.page.clone(), inner.frame.clone(), selector)
        } else {
            Locator::new(inner.page.clone(), inner.frame.clone(), inner.selector)
        }
    }

    pub fn first(&self) -> Locator {
        self.nth(0)
    }

    pub fn frame_locator(&self, selector: &str) -> FrameLocator {
        // TODO: Implement frame_locator()
        todo!()
    }

    pub fn get_by_alt_text(&self, text: &str) -> Locator {
        // TODO: Implement get_by_alt_text()
        todo!()
    }

    pub fn get_by_label(&self, text: &str) -> Locator {
        // TODO: Implement get_by_label()
        todo!()
    }

    pub fn get_by_placeholder(&self, text: &str) -> Locator {
        // TODO: Implement get_by_placeholder()
        todo!()
    }

    pub fn get_by_role(&self, role: &str) -> Locator {
        // TODO: Implement get_by_role()
        todo!()
    }

    pub fn get_by_test_id(&self, test_id: &str) -> Locator {
        // TODO: Implement get_by_test_id()
        todo!()
    }

    pub fn get_by_text(&self, text: &str) -> Locator {
        // TODO: Implement get_by_text()
        todo!()
    }

    pub fn get_by_title(&self, text: &str) -> Locator {
        // TODO: Implement get_by_title()
        todo!()
    }

    pub fn last(&self) -> Locator {
        // TODO: Implement last()
        todo!()
    }

    pub fn locator(&self, selector: &str) -> Locator {
        // TODO: Implement locator()
        todo!()
    }

    pub fn nth(&self, index: usize) -> Locator {
        let inner = upgrade(&self.inner).expect("Failed to upgrade Locator inner reference");
        let selector = format!("{}:nth-of-type({})", inner.selector, index);
        Locator::new(inner.page.clone(), inner.frame.clone(), selector)
    }

    pub fn or(&self, locator: &Locator) -> Locator {
        // TODO: Implement or()
        todo!()
    }

    pub fn page(&self) -> Option<Page> {
        // TODO: Implement page()
        None
    }
}

impl FrameLocator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn first(&self) -> FrameLocator {
        // TODO: Implement first()
        todo!()
    }

    pub fn last(&self) -> FrameLocator {
        // TODO: Implement last()
        todo!()
    }

    pub fn nth(&self, index: usize) -> FrameLocator {
        // TODO: Implement nth()
        todo!()
    }

    pub fn locator(&self, selector: &str) -> Locator {
        // TODO: Implement locator()
        todo!()
    }
}
