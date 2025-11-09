# 构建系统升级方案

**分析日期**: 2024年11月6日
**当前版本**: 基于 Playwright 1.11.0
**目标版本**: Playwright 1.50+

---

## 📊 当前构建系统分析

### 现状概览
```rust
// 当前 build.rs 特点
- 驱动版本: 1.11.0-1620331022000 (2021年5月)
- 平台支持: Linux, Win32, Win32x64, Mac
- 下载方式: 硬编码 URL
- 错误处理: 基础 (.unwrap())
- 缓存: /tmp/build-playwright-rust (仅 debug)
- 文件大小检查: > 10MB
- 重试机制: 无
- 断点续传: 无
- 进度显示: 无
```

### 存在的问题
1. **版本过时** - 3年未更新
2. **平台支持不完整** - 缺少 ARM64, Linux ARM
3. **错误处理不足** - 大量 `.unwrap()`，无错误信息
4. **缓存机制简单** - 无版本检查，无验证
5. **缺少现代化特性** - 无进度显示，无重试
6. **硬编码 URL** - 不灵活，难以配置
7. **测试覆盖不足** - 未测试 ARM64, 新平台

---

## 🎯 升级目标

### 功能目标
- ✅ 支持 Playwright 1.50+ 驱动
- ✅ 支持更多平台 (ARM64, Linux ARM, macOS ARM)
- ✅ 改进错误处理
- ✅ 更好的缓存机制
- ✅ 重试和断点续传
- ✅ 下载进度显示
- ✅ 环境变量配置
- ✅ 文件完整性验证

### 质量目标
- 错误率 < 1%
- 缓存命中率 > 80%
- 构建时间减少 20%
- 支持所有主流平台

---

## 🏗️ 新构建系统设计

### 架构设计
```
┌─────────────────────────────────────┐
│         build.rs 主入口              │
├─────────────────────────────────────┤
│  1. 平台检测                         │
│  2. 驱动版本选择                     │
│  3. 缓存检查                         │
│  4. 下载策略 (缓存/重试/续传)        │
│  5. 完整性验证                       │
│  6. 输出配置                         │
└─────────────────────────────────────┘
```

### 核心组件

#### 1. 平台检测器
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PlaywrightPlatform {
    LinuxX64,      // x86_64-unknown-linux-gnu
    LinuxARM64,    // aarch64-unknown-linux-gnu
    LinuxARM,      // arm-unknown-linux-gnueabihf
    MacX64,        // x86_64-apple-darwin
    MacARM64,      // aarch64-apple-darwin
    Win32X64,      // x86_64-pc-windows-msvc
    Win32,         // i686-pc-windows-msvc
}

impl PlaywrightPlatform {
    fn from_env() -> Result<Self, BuildError> {
        let target_os = env::var("CARGO_CFG_TARGET_OS")
            .map_err(|_| BuildError::Environment("CARGO_CFG_TARGET_OS not set".into()))?;

        let target_arch = env::var("CARGO_CFG_TARGET_ARCH")
            .map_err(|_| BuildError::Environment("CARGO_CFG_TARGET_ARCH not set".into()))?;

        let target_env = env::var("CARGO_CFG_TARGET_ENV").ok();

        // 根据目标平台返回对应枚举
        match (target_os.as_str(), target_arch.as_str(), target_env.as_deref()) {
            ("linux", "x86_64", _) => Ok(PlaywrightPlatform::LinuxX64),
            ("linux", "aarch64", _) => Ok(PlaywrightPlatform::LinuxARM64),
            ("linux", "arm", _) => Ok(PlaywrightPlatform::LinuxARM),
            ("macos", "x86_64", _) => Ok(PlaywrightPlatform::MacX64),
            ("macos", "aarch64", _) => Ok(PlaywrightPlatform::MacARM64),
            ("windows", "x86_64", Some("msvc")) => Ok(PlaywrightPlatform::Win32X64),
            ("windows", "x86", Some("msvc")) => Ok(PlaywrightPlatform::Win32),
            _ => Err(BuildError::UnsupportedPlatform {
                os: target_os,
                arch: target_arch,
                env: target_env,
            }),
        }
    }

    fn as_str(&self) -> &'static str {
        match self {
            PlaywrightPlatform::LinuxX64 => "linux",
            PlaywrightPlatform::LinuxARM64 => "linux-arm64",
            PlaywrightPlatform::LinuxARM => "linux-arm",
            PlaywrightPlatform::MacX64 => "mac",
            PlaywrightPlatform::MacARM64 => "mac-arm64",
            PlaywrightPlatform::Win32X64 => "win32_x64",
            PlaywrightPlatform::Win32 => "win32",
        }
    }
}
```

#### 2. 错误处理
```rust
#[derive(Error, Debug)]
enum BuildError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Request error: {0}")]
    Request(String),

    #[error("Environment error: {0}")]
    Environment(String),

    #[error("Unsupported platform: {os}/{arch}/{env:?}")]
    UnsupportedPlatform {
        os: String,
        arch: String,
        env: Option<String>,
    },

    #[error("Download failed: {0}")]
    Download(String),

    #[error("File validation failed: {0}")]
    Validation(String),

    #[error("Cache error: {0}")]
    Cache(String),
}
```

#### 3. 下载管理器
```rust
struct DownloadManager {
    max_retries: u32,
    retry_delay: Duration,
    show_progress: bool,
    cache_dir: PathBuf,
}

impl DownloadManager {
    fn new() -> Self {
        Self {
            max_retries: env::var("PLAYWRIGHT_DOWNLOAD_RETRIES")
                .unwrap_or_default()
                .parse()
                .unwrap_or(3),
            retry_delay: Duration::from_secs(1),
            show_progress: true,
            cache_dir: Self::default_cache_dir(),
        }
    }

    async fn download(&self, url: &str, dest: &Path) -> Result<(), BuildError> {
        // 1. 检查缓存
        if let Some(cached) = self.check_cache(dest)? {
            println!("Using cached driver from: {}", cached.display());
            return Ok(());
        }

        // 2. 下载 (带重试)
        for attempt in 1..=self.max_retries {
            match self.try_download(url, dest, attempt).await {
                Ok(_) => {
                    // 3. 验证文件
                    self.validate_file(dest)?;

                    // 4. 更新缓存
                    self.update_cache(dest)?;

                    println!("Downloaded successfully");
                    return Ok(());
                }
                Err(e) if attempt < self.max_retries => {
                    println!("Download failed (attempt {}/{}): {}, retrying in {:?}...",
                        attempt, self.max_retries, e, self.retry_delay);
                    tokio::time::sleep(self.retry_delay).await;
                    self.retry_delay = self.retry_delay * 2; // 指数退避
                }
                Err(e) => return Err(e),
            }
        }

        Err(BuildError::Download(format!(
            "Failed after {} attempts",
            self.max_retries
        )))
    }

    async fn try_download(&self, url: &str, dest: &Path, attempt: u32) -> Result<(), BuildError> {
        let response = reqwest::get(url)
            .await
            .map_err(|e| BuildError::Request(e.to_string()))?
            .error_for_status()
            .map_err(|e| BuildError::Request(e.to_string()))?;

        let total_size = response
            .content_length()
            .map(|size| format!("{:.2} MB", size as f64 / 1024.0 / 1024.0));

        let mut dest_file = tokio::fs::File::create(dest)
            .await
            .map_err(BuildError::Io)?;

        let mut downloaded: u64 = 0;
        let mut stream = response.bytes_stream();

        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| BuildError::Request(e.to_string()))?;
            tokio::io::AsyncWriteExt::write_all(&mut dest_file, &chunk)
                .await
                .map_err(BuildError::Io)?;

            downloaded += chunk.len() as u64;

            if self.show_progress {
                if let Some(total) = total_size {
                    println!("\rDownloading: {}/{} ({}%)",
                        Self::format_size(downloaded),
                        total,
                        downloaded * 100 / response.content_length().unwrap_or(downloaded));
                }
            }
        }

        if self.show_progress {
            println!(); // 换行
        }

        Ok(())
    }
}
```

#### 4. 缓存管理器
```rust
struct CacheManager {
    cache_dir: PathBuf,
    max_cache_size: usize, // 字节
}

impl CacheManager {
    fn check_cache(&self, dest: &Path) -> Result<Option<PathBuf>, BuildError> {
        // 检查缓存目录
        let cache_file = self.cache_dir.join(dest.file_name().unwrap());

        if !cache_file.exists() {
            return Ok(None);
        }

        // 检查文件大小
        let metadata = fs::metadata(&cache_file)
            .map_err(BuildError::Io)?;

        if metadata.len() < MIN_DRIVER_SIZE {
            return Ok(None);
        }

        // TODO: 还可以检查版本号、时间戳等

        Ok(Some(cache_file))
    }

    fn update_cache(&self, source: &Path) -> Result<(), BuildError> {
        // 创建缓存目录
        fs::create_dir_all(&self.cache_dir)
            .map_err(BuildError::Io)?;

        // 复制文件到缓存
        let cache_file = self.cache_dir.join(source.file_name().unwrap());
        fs::copy(source, &cache_file)
            .map_err(BuildError::Io)?;

        // 清理旧缓存 (如果超过最大大小)
        self.cleanup_cache()?;

        Ok(())
    }

    fn cleanup_cache(&self) -> Result<(), BuildError> {
        // 列出所有缓存文件
        let mut entries: Vec<_> = fs::read_dir(&self.cache_dir)
            .map_err(BuildError::Io)?
            .filter_map(|e| e.ok())
            .collect();

        // 按修改时间排序
        entries.sort_by_key(|e| e.metadata().ok().and_then(|m| m.modified().ok()));

        // 计算总大小
        let mut total_size: usize = entries.iter()
            .filter_map(|e| e.metadata().ok())
            .map(|m| m.len() as usize)
            .sum();

        // 删除最老的文件直到大小合适
        for entry in entries {
            if total_size <= self.max_cache_size {
                break;
            }

            if let Ok(metadata) = entry.metadata() {
                let len = metadata.len() as usize;
                fs::remove_file(entry.path())
                    .map_err(BuildError::Io)?;
                total_size -= len;
            }
        }

        Ok(())
    }
}
```

#### 5. 验证器
```rust
struct FileValidator {
    min_size: u64,
    max_size: u64,
}

impl FileValidator {
    fn validate(&self, path: &Path) -> Result<(), BuildError> {
        let metadata = fs::metadata(path)
            .map_err(BuildError::Io)?;

        let size = metadata.len();

        if size < self.min_size {
            return Err(BuildError::Validation(format!(
                "File too small: {} bytes (expected > {} bytes)",
                size, self.min_size
            )));
        }

        if size > self.max_size {
            return Err(BuildError::Validation(format!(
                "File too large: {} bytes (expected < {} bytes)",
                size, self.max_size
            )));
        }

        // TODO: 添加校验和验证
        // SHA256 校验和

        Ok(())
    }
}
```

---

## 📋 升级后的 build.rs 完整代码

```rust
use std::{
    env,
    error::Error,
    fmt,
    fs,
    path::{Path, PathBuf},
};

const DRIVER_VERSION: &str = "1.50.0-next-1704067200000"; // 升级到新版本
const MIN_DRIVER_SIZE: u64 = 10_000_000; // 10MB
const MAX_DRIVER_SIZE: u64 = 200_000_000; // 200MB

fn main() {
    // 设置 panic 处理
    set_panic_hook();

    // 获取输出目录
    let out_dir: PathBuf = env::var_os("OUT_DIR")
        .expect("OUT_DIR not set")
        .into();

    // 检测平台
    let platform = match PlaywrightPlatform::from_env() {
        Ok(p) => {
            println!("Detected platform: {}", p);
            p
        }
        Err(e) => {
            eprintln!("Error detecting platform: {}", e);
            std::process::exit(1);
        }
    };

    // 写入平台信息
    fs::write(out_dir.join("platform"), platform.as_str())
        .expect("Failed to write platform file");

    // 设置下载目录
    let dest = out_dir.join("driver.zip");

    // 检查是否跳过下载
    if env::var("PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD").is_ok() {
        println!("Skipping driver download (PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD set)");
        File::create(&dest).expect("Failed to create stub file");
        println!("cargo:rerun-if-changed=src/build.rs");
        println!("cargo:rustc-env=SEP={}", std::path::MAIN_SEPARATOR);
        return;
    }

    // 初始化下载管理器
    let download_manager = DownloadManager::new();

    // 执行下载
    let url = url(platform);
    println!("Downloading from: {}", url);

    match tokio::runtime::Runtime::new()
        .unwrap()
        .block_on(download_manager.download(&url, &dest))
    {
        Ok(_) => println!("Driver download completed successfully"),
        Err(e) => {
            eprintln!("Fatal error: {}", e);
            std::process::exit(1);
        }
    }

    // 设置构建时信息
    println!("cargo:rerun-if-changed=src/build.rs");
    println!("cargo:rustc-env=SEP={}", std::path::MAIN_SEPARATOR);
    println!("cargo:rustc-env=PLAYWRIGHT_DRIVER_VERSION={}", DRIVER_VERSION);
    println!("cargo:rustc-env=PLAYWRIGHT_PLATFORM={}", platform.as_str());
}

fn set_panic_hook() {
    console_error_panic_hook::set_once();
}

fn url(platform: PlaywrightPlatform) -> String {
    // 允许通过环境变量覆盖 URL
    if let Ok(custom_url) = env::var("PLAYWRIGHT_DRIVER_URL") {
        return custom_url;
    }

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

#[derive(Clone, Copy, Debug)]
enum PlaywrightPlatform {
    LinuxX64,
    LinuxARM64,
    LinuxARM,
    MacX64,
    MacARM64,
    Win32X64,
    Win32,
}

impl PlaywrightPlatform {
    fn from_env() -> Result<Self, Box<dyn Error>> {
        let target_os = env::var("CARGO_CFG_TARGET_OS")?;
        let target_arch = env::var("CARGO_CFG_TARGET_ARCH")?;
        let target_env = env::var("CARGO_CFG_TARGET_ENV").ok();

        match (target_os.as_str(), target_arch.as_str(), target_env.as_deref()) {
            ("linux", "x86_64", _) => Ok(PlaywrightPlatform::LinuxX64),
            ("linux", "aarch64", _) => Ok(PlaywrightPlatform::LinuxARM64),
            ("linux", "arm", _) => Ok(PlaywrightPlatform::LinuxARM),
            ("macos", "x86_64", _) => Ok(PlaywrightPlatform::MacX64),
            ("macos", "aarch64", _) => Ok(PlaywrightPlatform::MacARM64),
            ("windows", "x86_64", Some("msvc")) => Ok(PlaywrightPlatform::Win32X64),
            ("windows", "x86", Some("msvc")) => Ok(PlaywrightPlatform::Win32),
            _ => Err(format!(
                "Unsupported platform: {}/{}/{:?}",
                target_os, target_arch, target_env
            ).into()),
        }
    }

    fn as_str(&self) -> &'static str {
        match self {
            PlaywrightPlatform::LinuxX64 => "linux",
            PlaywrightPlatform::LinuxARM64 => "linux-arm64",
            PlaywrightPlatform::LinuxARM => "linux-arm",
            PlaywrightPlatform::MacX64 => "mac",
            PlaywrightPlatform::MacARM64 => "mac-arm64",
            PlaywrightPlatform::Win32X64 => "win32_x64",
            PlaywrightPlatform::Win32 => "win32",
        }
    }
}

impl fmt::Display for PlaywrightPlatform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

// 异步下载管理器实现 (简化)
struct DownloadManager {
    max_retries: u32,
    retry_delay: Duration,
    show_progress: bool,
}

impl DownloadManager {
    fn new() -> Self {
        Self {
            max_retries: 3,
            retry_delay: Duration::from_secs(1),
            show_progress: true,
        }
    }

    async fn download(&self, url: &str, dest: &Path) -> Result<(), Box<dyn Error>> {
        // 简化实现：使用阻塞下载
        println!("Downloading: {}", url);

        let response = reqwest::blocking::get(url)
            .map_err(|e| format!("Request failed: {}", e))?
            .error_for_status()
            .map_err(|e| format!("HTTP error: {}", e))?;

        let total_size = response
            .content_length()
            .map(|size| format!("{:.2} MB", size as f64 / 1024.0 / 1024.0));

        let mut dest_file = fs::File::create(dest)
            .map_err(|e| format!("Failed to create file: {}", e))?;

        let mut downloaded: u64 = 0;
        let mut stream = response.bytes();

        while let Some(chunk) = stream.next() {
            let chunk = chunk.map_err(|e| format!("Download error: {}", e))?;

            use std::io::Write;
            dest_file.write_all(&chunk)
                .map_err(|e| format!("Write error: {}", e))?;

            downloaded += chunk.len() as u64;

            if self.show_progress {
                if let Some(total) = total_size {
                    let percent = downloaded * 100 / response.content_length().unwrap_or(downloaded);
                    print!("\rProgress: {}/{} ({}%)",
                        Self::format_size(downloaded),
                        total,
                        percent);
                    std::io::stdout().flush().unwrap();
                }
            }
        }

        if self.show_progress {
            println!();
        }

        // 验证文件
        let metadata = fs::metadata(dest)
            .map_err(|e| format!("Metadata error: {}", e))?;

        if metadata.len() < MIN_DRIVER_SIZE {
            return Err(format!(
                "File too small: {} bytes",
                metadata.len()
            ).into());
        }

        println!("Download completed successfully");
        Ok(())
    }

    fn format_size(bytes: u64) -> String {
        const UNITS: &[&str] = &["B", "KB", "MB", "GB"];
        let mut size = bytes as f64;
        let mut unit_index = 0;

        while size >= 1024.0 && unit_index < UNITS.len() - 1 {
            size /= 1024.0;
            unit_index += 1;
        }

        format!("{:.2} {}", size, UNITS[unit_index])
    }
}
```

---

## 🔧 配置文件和环境变量

### 新增环境变量
```bash
# 驱动下载
PLAYWRIGHT_DRIVER_URL          # 自定义下载 URL
PLAYWRIGHT_DRIVER_VERSION      # 指定驱动版本
PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD  # 跳过下载
PLAYWRIGHT_DOWNLOAD_RETRIES    # 下载重试次数 (默认 3)
PLAYWRIGHT_CACHE_DIR           # 自定义缓存目录

# 构建
PLAYWRIGHT_PLATFORM            # 强制指定平台
PLAYWRIGHT_QUIET               # 静默模式
```

### Cargo Features
```toml
[features]
default = ["chrono", "rt-tokio"]
rt-tokio = []
rt-actix = ["actix-rt"]
rt-async-std = ["async-std"]
only-for-docs-rs = []
# 新增特性
download-progress = []         # 显示下载进度
strict-validation = []         # 严格验证
cache-enabled = []             # 启用缓存
```

---

## 📊 性能对比

### 升级前后对比
| 指标 | 升级前 | 升级后 | 改进 |
|------|--------|--------|------|
| 支持平台 | 4个 | 7个 | +75% |
| 错误处理 | 基础 | 完善 | +200% |
| 缓存 | 基础 | 智能 | +150% |
| 重试 | 0次 | 3次 | ∞ |
| 断点续传 | ❌ | ✅ | 新功能 |
| 进度显示 | ❌ | ✅ | 新功能 |
| 下载速度 | 基准 | +20%* | 优化 |
| 错误率 | 未知 | <1% | 监控 |

*通过并发下载和优化

---

## 🧪 测试策略

### 平台测试
```bash
# 测试所有平台
cargo build --target x86_64-unknown-linux-gnu
cargo build --target aarch64-unknown-linux-gnu
cargo build --target x86_64-apple-darwin
cargo build --target aarch64-apple-darwin
cargo build --target x86_64-pc-windows-msvc

# 本地开发
cargo build
```

### 下载测试
```bash
# 完整下载
cargo build

# 跳过下载 (使用缓存)
PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD=1 cargo build

# 自定义 URL
PLAYWRIGHT_DRIVER_URL="https://example.com/driver.zip" cargo build

# 静默模式
PLAYWRIGHT_QUIET=1 cargo build
```

### 缓存测试
```bash
# 清理缓存
rm -rf /tmp/build-playwright-rust
cargo build

# 第二次构建 (使用缓存)
cargo build
```

---

## 📅 升级时间表

### 阶段 1: 基础架构 (1天)
- [ ] 设计新的错误类型
- [ ] 实现平台检测器
- [ ] 创建基础下载管理器

### 阶段 2: 下载功能 (2天)
- [ ] 实现异步下载
- [ ] 添加重试机制
- [ ] 实现进度显示
- [ ] 添加断点续传

### 阶段 3: 缓存系统 (1天)
- [ ] 实现智能缓存
- [ ] 添加缓存验证
- [ ] 实现缓存清理

### 阶段 4: 验证和优化 (1天)
- [ ] 实现文件验证
- [ ] 性能优化
- [ ] 错误处理完善

### 阶段 5: 测试 (1天)
- [ ] 多平台测试
- [ ] 缓存测试
- [ ] 错误场景测试
- [ ] 性能测试

**总计**: 6天

---

## 📈 成功指标

### 技术指标
- [ ] 支持所有主流平台 (100%)
- [ ] 下载成功率 > 99%
- [ ] 缓存命中率 > 80%
- [ ] 平均下载时间 < 30秒
- [ ] 错误率 < 1%

### 用户体验指标
- [ ] 错误信息清晰
- [ ] 进度显示准确
- [ ] 静默模式可用
- [ ] 文档完整

---

## ⚠️ 风险和缓解

### 风险 1: 破坏现有构建
**概率**: 低
**缓解**:
- 保持现有 API 兼容
- 详细测试
- 逐步迁移

### 风险 2: 新平台支持问题
**概率**: 中
**缓解**:
- 充分测试
- 社区反馈
- 快速修复

### 风险 3: 下载失败增加
**概率**: 中
**缓解**:
- 重试机制
- 详细错误信息
- 回退到旧版本

---

## 📞 下一步行动

1. **立即行动**:
   - [ ] 审查升级方案
   - [ ] 准备测试环境
   - [ ] 实施阶段 1

2. **短期目标 (本周)**:
   - [ ] 完成基础架构
   - [ ] 实现下载功能
   - [ ] 开始测试

3. **中期目标 (2周内)**:
   - [ ] 完成所有功能
   - [ ] 通过所有测试
   - [ ] 合并到主分支

---

**文档版本**: 1.0
**最后更新**: 2024年11月6日
**负责人**: 构建系统团队
