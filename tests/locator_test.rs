use playwright::Playwright;

playwright::runtime_test!(test_locator_basic, {
    test_locator().await.unwrap();
});

async fn test_locator() -> Result<(), playwright::Error> {
    let playwright = Playwright::initialize().await?;
    playwright.prepare()?;
    let chromium = playwright.chromium();
    let browser = chromium.launcher().headless(true).launch().await?;
    let context = browser.context_builder().build().await?;
    let page = context.new_page().await?;

    // Create a simple HTML page for testing
    page.set_content_builder(r#"
        <html>
        <body>
            <h1>Test Page</h1>
            <div role="button" id="btn1">Click Me</div>
            <div role="button" id="btn2">Click Me Too</div>
            <p>Hello World</p>
            <input placeholder="Enter text" data-testid="input1" />
        </body>
        </html>
    "#).await?;

    // Test locator.count()
    let button_count = page.locator("div[role=\"button\"]").count().await?;
    println!("Button count: {}", button_count);
    assert_eq!(button_count, 2);

    // Test locator.is_visible()
    let is_visible = page.locator("h1").is_visible().await?;
    assert!(is_visible);

    // Test locator.text_content()
    let h1_text = page.locator("h1").text_content().await?;
    assert_eq!(h1_text, Some("Test Page".to_string()));

    // Test Page.get_by_role()
    let role_buttons = page.get_by_role("button").count().await?;
    assert_eq!(role_buttons, 2);

    // Test Page.get_by_text()
    let hello = page.get_by_text("Hello World").is_visible().await?;
    assert!(hello);

    // Test Page.get_by_test_id()
    let input_visible = page.get_by_test_id("input1").is_visible().await?;
    assert!(input_visible);

    // Test element_handle()
    let handle = page.locator("h1").element_handle().await?;
    assert!(handle.inner.upgrade().is_some());

    // Test get_attribute()
    let id = page.locator("#btn1").get_attribute("id").await?;
    assert_eq!(id, Some("btn1".to_string()));

    println!("All locator tests passed!");

    Ok(())
}
