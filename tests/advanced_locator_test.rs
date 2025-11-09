use playwright::Playwright;

playwright::runtime_test!(test_advanced_locator_features, {
    test_advanced_features().await.unwrap();
});

async fn test_advanced_features() -> Result<(), playwright::Error> {
    let playwright = Playwright::initialize().await?;
    playwright.prepare()?;
    let chromium = playwright.chromium();
    let browser = chromium.launcher().headless(true).launch().await?;
    let context = browser.context_builder().build().await?;
    let page = context.new_page().await?;

    // Create a comprehensive test page
    page.set_content_builder(r#"
        <html>
        <body>
            <h1 id="title">Test Page</h1>
            <div role="button" id="btn1">Click Me</div>
            <div role="button" id="btn2">Click Me Too</div>
            <input id="text1" placeholder="Enter text" data-testid="input-field" />
            <input id="email" placeholder="email@example.com" />
            <img id="logo" alt="Test Logo" title="Logo Title" />
            <p>Hello World</p>
            <p>Another paragraph</p>
            <label for="username">Username</label>
            <input id="username" />
        </body>
        </html>
    "#).await?;

    println!("=== Testing Locator.count() ===");
    let button_count = page.locator("div[role=\"button\"]").count().await?;
    println!("Button count: {}", button_count);
    assert_eq!(button_count, 2, "Should find 2 buttons");

    let p_count = page.locator("p").count().await?;
    println!("Paragraph count: {}", p_count);
    assert_eq!(p_count, 2, "Should find 2 paragraphs");

    println!("=== Testing Locator.is_visible() and is_enabled() ===");
    let h1_visible = page.locator("h1").is_visible().await?;
    assert!(h1_visible, "H1 should be visible");

    let h1_enabled = page.locator("h1").is_enabled().await?;
    assert!(h1_enabled, "H1 should be enabled");

    println!("=== Testing Locator.text_content() ===");
    let title = page.locator("h1").text_content().await?;
    println!("Title text: {:?}", title);
    assert_eq!(title, Some("Test Page".to_string()));

    println!("=== Testing Page.get_by_role() ===");
    let role_buttons = page.get_by_role("button").count().await?;
    assert_eq!(role_buttons, 2, "Should find 2 buttons by role");

    println!("=== Testing Page.get_by_text() ===");
    let hello = page.get_by_text("Hello World").is_visible().await?;
    assert!(hello, "Should find 'Hello World' text");

    println!("=== Testing Page.get_by_test_id() ===");
    let test_input = page.get_by_test_id("input-field").is_visible().await?;
    assert!(test_input, "Should find input by test id");

    println!("=== Testing Page.get_by_placeholder() ===");
    let placeholder_input = page.get_by_placeholder("Enter text").is_visible().await?;
    assert!(placeholder_input, "Should find input by placeholder");

    println!("=== Testing Page.get_by_label() ===");
    let label_input = page.get_by_label("Username").is_visible().await?;
    assert!(label_input, "Should find input by label");

    println!("=== Testing Page.get_by_alt_text() ===");
    let logo = page.get_by_alt_text("Test Logo").is_visible().await?;
    assert!(logo, "Should find image by alt text");

    println!("=== Testing Page.get_by_title() ===");
    let title_element = page.get_by_title("Logo Title").is_visible().await?;
    assert!(title_element, "Should find element by title");

    println!("=== Testing Locator.get_attribute() ===");
    let btn1_id = page.locator("#btn1").get_attribute("id").await?;
    assert_eq!(btn1_id, Some("btn1".to_string()), "Should get correct id");

    let logo_alt = page.locator("#logo").get_attribute("alt").await?;
    assert_eq!(logo_alt, Some("Test Logo".to_string()), "Should get correct alt");

    println!("=== Testing Locator.element_handle() ===");
    let handle = page.locator("h1").element_handle().await?;
    assert!(handle.inner.upgrade().is_some(), "Element handle should be valid");

    println!("=== Testing Locator.element_handles() ===");
    let handles = page.locator("p").element_handles().await?;
    assert_eq!(handles.len(), 2, "Should get 2 element handles");

    println!("=== Testing Locator.click() ===");
    // Create a counter to verify click works
    page.set_content_builder(r#"
        <html>
        <body>
            <button id="counter" onclick="this.innerText='Clicked!'">Click me</button>
            <div id="result"></div>
        </body>
        </html>
    "#).await?;

    let counter = page.locator("#counter");
    let initial_text = counter.text_content().await?;
    assert_eq!(initial_text, Some("Click me".to_string()));

    counter.click().await?;

    // Wait a bit for the click to register
    page.wait_for_timeout(100.0).await;

    let after_click = counter.text_content().await?;
    assert_eq!(after_click, Some("Clicked!".to_string()), "Button should be clicked");

    println!("=== Testing Locator.fill() ===");
    page.set_content_builder(r#"
        <html>
        <body>
            <input id="name" />
            <input id="email" />
        </body>
        </html>
    "#).await?;

    page.locator("#name").fill("John Doe").await?;
    page.locator("#email").fill("john@example.com").await?;

    let name_value = page.locator("#name").get_attribute("value").await?;
    assert_eq!(name_value, Some("John Doe".to_string()), "Fill should set name");

    let email_value = page.locator("#email").get_attribute("value").await?;
    assert_eq!(email_value, Some("john@example.com".to_string()), "Fill should set email");

    println!("=== Testing Locator.hover() ===");
    page.set_content_builder(r#"
        <html>
        <body>
            <style>
                #hover-box { width: 100px; height: 100px; background: blue; }
                #hover-box:hover { background: red; }
            </style>
            <div id="hover-box"></div>
        </body>
        </html>
    "#).await?;

    // Hover should not error
    page.locator("#hover-box").hover().await?;
    println!("Hover executed successfully");

    println!("=== Testing Locator.type_() ===");
    page.set_content_builder(r#"
        <html>
        <body>
            <input id="type-test" />
        </body>
        </html>
    "#).await?;

    page.locator("#type-test").type_("Typed text").await?;
    let typed_value = page.locator("#type-test").get_attribute("value").await?;
    assert_eq!(typed_value, Some("Typed text".to_string()), "Type should work");

    println!("=== All tests passed! ===");

    Ok(())
}
