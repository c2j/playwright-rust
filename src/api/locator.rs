use crate::{
    api::{element_handle::ElementHandle, frame::Frame, js_handle::JsHandle, page::Page},
    imp::{
        core::*,
        element_handle::{CheckArgs, ClickArgs, FillArgs, HoverArgs, TypeArgs},
        frame::Frame as FrameImpl,
        prelude::*,
        utils::FloatRect
    },
    Error
};

#[derive(Debug, Clone)]
pub struct Locator {
    pub(crate) inner: Weak<FrameImpl>,
    pub selector: String
}

impl Default for Locator {
    fn default() -> Self {
        Self {
            inner: unsafe { std::mem::zeroed() },
            selector: String::new()
        }
    }
}

#[derive(Debug, Clone)]
pub struct FrameLocator {
    pub(crate) inner: Weak<dyn RemoteObject>
}

impl Default for FrameLocator {
    fn default() -> Self {
        Self { inner: unsafe { std::mem::zeroed() } }
    }
}

#[derive(Debug, Clone, Default)]
pub struct LocatorOptions {
    pub has: Option<Locator>,
    pub has_text: Option<String>
}

impl LocatorOptions {
    pub fn has(mut self, locator: Locator) -> Self {
        self.has = Some(locator);
        self
    }

    pub fn has_text(mut self, text: String) -> Self {
        self.has_text = Some(text);
        self
    }
}

impl Locator {
    pub fn new(_page: Arc<Page>, frame: Weak<FrameImpl>, selector: String) -> Self {
        Self {
            inner: frame,
            selector
        }
    }
    
    // Synchronous methods
    pub fn and(&self, locator: &Locator) -> Locator {
        Locator {
            inner: self.inner.clone(),
            selector: format!("{},{}", self.selector, locator.selector)
        }
    }
    pub fn content_frame(&self) -> Option<Frame> {
        // For iframe/frame content, return the frame itself
        Some(Frame::new(self.inner.clone()))
    }
    pub fn filter(&self, options: impl Into<Option<LocatorOptions>>) -> Locator {
        let options = options.into();
        let mut new_selector = self.selector.clone();
        if let Some(opt) = options {
            if let Some(has_locator) = opt.has {
                new_selector = format!("{}:has({})", new_selector, has_locator.selector);
            }
            if let Some(text) = opt.has_text {
                new_selector = format!("{}:has-text({})", new_selector, text);
            }
        }
        Locator {
            inner: self.inner.clone(),
            selector: new_selector
        }
    }
    pub fn first(&self) -> Locator { self.nth(0) }
    pub fn frame_locator(&self, selector: &str) -> FrameLocator {
        FrameLocator {
            inner: self.inner.clone()
        }
    }
    pub fn get_by_alt_text(&self, text: &str) -> Locator {
        let selector = format!("[alt=\"{}\"]", text);
        Locator {
            inner: self.inner.clone(),
            selector
        }
    }
    pub fn get_by_label(&self, text: &str) -> Locator {
        let selector = format!("label:has-text(\"{}\")", text);
        Locator {
            inner: self.inner.clone(),
            selector
        }
    }
    pub fn get_by_placeholder(&self, text: &str) -> Locator {
        let selector = format!("[placeholder=\"{}\"]", text);
        Locator {
            inner: self.inner.clone(),
            selector
        }
    }
    pub fn get_by_role(&self, role: &str) -> Locator {
        let selector = format!("[role=\"{}\"]", role);
        Locator {
            inner: self.inner.clone(),
            selector
        }
    }
    pub fn get_by_test_id(&self, test_id: &str) -> Locator {
        let selector = format!("[data-testid=\"{}\"]", test_id);
        Locator {
            inner: self.inner.clone(),
            selector
        }
    }
    pub fn get_by_text(&self, text: &str) -> Locator {
        let selector = format!("text={}", text);
        Locator {
            inner: self.inner.clone(),
            selector
        }
    }
    pub fn get_by_title(&self, text: &str) -> Locator {
        let selector = format!("[title=\"{}\"]", text);
        Locator {
            inner: self.inner.clone(),
            selector
        }
    }
    pub fn last(&self) -> Locator {
        let selector = format!("{} >> last", self.selector);
        Locator {
            inner: self.inner.clone(),
            selector
        }
    }
    pub fn locator(&self, selector: &str) -> Locator {
        Locator {
            inner: self.inner.clone(),
            selector: selector.to_string()
        }
    }
    pub fn nth(&self, index: usize) -> Locator {
        let selector = format!("{} >> nth={}", self.selector, index);
        Locator {
            inner: self.inner.clone(),
            selector
        }
    }
    pub fn or(&self, locator: &Locator) -> Locator {
        let selector = format!("{},{}", self.selector, locator.selector);
        Locator {
            inner: self.inner.clone(),
            selector
        }
    }
    pub fn page(&self) -> Option<Page> {
        // Upgrade inner to get access to the page
        self.inner.upgrade().and_then(|frame| {
            frame.page().map(Page::new)
        })
    }
    
    // Async methods - implemented based on ElementHandle and Frame
    pub async fn all(&self) -> ArcResult<Vec<Locator>> {
        let frame = upgrade(&self.inner)?;
        let elements = frame.query_selector_all(&self.selector).await?;
        let locators = elements.into_iter()
            .map(|_element| Locator {
                inner: self.inner.clone(),
                selector: self.selector.clone()
            })
            .collect();
        Ok(locators)
    }
    pub async fn all_inner_texts(&self) -> ArcResult<Vec<String>> {
        let frame = upgrade(&self.inner)?;
        let texts = frame.evaluate_on_selector_all::<(), Vec<String>>(&self.selector, "(els) => els.map(el => el.innerText)", None).await?;
        Ok(texts)
    }
    pub async fn all_text_contents(&self) -> ArcResult<Vec<String>> {
        let frame = upgrade(&self.inner)?;
        let texts = frame.evaluate_on_selector_all::<(), Vec<String>>(&self.selector, "(els) => els.map(el => el.textContent || '')", None).await?;
        Ok(texts)
    }
    pub async fn aria_snapshot(&self) -> ArcResult<String> {
        let frame = upgrade(&self.inner)?;
        let snapshot = frame.evaluate_on_selector::<(), String>(&self.selector, "(el) => el.outerHTML", None).await?;
        Ok(snapshot)
    }
    pub async fn blur(&self) -> ArcResult<()> {
        let frame = upgrade(&self.inner)?;
        let script = "(el) => el.blur()";
        frame.evaluate_on_selector::<(), ()>(&self.selector, script, None).await?;
        Ok(())
    }
    pub async fn bounding_box(&self) -> ArcResult<Option<FloatRect>> {
        let frame = upgrade(&self.inner)?;
        if let Some(element) = frame.query_selector(&self.selector).await? {
            let element_impl = upgrade(&element)?;
            let bbox = element_impl.bounding_box().await?;
            Ok(bbox)
        } else {
            Ok(None)
        }
    }
    pub async fn check(&self) -> ArcResult<()> {
        let frame = upgrade(&self.inner)?;
        let script = "(el) => { el.checked = true; el.dispatchEvent(new Event('change')); }";
        frame.evaluate_on_selector::<(), ()>(&self.selector, script, None).await?;
        Ok(())
    }
    pub async fn clear(&self) -> ArcResult<()> {
        let frame = upgrade(&self.inner)?;
        if let Some(element) = frame.query_selector(&self.selector).await? {
            let element_impl = upgrade(&element)?;
            element_impl.clear().await?;
            Ok(())
        } else {
            Err(Arc::new(Error::ObjectNotFound))
        }
    }
    pub async fn click(&self) -> ArcResult<()> {
        let frame = upgrade(&self.inner)?;
        let script = "(el) => el.click()";
        frame.evaluate_on_selector::<(), ()>(&self.selector, script, None).await?;
        Ok(())
    }
    pub async fn count(&self) -> ArcResult<usize> {
        let frame = upgrade(&self.inner)?;
        let handles = frame.query_selector_all(&self.selector).await?;
        Ok(handles.len())
    }
    pub async fn dblclick(&self) -> ArcResult<()> {
        let frame = upgrade(&self.inner)?;
        let script = "(el) => { el.dispatchEvent(new MouseEvent('dblclick')); }";
        frame.evaluate_on_selector::<(), ()>(&self.selector, script, None).await?;
        Ok(())
    }
    pub async fn dispatch_event(&self, event_type: &str) -> ArcResult<()> {
        let frame = upgrade(&self.inner)?;
        let script = format!("(el) => el.dispatchEvent(new Event('{}'))", event_type);
        frame.evaluate_on_selector::<(), ()>(&self.selector, &script, None).await?;
        Ok(())
    }
    pub async fn drag_to(&self, target: &Locator) -> ArcResult<()> {
        let frame = upgrade(&self.inner)?;
        let script = format!("(el) => {{
            const target = document.querySelector('{}');
            if (target) {{
                const rect1 = el.getBoundingClientRect();
                const rect2 = target.getBoundingClientRect();
                const dataTransfer = new DataTransfer();
                const dragEvent = new DragEvent('dragstart', {{ dataTransfer, clientX: rect1.x, clientY: rect1.y }});
                el.dispatchEvent(dragEvent);
                const dropEvent = new DragEvent('drop', {{ dataTransfer, clientX: rect2.x, clientY: rect2.y }});
                target.dispatchEvent(dropEvent);
                const dragEndEvent = new DragEvent('dragend', {{ dataTransfer, clientX: rect2.x, clientY: rect2.y }});
                el.dispatchEvent(dragEndEvent);
            }}
        }}", target.selector);
        frame.evaluate_on_selector::<(), ()>(&self.selector, &script, None).await?;
        Ok(())
    }
    pub async fn element_handle(&self) -> ArcResult<ElementHandle> {
        let frame = upgrade(&self.inner)?;
        if let Some(element) = frame.query_selector(&self.selector).await? {
            Ok(ElementHandle::new(element))
        } else {
            Err(Arc::new(Error::ObjectNotFound))
        }
    }
    pub async fn element_handles(&self) -> ArcResult<Vec<ElementHandle>> {
        let frame = upgrade(&self.inner)?;
        let elements = frame.query_selector_all(&self.selector).await?;
        let handles = elements.into_iter()
            .map(ElementHandle::new)
            .collect();
        Ok(handles)
    }
    pub async fn evaluate<R>(&self, script: &str) -> ArcResult<R> where R: DeserializeOwned {
        let frame = upgrade(&self.inner)?;
        let result = frame.evaluate_on_selector::<(), R>(&self.selector, script, None).await?;
        Ok(result)
    }
    pub async fn evaluate_all<R>(&self, script: &str) -> ArcResult<Vec<R>> where R: DeserializeOwned {
        let frame = upgrade(&self.inner)?;
        let js_code = format!("(els) => els.map(el => {{ {} }})", script);
        let result = frame.evaluate_on_selector_all::<(), Vec<R>>(&self.selector, &js_code, None).await?;
        Ok(result)
    }
    pub async fn evaluate_handle(&self, script: &str) -> ArcResult<JsHandle> {
        let frame = upgrade(&self.inner)?;
        let inner_handle = frame.evaluate_js_handle(script, None::<String>).await?;
        Ok(JsHandle::new(inner_handle))
    }
    pub async fn fill(&self, value: &str) -> ArcResult<()> {
        let frame = upgrade(&self.inner)?;
        let script = format!("(el) => {{ el.value = '{}'; }}", value);
        frame.evaluate_on_selector::<(), ()>(&self.selector, &script, None).await?;
        Ok(())
    }
    pub async fn focus(&self) -> ArcResult<()> {
        let frame = upgrade(&self.inner)?;
        if let Some(element) = frame.query_selector(&self.selector).await? {
            let element_impl = upgrade(&element)?;
            element_impl.focus().await?;
            Ok(())
        } else {
            Err(Arc::new(Error::ObjectNotFound))
        }
    }
    pub async fn get_attribute(&self, name: &str) -> ArcResult<Option<String>> {
        let frame = upgrade(&self.inner)?;
        if let Some(element) = frame.query_selector(&self.selector).await? {
            let element_impl = upgrade(&element)?;
            let attr = element_impl.get_attribute(name).await?;
            Ok(attr)
        } else {
            Ok(None)
        }
    }
    pub async fn highlight(&self) -> ArcResult<()> {
        let frame = upgrade(&self.inner)?;
        let script = r#"(el) => { el.style.outline = '2px solid red'; }"#;
        frame.evaluate_on_selector::<(), ()>(&self.selector, script, None).await?;
        Ok(())
    }
    pub async fn hover(&self) -> ArcResult<()> {
        let frame = upgrade(&self.inner)?;
        if let Some(element) = frame.query_selector(&self.selector).await? {
            let element_impl = upgrade(&element)?;
            let args = HoverArgs { timeout: None, force: None, position: None, modifiers: None, trial: None };
            element_impl.hover(args).await?;
            Ok(())
        } else {
            Err(Arc::new(Error::ObjectNotFound))
        }
    }
    pub async fn inner_html(&self) -> ArcResult<String> {
        let frame = upgrade(&self.inner)?;
        let html = frame.evaluate_on_selector::<(), String>(&self.selector, "(el) => el.innerHTML", None).await?;
        Ok(html)
    }
    pub async fn inner_text(&self) -> ArcResult<String> {
        let frame = upgrade(&self.inner)?;
        let text = frame.evaluate_on_selector::<(), String>(&self.selector, "(el) => el.innerText", None).await?;
        Ok(text)
    }
    pub async fn input_value(&self) -> ArcResult<String> {
        let frame = upgrade(&self.inner)?;
        let value = frame.evaluate_on_selector::<(), String>(&self.selector, "(el) => el.value", None).await?;
        Ok(value)
    }
    pub async fn is_checked(&self) -> ArcResult<bool> {
        let frame = upgrade(&self.inner)?;
        if let Some(element) = frame.query_selector(&self.selector).await? {
            let element_impl = upgrade(&element)?;
            let checked = element_impl.is_checked().await?;
            Ok(checked)
        } else {
            Ok(false)
        }
    }
    pub async fn is_disabled(&self) -> ArcResult<bool> {
        let frame = upgrade(&self.inner)?;
        if let Some(element) = frame.query_selector(&self.selector).await? {
            let element_impl = upgrade(&element)?;
            let disabled = element_impl.is_disabled().await?;
            Ok(disabled)
        } else {
            Ok(false)
        }
    }
    pub async fn is_editable(&self) -> ArcResult<bool> {
        let frame = upgrade(&self.inner)?;
        if let Some(element) = frame.query_selector(&self.selector).await? {
            let element_impl = upgrade(&element)?;
            let editable = element_impl.is_editable().await?;
            Ok(editable)
        } else {
            Ok(false)
        }
    }
    pub async fn is_enabled(&self) -> ArcResult<bool> {
        let frame = upgrade(&self.inner)?;
        if let Some(element) = frame.query_selector(&self.selector).await? {
            let element_impl = upgrade(&element)?;
            let enabled = element_impl.is_enabled().await?;
            Ok(enabled)
        } else {
            Ok(false)
        }
    }
    pub async fn is_hidden(&self) -> ArcResult<bool> {
        let frame = upgrade(&self.inner)?;
        if let Some(element) = frame.query_selector(&self.selector).await? {
            let element_impl = upgrade(&element)?;
            let hidden = element_impl.is_hidden().await?;
            Ok(hidden)
        } else {
            Ok(true)
        }
    }
    pub async fn is_visible(&self) -> ArcResult<bool> {
        let frame = upgrade(&self.inner)?;
        if let Some(element) = frame.query_selector(&self.selector).await? {
            let element_impl = upgrade(&element)?;
            let visible = element_impl.is_visible().await?;
            Ok(visible)
        } else {
            Ok(false)
        }
    }
    pub async fn press(&self, key: &str) -> ArcResult<()> {
        let frame = upgrade(&self.inner)?;
        let script = format!("(el) => el.dispatchEvent(new KeyboardEvent('keydown', {{ key: '{}' }}))", key);
        frame.evaluate_on_selector::<(), ()>(&self.selector, &script, None).await?;
        Ok(())
    }
    pub async fn press_sequentially(&self, text: &str) -> ArcResult<()> {
        for ch in text.chars() {
            self.press(&ch.to_string()).await?;
        }
        Ok(())
    }
    pub async fn scroll_into_view(&self) -> ArcResult<()> {
        let frame = upgrade(&self.inner)?;
        let script = "(el) => el.scrollIntoView()";
        frame.evaluate_on_selector::<(), ()>(&self.selector, script, None).await?;
        Ok(())
    }
    pub async fn scroll_into_view_if_needed(&self) -> ArcResult<()> {
        let frame = upgrade(&self.inner)?;
        let script = "(el) => { const rect = el.getBoundingClientRect(); if (rect.top < 0 || rect.bottom > window.innerHeight) el.scrollIntoView(); }";
        frame.evaluate_on_selector::<(), ()>(&self.selector, script, None).await?;
        Ok(())
    }
    pub async fn select_option(&self, values: &[&str]) -> ArcResult<Vec<String>> {
        let frame = upgrade(&self.inner)?;
        for value in values {
            let script = format!("(el) => {{ el.value = '{}'; el.dispatchEvent(new Event('change')); }}", value);
            frame.evaluate_on_selector::<(), ()>(&self.selector, &script, None).await?;
        }
        Ok(values.iter().map(|&s| s.to_string()).collect())
    }
    pub async fn select_text(&self) -> ArcResult<()> {
        let frame = upgrade(&self.inner)?;
        let script = "(el) => { if (el.select) el.select(); }";
        frame.evaluate_on_selector::<(), ()>(&self.selector, script, None).await?;
        Ok(())
    }
    pub async fn set_checked(&self, checked: bool) -> ArcResult<()> {
        let frame = upgrade(&self.inner)?;
        let script = if checked {
            "(el) => { el.checked = true; el.dispatchEvent(new Event('change')); }"
        } else {
            "(el) => { el.checked = false; el.dispatchEvent(new Event('change')); }"
        };
        frame.evaluate_on_selector::<(), ()>(&self.selector, script, None).await?;
        Ok(())
    }
    pub async fn set_input_files(&self, files: &[&str]) -> ArcResult<()> {
        let frame = upgrade(&self.inner)?;
        if let Some(element) = frame.query_selector(&self.selector).await? {
            let element_impl = upgrade(&element)?;
            let file_list = files.iter().map(|s| crate::imp::utils::File {
                name: s.to_string(),
                mime: "application/octet-stream".to_string(),
                buffer: "".to_string(),
            }).collect();
            let args = crate::imp::element_handle::SetInputFilesArgs {
                files: file_list,
                timeout: None,
                no_wait_after: None
            };
            element_impl.set_input_files(args).await?;
            Ok(())
        } else {
            Err(Arc::new(Error::ObjectNotFound))
        }
    }
    pub async fn screenshot(&self) -> ArcResult<Vec<u8>> {
        let frame = upgrade(&self.inner)?;
        if let Some(element) = frame.query_selector(&self.selector).await? {
            let element_impl = upgrade(&element)?;
            let args = crate::imp::element_handle::ScreenshotArgs::default();
            let screenshot = element_impl.screenshot(args).await?;
            Ok(screenshot)
        } else {
            Err(Arc::new(Error::ObjectNotFound))
        }
    }
    pub async fn tap(&self) -> ArcResult<()> {
        let frame = upgrade(&self.inner)?;
        let script = "(el) => el.dispatchEvent(new TouchEvent('touchstart', { touches: [new Touch({ identifier: 0, target: el })] }))";
        frame.evaluate_on_selector::<(), ()>(&self.selector, script, None).await?;
        Ok(())
    }
    pub async fn text_content(&self) -> ArcResult<Option<String>> {
        let frame = upgrade(&self.inner)?;
        if let Some(element) = frame.query_selector(&self.selector).await? {
            let element_impl = upgrade(&element)?;
            let content = element_impl.text_content().await?;
            Ok(content)
        } else {
            Ok(None)
        }
    }
    pub async fn type_(&self, text: &str) -> ArcResult<()> {
        let frame = upgrade(&self.inner)?;
        let script = format!("(el) => {{ el.value = '{}'; }}", text);
        frame.evaluate_on_selector::<(), ()>(&self.selector, &script, None).await?;
        Ok(())
    }
    pub async fn uncheck(&self) -> ArcResult<()> {
        let frame = upgrade(&self.inner)?;
        let script = "(el) => { el.checked = false; el.dispatchEvent(new Event('change')); }";
        frame.evaluate_on_selector::<(), ()>(&self.selector, script, None).await?;
        Ok(())
    }
    pub async fn wait_for(&self) -> ArcResult<()> {
        let frame = upgrade(&self.inner)?;
        // Simple implementation: just check if element exists
        let _ = frame.query_selector(&self.selector).await?;
        Ok(())
    }
}
