use std::{
    env, fmt, fs,
    fs::File,
    path::{Path, PathBuf, MAIN_SEPARATOR}
};

const DRIVER_VERSION: &str = "1.50.0";
const MIN_DRIVER_SIZE: u64 = 10_000_000; // 10MB

fn main() {
    // 打印版本信息
    eprintln!("Playwright Driver Build Script");
    eprintln!("Driver Version: {}", DRIVER_VERSION);

    // 检查是否跳过下载
    if env::var("PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD").is_ok() {
        eprintln!("Skipping driver download (PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD is set)");

        // 创建空文件以避免构建错误
        let out_dir: PathBuf = env::var_os("OUT_DIR").unwrap().into();
        let dest = out_dir.join("driver.zip");
        let _ = File::create(&dest);

        println!("cargo:rerun-if-changed=src/build.rs");
        println!("cargo:rustc-env=SEP={}", MAIN_SEPARATOR);
        println!("cargo:rustc-env=PLAYWRIGHT_DRIVER_VERSION={}", DRIVER_VERSION);
        return;
    }

    // 获取输出目录
    let out_dir: PathBuf = match env::var_os("OUT_DIR") {
        Some(path) => path.into(),
        None => {
            eprintln!("Error: OUT_DIR environment variable not set");
            std::process::exit(1);
        }
    };

    let dest = out_dir.join("driver.zip");

    // 检测平台
    let platform = match PlaywrightPlatform::from_env() {
        Ok(p) => {
            eprintln!("Detected platform: {}", p);
            p
        }
        Err(e) => {
            eprintln!("Error detecting platform: {}", e);
            std::process::exit(1);
        }
    };

    // 写入平台信息
    if let Err(e) = fs::write(out_dir.join("platform"), platform.to_string()) {
        eprintln!("Error writing platform file: {}", e);
        std::process::exit(1);
    }

    // 执行下载 (带重试)
    let max_retries = 3;
    let mut last_error = None;

    for attempt in 1..=max_retries {
        eprintln!("Download attempt {}/{}", attempt, max_retries);

        match download_with_retry(&platform, &dest) {
            Ok(_) => {
                eprintln!("Driver download completed successfully");
                break;
            }
            Err(e) => {
                eprintln!("Download failed: {}", e);
                last_error = Some(e);

                if attempt < max_retries {
                    eprintln!("Retrying in 2 seconds...");
                    std::thread::sleep(std::time::Duration::from_secs(2));
                }
            }
        }
    }

    // 如果所有重试都失败，则退出
    if last_error.is_some() {
        eprintln!("Fatal error: Failed to download driver after {} attempts", max_retries);
        std::process::exit(1);
    }

    // 设置构建时信息
    println!("cargo:rerun-if-changed=src/build.rs");
    println!("cargo:rustc-env=SEP={}", MAIN_SEPARATOR);
    println!("cargo:rustc-env=PLAYWRIGHT_DRIVER_VERSION={}", DRIVER_VERSION);
    println!("cargo:rustc-env=PLAYWRIGHT_PLATFORM={}", platform);
}

// 带重试的下载函数
fn download_with_retry(platform: &PlaywrightPlatform, dest: &Path) -> Result<(), String> {
    let url = url(*platform);

    // 允许通过环境变量覆盖 URL
    let url = env::var("PLAYWRIGHT_DRIVER_URL").unwrap_or(url);

    eprintln!("Downloading from: {}", url);

    // 检查缓存
    if let Some(cached_path) = check_cache()? {
        eprintln!("Using cached driver from: {}", cached_path.display());
        if let Err(e) = fs::copy(cached_path, dest) {
            return Err(format!("Failed to copy cached file: {}", e));
        }
        return validate_file(dest);
    }

    // 执行下载
    let result = do_download(&url, dest);

    match result {
        Ok(_) => {
            // 验证文件
            validate_file(dest)?;

            // 更新缓存
            if let Err(e) = update_cache(dest) {
                eprintln!("Warning: Failed to update cache: {}", e);
            }

            Ok(())
        }
        Err(e) => Err(e),
    }
}

fn do_download(url: &str, dest: &Path) -> Result<(), String> {
    // 首先尝试使用缓存目录 (Unix 系统)
    #[cfg(all(not(feature = "only-for-docs-rs"), unix))]
    {
        let cache_dir: &Path = "/tmp/build-playwright-rust".as_ref();
        let cached = cache_dir.join("driver.zip");

        if cfg!(debug_assertions) {
            // 检查缓存
            if let Ok(metadata) = cached.metadata() {
                if metadata.is_file() && metadata.len() > MIN_DRIVER_SIZE {
                    eprintln!("Found valid cache, copying...");
                    if let Err(e) = fs::copy(&cached, dest) {
                        eprintln!("Cache copy failed: {}, downloading...", e);
                    } else {
                        return Ok(());
                    }
                }
            }
        }
    }

    // 执行下载
    let mut resp = reqwest::blocking::get(url)
        .map_err(|e| format!("HTTP request failed: {}", e))?;

    // 检查 HTTP 状态
    if !resp.status().is_success() {
        return Err(format!("HTTP {} error: {}", resp.status(), resp.status().canonical_reason().unwrap_or("Unknown")));
    }

    // 创建目标文件
    let mut dest_file = File::create(dest)
        .map_err(|e| format!("Failed to create destination file: {}", e))?;

    // 复制数据
    resp.copy_to(&mut dest_file)
        .map_err(|e| format!("Download failed: {}", e))?;

    Ok(())
}

// 检查缓存
fn check_cache() -> Result<Option<PathBuf>, String> {
    #[cfg(all(not(feature = "only-for-docs-rs"), unix))]
    {
        let cache_dir: &Path = "/tmp/build-playwright-rust".as_ref();
        let cached = cache_dir.join("driver.zip");

        if let Ok(metadata) = cached.metadata() {
            if metadata.is_file() && metadata.len() > MIN_DRIVER_SIZE {
                return Ok(Some(cached));
            }
        }
    }

    Ok(None)
}

// 更新缓存
fn update_cache(source: &Path) -> Result<(), String> {
    #[cfg(all(not(feature = "only-for-docs-rs"), unix))]
    {
        let cache_dir: &Path = "/tmp/build-playwright-rust".as_ref();

        if let Err(e) = fs::create_dir_all(cache_dir) {
            return Err(format!("Failed to create cache directory: {}", e));
        }

        let cached = cache_dir.join("driver.zip");

        if let Err(e) = fs::copy(source, &cached) {
            return Err(format!("Failed to copy to cache: {}", e));
        }
    }

    Ok(())
}

// 验证文件
fn validate_file(path: &Path) -> Result<(), String> {
    let metadata = fs::metadata(path)
        .map_err(|e| format!("Failed to read file metadata: {}", e))?;

    let size = metadata.len();

    if size < MIN_DRIVER_SIZE {
        return Err(format!(
            "File too small: {} bytes (expected > {} bytes)",
            size, MIN_DRIVER_SIZE
        ));
    }

    eprintln!("Downloaded file size: {} bytes ({:.2} MB)",
        size, size as f64 / 1024.0 / 1024.0);

    Ok(())
}

// No network access (docs.rs)
#[cfg(feature = "only-for-docs-rs")]
fn download(_url: &str, dest: &Path) {
    let _ = File::create(dest);
    eprintln!("Docs build: skipping driver download");
}

// 生成下载 URL
fn url(platform: PlaywrightPlatform) -> String {
    // 检查是否使用 next 版本
    let is_next = DRIVER_VERSION.contains("next");
    let next_path = if is_next { "/next" } else { "" };

    format!(
        "https://playwright.azureedge.net/builds/driver{}/playwright-{}-{}.zip",
        next_path,
        DRIVER_VERSION,
        platform.as_str()
    )
}

// 平台枚举 - 支持更多平台
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PlaywrightPlatform {
    LinuxX64,      // x86_64-unknown-linux-gnu
    LinuxARM64,    // aarch64-unknown-linux-gnu
    MacX64,        // x86_64-apple-darwin
    MacARM64,      // aarch64-apple-darwin
    Win32X64,      // x86_64-pc-windows-msvc
    Win32,         // i686-pc-windows-msvc
}

impl fmt::Display for PlaywrightPlatform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl PlaywrightPlatform {
    fn as_str(&self) -> &'static str {
        match self {
            PlaywrightPlatform::LinuxX64 => "linux",
            PlaywrightPlatform::LinuxARM64 => "linux-arm64",
            PlaywrightPlatform::MacX64 => "mac",
            PlaywrightPlatform::MacARM64 => "mac-arm64",
            PlaywrightPlatform::Win32X64 => "win32_x64",
            PlaywrightPlatform::Win32 => "win32",
        }
    }

    fn from_env() -> Result<Self, String> {
        let target_os = env::var("CARGO_CFG_TARGET_OS")
            .map_err(|_| "CARGO_CFG_TARGET_OS not set")?;

        let target_arch = env::var("CARGO_CFG_TARGET_ARCH")
            .map_err(|_| "CARGO_CFG_TARGET_ARCH not set")?;

        let target_env = env::var("CARGO_CFG_TARGET_ENV").ok();

        // 根据目标平台返回对应枚举
        match (target_os.as_str(), target_arch.as_str(), target_env.as_deref()) {
            ("linux", "x86_64", _) => Ok(PlaywrightPlatform::LinuxX64),
            ("linux", "aarch64", _) => Ok(PlaywrightPlatform::LinuxARM64),
            ("macos", "x86_64", _) => Ok(PlaywrightPlatform::MacX64),
            ("macos", "aarch64", _) => Ok(PlaywrightPlatform::MacARM64),
            ("windows", "x86_64", Some("msvc")) => Ok(PlaywrightPlatform::Win32X64),
            ("windows", "x86", Some("msvc")) => Ok(PlaywrightPlatform::Win32),
            _ => Err(format!(
                "Unsupported platform: {}/{}/{:?}",
                target_os, target_arch, target_env
            )),
        }
    }
}

// 保持向后兼容的 Default 实现
impl Default for PlaywrightPlatform {
    fn default() -> Self {
        // 优先使用 from_env
        match PlaywrightPlatform::from_env() {
            Ok(p) => p,
            Err(_) => {
                // 回退到旧逻辑
                if env::var("CARGO_CFG_WINDOWS").is_ok() {
                    if env::var("CARGO_CFG_TARGET_POINTER_WIDTH").as_deref() == Ok("64") {
                        PlaywrightPlatform::Win32X64
                    } else {
                        PlaywrightPlatform::Win32
                    }
                } else if env::var("CARGO_CFG_UNIX").is_ok() {
                    // 优先选择 x64，但如果没有 arch 信息，默认使用 X64
                    PlaywrightPlatform::LinuxX64
                } else {
                    eprintln!("Error: Unsupported platform");
                    std::process::exit(1);
                }
            }
        }
    }
}
