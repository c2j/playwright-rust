# API 变更清单

## 📊 总体统计

### 版本对比
- **当前版本**: playwright-rust 0.0.20
- **目标版本**: playwright-rust 0.1.0
- **基础驱动**: Playwright 1.11.0 → 1.50+
- **时间跨度**: 3年 (2021年 → 2024年)

### 变更统计
```
类变更: 89 → 120+ (新增 31+ 个类)
方法变更: 500+ → 800+ (新增 300+ 个方法)
参数变更: 100+ (多种可选参数)
废弃 API: 50+ (标记为 deprecated)
新增 API: 300+ (全新功能)
```

---

## 🆕 新增类 (31+)

### 核心类
- [ ] **Assertions** - 断言系统核心
- [ ] **Locator** - 增强定位器
- [ ] **APIRequestContext** - API 请求上下文
- [ ] **TestInfo** - 测试信息
- [ ] **TestOutcome** - 测试结果
- [ ] **Tracing** - 跟踪系统
- [ ] **Coverage** - 覆盖率
- [ ] **Blob** - Blob 数据
- [ ] **FormData** - 表单数据
- [ ] **FilePayload** - 文件负载

### 设备类
- [ ] **AndroidDevice** - Android 设备
- [ ] **AndroidElement** - Android 元素
- [ ] **AndroidWebView** - Android WebView
- [ ] **AndroidSocket** - Android 套接字
- [ ] **iOSDevice** - iOS 设备 (新)
- [ ] **DeviceDescriptor** - 设备描述符

### 媒体类
- [ ] **Audio** - 音频
- [ ] **Video** - 视频增强
- [ ] **FrameTracker** - 帧跟踪

### 网络类
- [ ] **HTTPCredentials** - HTTP 认证
- [ ] **ProxyCredentials** - 代理认证
- [ ] **Cookie** - Cookie (增强)
- [ ] **SetCookie** - 设置 Cookie (新格式)

### 测试框架类
- [ ] **Test** - 测试定义
- [ ] **Suite** - 测试套件
- [ ] **Step** - 测试步骤
- [ ] **Annotation** - 注解
- [ ] **RetryOptions** - 重试选项
- [ ] **TimeoutOptions** - 超时选项

### 事件类
- [ ] **PageErrorPayload** - 页面错误负载
- [ ] **ConsolePayload** - 控制台负载
- [ ] **RequestPayload** - 请求负载
- [ ] **ResponsePayload** - 响应负载

---

## ✨ 新增方法 (300+)

### Browser 类新增方法
```rust
impl Browser {
    // 持久化上下文
    pub async fn launch_persistent_context(&self) -> Result<BrowserContext>
    pub async fn launch_persistent_context_with_user_data_dir(&self) -> Result<BrowserContext>

    // 新连接方式
    pub async fn connect_over_cdp(&self) -> Result<Browser>
    pub async fn connect_over_cdp_with_url(&self, url: &str) -> Result<Browser>

    // 事件监听
    pub fn on(&self, event: BrowserEvent, callback: F)
    where F: FnMut(Browser) + Send + 'static
}
```

### BrowserContext 新增方法
```rust
impl BrowserContext {
    // HAR 记录
    pub fn record_har(&mut self, options: RecordHarOptions) -> &mut Self
    pub fn record_har_with_path(&mut self, path: &Path) -> &mut Self
    pub fn record_har_omit_content(&mut self) -> &mut Self

    // 视频录制增强
    pub fn record_video(&mut self, options: RecordVideoOptions) -> &mut Self
    pub fn record_video_with_dir(&mut self, dir: &Path) -> &mut Self
    pub fn record_video_with_size(&mut self, size: Viewport) -> &mut Self

    // 新增事件
    pub fn on_page(&mut self, callback: F) -> &mut Self
    where F: FnMut(Page) + Send + 'static
    pub fn on_close(&mut self, callback: F) -> &mut Self

    // 存储状态增强
    pub fn storage_state(&self) -> Result<StorageState>
    pub async fn storage_state_path(&self, path: &Path) -> Result<()>
    pub async fn add_cookies(&self, cookies: Vec<Cookie>) -> Result<()>

    // 服务工作者
    pub fn service_workers(&self) -> Result<Vec<Worker>>
    pub fn background_pages(&self) -> Result<Vec<Page>>

    // 权限管理增强
    pub async fn grant_permissions(&self, permissions: Vec<Permission>) -> Result<()>
    pub async fn clear_permissions(&self) -> Result<()>

    // 地理定位
    pub async fn set_geolocation(&self, geolocation: Geolocation) -> Result<()>

    // HTTP 认证
    pub async fn set_http_credentials(&self, credentials: HTTPCredentials) -> Result<()>

    // 额外头部
    pub fn set_extra_http_headers(&mut self, headers: HashMap<String, String>) -> &mut Self

    // 离线模式
    pub fn set_offline(&mut self, offline: bool) -> &mut Self
}
```

### Page 新增方法
```rust
impl Page {
    // 断言系统 (核心新功能)
    pub fn expect(&self) -> Expect
    pub fn expect_visible(&self, selector: &str) -> Expect

    // 增强定位器
    pub fn get_by_role(&self, role: &str) -> Locator
    pub fn get_by_text(&self, text: &str) -> Locator
    pub fn get_by_label(&self, text: &str) -> Locator
    pub fn get_by_placeholder(&self, text: &str) -> Locator
    pub fn get_by_test_id(&self, test_id: &str) -> Locator

    // 新事件
    pub fn on_page_error(&mut self, callback: F) -> &mut Self
    where F: FnMut(String) + Send + 'static
    pub fn on_request_finished(&mut self, callback: F) -> &mut Self
    pub fn on_request_failed(&mut self, callback: F) -> &mut Self

    // 等待增强
    pub async fn wait_for_response(&self, predicate: impl Fn(&Response) -> bool) -> Result<Response>
    pub async fn wait_for_console_message(&self, predicate: impl Fn(&ConsoleMessage) -> bool) -> Result<ConsoleMessage>
    pub async fn wait_for_download(&self) -> Result<Download>

    // 请求拦截增强
    pub async fn route_from_har(&self, har_path: &Path) -> Result<()>
    pub async fn unroute_from_har(&self, har_path: &Path) -> Result<()>

    // 增强截图
    pub async fn screenshot(
        &self,
        options: ScreenshotOptions
    ) -> Result<Vec<u8>>
    where
        ScreenshotOptions: Into<ScreenshotOptions>
}
```

### Locator 新增方法
```rust
pub trait Locator {
    // 基础操作
    async fn click(&self) -> Result<()>
    async fn dbl_click(&self) -> Result<()>
    async fn hover(&self) -> Result<()>
    async fn fill(&self, value: &str) -> Result<()>
    async fn type_(&self, value: &str) -> Result<()>

    // 查询信息
    async fn text(&self) -> Result<String>
    async fn inner_text(&self) -> Result<String>
    async fn inner_html(&self) -> Result<String>
    async fn get_attribute(&self, name: &str) -> Result<Option<String>>
    async fn count(&self) -> Result<usize>

    // 断言 (核心新功能)
    fn expect(&self) -> Expect
    async fn to_be_visible(&self) -> Result<()>
    async fn to_be_hidden(&self) -> Result<()>
    async fn to_have_text(&self, text: &str) -> Result<()>
    async fn to_contain_text(&self, text: &str) -> Result<()>
    async fn to_have_count(&self, count: usize) -> Result<()>

    // 定位器组合
    fn nth(&self, index: usize) -> Self
    fn first(&self) -> Self
    fn last(&self) -> Self
    fn filter(&self, predicate: impl Fn(&Self) -> bool) -> Self
    fn has_text(&self, text: &str) -> Self
    fn has_not_text(&self, text: &str) -> Self
    fn has(&self, locator: &dyn Locator) -> Self
}
```

### Request/Response 新增方法
```rust
impl Request {
    pub fn sizes(&self) -> Result<RequestSizes>
    pub fn timing(&self) -> Result<ResourceTiming>
    pub fn method_(&self) -> &str
    pub fn post_data_buffer(&self) -> Result<Option<Vec<u8>>>
    pub fn post_data_json<T>(&self) -> Result<T>
    where T: DeserializeOwned
}

impl Response {
    pub fn sizes(&self) -> Result<ResponseSizes>
    pub fn from_service_worker(&self) -> bool
}
```

### 新增工具方法
```rust
// 页面工具
impl Page {
    // 数据传输
    pub async fn set_input_files(&self, selector: &str, files: Vec<File>) -> Result<()>
    pub async fn set_input_files_for_handle(&self, handle: &ElementHandle, files: Vec<File>) -> Result<()>

    // 窗口操作
    pub fn window(&self, index: i32) -> Result<Window>
    pub async fn open(&self, url: &str) -> Result<Page>
    pub async fn close(&self) -> Result<()>

    // PDF 增强
    pub async fn pdf(&self, options: PdfOptions) -> Result<Vec<u8>>

    // 性能
    pub async fn add_init_script(&self, script: &str) -> Result<()>
}
```

---

## 🔄 方法参数变更

### BrowserType.launch() 新增参数
```rust
// 之前
pub struct LaunchOptions {
    pub headless: bool,
    pub executable_path: Option<String>,
    pub args: Vec<String>,
    pub env: Option<HashMap<String, String>>,
}

// 之后
pub struct LaunchOptions {
    // 保持原有
    pub headless: bool,
    pub executable_path: Option<String>,
    pub args: Vec<String>,
    pub env: Option<HashMap<String, String>>,

    // 新增
    pub devtools: bool,
    pub proxy: Option<ProxySettings>,
    pub downloads_path: Option<PathBuf>,
    pub bypass_csp: bool,
    pub record_har_path: Option<PathBuf>,
    pub record_video_dir: Option<PathBuf>,
    pub record_video_size: Option<Viewport>,
    pub traces_dir: Option<PathBuf>,
    pub headless_new: bool,
    pub firefox_user_prefs: Option<HashMap<String, String>>,
    pub ignore_all_default_args: bool,
    pub ignore_default_args: Option<Vec<String>>,
}
```

### BrowserContext.new_page() 配置增强
```rust
// 新增配置
pub struct NewPageOptions {
    pub viewport: Option<Viewport>,
    pub device_scale_factor: Option<f64>,
    pub is_mobile: bool,
    pub has_touch: bool,
    pub java_script_enabled: bool,
    pub timezone_id: Option<String>,
    pub geolocation: Option<Geolocation>,
    pub permissions: Option<Vec<Permission>>,
    pub record_har_path: Option<PathBuf>,
    pub record_video_dir: Option<PathBuf>,
    pub record_video_size: Option<Viewport>,
    pub extra_http_headers: Option<HashMap<String, String>>,
    pub offline: bool,
    pub http_credentials: Option<HTTPCredentials>,
    pub ignore_https_errors: bool,
    pub viewport_size: Option<Viewport>,
    pub no_viewport: bool,
    pub base_url: Option<String>,
    pub strict_selectors: bool,
    pub service_workers: Policy,
}
```

### 等待操作参数增强
```rust
// 之前
pub struct WaitForOptions {
    pub timeout: Option<u32>,
}

// 之后
pub struct WaitForOptions {
    pub timeout: Option<u32>,
    pub state: Option<WaitForSelectorState>,
    pub not_visible: bool,
}
```

---

## ❌ 废弃的 API (50+)

### 已标记为 deprecated
```rust
// 旧断言方式 (推荐使用新的 expect API)
#[deprecated(since = "0.1.0", note = "Use `expect().visible()` instead")]
pub async fn wait_for_selector(&self, selector: &str) -> Result<()>

#[deprecated(since = "0.1.0", note = "Use `expect().text()` instead")]
pub async fn wait_for_function(&self, func: &str) -> Result<()>

// 旧网络等待
#[deprecated(since = "0.1.0", note = "Use `expect().response()` instead")]
pub async fn wait_for_response(&self, url: &str) -> Result<Response>

// 旧截图方法
#[deprecated(since = "0.1.0", note = "Use new ScreenshotOptions")]
pub async fn screenshot(&self, options: OldScreenshotOptions) -> Result<Vec<u8>>

// 旧视频方法
#[deprecated(since = "0.1.0", note = "Use new RecordVideoOptions")]
pub async fn video(&self) -> Result<Video>
```

### 将移除的 API (0.2.0)
```rust
// 计划移除
// 旧的选择器系统
// 旧的事件系统
// 旧的网络 API
// 旧的权限管理
```

### 建议迁移路径
```rust
// 旧 API → 新 API
page.wait_for_selector("button")  →  page.expect().visible("button")
page.text_content("h1")            →  page.expect().text("h1")
page.wait_for_load_state(...)      →  page.expect().to_have_loaded()
page.wait_for_response(...)        →  page.expect().response(...)
page.wait_for_navigation(...)      →  page.expect().url_matching(...)
```

---

## 🏗️ 事件系统变更

### 新增事件类型
```rust
// Page 事件
pub enum PageEvent {
    PageError,           // 新增
    RequestFinished,     // 增强
    RequestFailed,       // 增强
    ConsoleMessage,      // 增强
    Download,            // 增强
    Dialog,              // 增强
    Worker,              // 保持
    Load,                // 保持
    DOMContentLoaded,    // 保持
    Close,               // 保持
}

// BrowserContext 事件
pub enum BrowserContextEvent {
    Page,                // 增强
    Close,               // 保持
    BackgroundPage,      // 新增
    ServiceWorker,       // 新增
    Browser,             // 新增
}
```

### 事件监听方式变更
```rust
// 之前
page.on(Request::Finished, callback);

// 之后 (更类型安全)
page.on_request_finished(callback);
// 或
page.subscribe_event::<RequestEvent>().await?;
```

---

## 📦 类型系统变更

### 新增类型
```rust
// AssertionResult
pub struct AssertionResult<T> {
    pub value: T,
    pub pass: bool,
    pub message: String,
}

// Locator
pub struct Locator {
    // 内部实现
}

// TestInfo
pub struct TestInfo {
    pub title: String,
    pub config: TestConfig,
    // ...
}

// TraceOptions
pub struct TraceOptions {
    pub on: bool,
    pub screenshots: bool,
    pub snapshots: bool,
    pub flags: TraceFlags,
}

// RecordHarOptions
pub struct RecordHarOptions {
    pub path: PathBuf,
    pub omit_content: bool,
    pub content: HarContentOptions,
}

// RecordVideoOptions
pub struct RecordVideoOptions {
    pub dir: PathBuf,
    pub size: Viewport,
}

// HTTPCredentials
pub struct HTTPCredentials {
    pub username: String,
    pub password: String,
}

// Geolocation
pub struct Geolocation {
    pub latitude: f64,
    pub longitude: f64,
    pub accuracy: Option<f64>,
}

// ProxySettings
pub struct ProxySettings {
    pub server: String,
    pub bypass: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
}
```

### 类型增强
```rust
// DeviceDescriptor
pub struct DeviceDescriptor {
    pub name: String,
    pub width: f64,
    pub height: f64,
    pub device_scale_factor: f64,
    pub user_agent: String,
    pub viewport: Viewport,
    pub is_mobile: bool,
    pub has_touch: bool,
    pub default_browser_type: BrowserType,
}

// StorageState
pub struct StorageState {
    pub cookies: Vec<Cookie>,
    pub origins: Vec<OriginStorage>,
}

// Cookie
pub struct Cookie {
    pub name: String,
    pub value: String,
    pub domain: String,
    pub path: String,
    pub expires: f64,
    pub http_only: bool,
    pub secure: bool,
    pub same_site: SameSiteAttribute,
}

// ResourceTiming
pub struct ResourceTiming {
    pub start_time: f64,
    pub domain_lookup_start: f64,
    pub domain_lookup_end: f64,
    pub connect_start: f64,
    pub secure_connection_start: f64,
    pub connect_end: f64,
    pub request_start: f64,
    pub response_start: f64,
    pub response_end: f64,
}
```

---

## 🎯 配置选项变更

### 新增环境变量
```bash
PLAYWRIGHT_BROWSERS_PATH        # 浏览器安装路径
PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD  # 跳过浏览器下载
PLAYWRIGHT_RUNTIME_METRICS      # 启用运行时指标
PLAYWRIGHT_TRACE_VIEWER         # Trace 查看器选项
PLAYWRIGHT_NO_VIEWPORT         # 默认无视口
```

### 新增 CLI 选项
```bash
playwright-rust test --headed                    # 有头模式
playwright-rust test --trace on                  # 启用 trace
playwright-rust test --trace off                 # 禁用 trace
playwright-rust test --trace on-retain-on-failure # 失败时保留 trace
playwright-rust test --video on                  # 启用视频
playwright-rust test --screenshot on             # 启用截图
playwright-rust test --debug                     # 调试模式
playwright-rust install-deps                     # 安装系统依赖
playwright-rust install-deps chromium            # 安装特定浏览器依赖
```

---

## 🔍 选择器变更

### 新增选择器类型
```rust
// 角色选择器
page.get_by_role("button", Some("Submit"));
page.get_by_role("heading", Some("Welcome"));
page.get_by_role("checkbox", None);

// 文本选择器
page.get_by_text("Click here");
page.get_by_text("Welcome", Some());

// 标签选择器
page.get_by_label("Email");
page.get_by_label("Password");

// 占位符选择器
page.get_by_placeholder("Enter your name");

// 测试 ID 选择器
page.get_by_test_id("submit-button");
```

### 选择器增强
```rust
// 过滤选择器
page.locator("li")
    .filter(has_text="Active")
    .filter(has=page.locator("span.icon"))

// 链式选择器
page.get_by_role("button")
    .nth(0)
    .first()
    .last()

// 组合选择器
page.get_by_text("Welcome")
    .and(page.get_by_role("heading"))
```

---

## 📊 性能指标变更

### 新增性能指标
```rust
pub struct PerformanceMetrics {
    pub timestamp: f64,
    pub experience: ExperienceMetrics,
    pub css: CssMetrics,
    pub js: JsMetrics,
    pub network: NetworkMetrics,
}

pub struct ExperienceMetrics {
    pub lcp: f64,  // Largest Contentful Paint
    pub fcp: f64,  // First Contentful Paint
    pub cls: f64,  // Cumulative Layout Shift
    pub tbt: f64,  // Total Blocking Time
    pub speed_index: f64,
}
```

### 性能测试增强
```rust
// 性能断言
page.expect().to_have_performance_metrics(metrics);

// 性能跟踪
page.start_tracing();
page.stop_tracing();

// 网络性能
page.route_from_har("test.har");
```

---

## 🔧 工具函数变更

### 新增工具函数
```rust
// 设备工具
impl Playwright {
    pub fn devices(&self) -> Vec<DeviceDescriptor>
    pub fn firefox_user_prefs(&self) -> HashMap<String, String>
}

// 选择器工具
pub struct Selectors {
    pub get_role(&self) -> RoleSelector
    pub get_by_test_id(&self, test_id: &str) -> String
}

// 浏览器工具
impl Browser {
    pub fn version(&self) -> String
    pub fn user_agent(&self) -> String
    pub fn is_connected(&self) -> bool
    pub fn is_closed(&self) -> bool
}
```

---

## 📝 错误处理变更

### 新增错误类型
```rust
#[derive(Error, Debug)]
pub enum AssertionError {
    #[error("Assertion failed: {message}")]
    Failed { message: String },
    #[error("Timeout: {message}")]
    Timeout { message: String },
}

#[derive(Error, Debug)]
pub enum TraceError {
    #[error("Failed to start trace")]
    StartFailed,
    #[error("Failed to stop trace")]
    StopFailed,
    #[error("Invalid trace file")]
    InvalidFile,
}

#[derive(Error, Debug)]
pub enum HarError {
    #[error("Failed to record HAR")]
    RecordFailed,
    #[error("Failed to load HAR")]
    LoadFailed,
}
```

### 错误消息改进
```rust
// 之前
Error: Timeout

// 之后
AssertionError: Expected element 'button' to be visible, but it was hidden
  Actual: hidden
  Expected: visible
  Timeout: 5000ms
  Location: tests/login.rs:45
```

---

## 📦 依赖变更

### 新增依赖
```toml
[dependencies]
# 新增
regex = "1.0"                # 正则表达式支持
once_cell = "1.0"            # 懒加载
tracing = "0.1"              # 结构化日志
tracing-subscriber = "0.3"   # 日志订阅
toml = "0.8"                 # TOML 配置
walkdir = "2.0"              # 目录遍历

# 升级
tokio = { version = "1.40", features = ["full"] }  # 1.9 → 1.40
serde = { version = "1.0", features = ["derive"] } # 1.0.126 → 1.0+
```

---

## 🔄 向后兼容性

### 兼容策略
- ✅ 所有现有 API 继续可用
- ✅ 标记为 deprecated 而非删除
- ✅ 提供迁移助手
- ✅ 详细的迁移指南

### 废弃警告
```rust
// 编译时警告
warning: `wait_for_selector` is deprecated: Use `expect().visible()` instead
  --> tests/login.rs:23
   |
23 |     page.wait_for_selector("button").await?;
   |   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   = note: `#[warn(deprecated)]` on by default
```

---

## 📈 使用统计 (预期)

### 采用率预测
- 0.1.0 发布后 1个月: 20% 用户迁移到新 API
- 0.1.0 发布后 3个月: 50% 用户迁移
- 0.1.0 发布后 6个月: 80% 用户迁移
- 0.2.0 发布时: 95% 用户迁移

### API 使用预测
- 新断言系统: 90% 采用率
- Test Fixtures: 70% 采用率
- 增强定位器: 85% 采用率
- Trace 支持: 60% 采用率

---

## 📞 支持计划

### 过渡期支持
- **0.1.x**: 维护新旧 API
- **0.2.x**: 继续支持旧 API
- **1.0.0**: 根据社区反馈决定是否移除旧 API

### 文档支持
- [x] API 变更清单 (本文档)
- [ ] 迁移指南
- [ ] API 参考
- [ ] 示例代码
- [ ] 最佳实践

---

*本文档将随开发进展持续更新*
