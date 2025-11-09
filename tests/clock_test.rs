use playwright::Playwright;

playwright::runtime_test!(test_clock_features, {
    test_clock().await.unwrap();
});

async fn test_clock() -> Result<(), playwright::Error> {
    let playwright = Playwright::initialize().await?;
    playwright.prepare()?;
    let chromium = playwright.chromium();
    let browser = chromium.launcher().headless(true).launch().await?;
    let context = browser.context_builder().build().await?;
    let page = context.new_page().await?;

    println!("=== Testing Clock functionality ===");

    // Get clock from page
    let clock = page.clock();

    println!("Testing clock.install()...");
    clock.install().await?;
    println!("Clock installed successfully");

    println!("Testing clock.advance()...");
    clock.advance(1000.0).await?;
    println!("Clock advanced by 1000ms");

    println!("Testing clock.pause()...");
    clock.pause().await?;
    println!("Clock paused");

    println!("Testing clock.resume()...");
    clock.resume().await?;
    println!("Clock resumed");

    println!("Testing clock.next_frame()...");
    clock.next_frame().await?;
    println!("Next frame triggered");

    println!("Testing clock.run_for()...");
    clock.run_for(500.0).await?;
    println!("Clock ran for 500ms");

    println!("Testing clock.set_time()...");
    clock.set_time::<()>(1234567890.0, || {}).await?;
    println!("Clock time set");

    println!("Testing clock.install_time()...");
    clock.install_time(0.0).await?;
    println!("Clock installed with specific time");

    println!("Testing clock.unpin_all()...");
    clock.unpin_all().await?;
    println!("All timers unpinned");

    println!("=== All clock tests passed! ===");

    Ok(())
}
