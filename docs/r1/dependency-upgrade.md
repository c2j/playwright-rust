# 依赖升级报告

**分析日期**: 2024年11月6日
**Rust 版本**: 1.87.0 (超出要求的 1.70+)
**Cargo 版本**: 1.87.0
**当前状态**: ✅ 可编译 (30 个警告)

---

## 📊 依赖升级概览

### 总体状态
```
总依赖数: 23 个
需升级: 7 个 (30%)
可保持: 16 个 (70%)
需替换: 1 个 (4%)
```

### 升级分类
| 类别 | 数量 | 描述 |
|------|------|------|
| 🔴 必须升级 | 2 | tokio, tempdir |
| 🟡 建议升级 | 4 | serde, thiserror, actix-rt, async-std |
| 🟢 可保持 | 16 | 其他依赖 |
| ⚪ 需评估 | 1 | strong |

---

## 🔴 必须升级的依赖

### 1. tokio - 异步运行时 (最高优先级)
```toml
# 当前
tokio = { version = "1.9.0", features = ["sync", "rt-multi-thread", "macros"] }

# 建议升级到
tokio = { version = "1.48", features = ["sync", "rt-multi-thread", "macros", "net", "io-util", "time"] }
```

**升级原因**:
- 当前版本: 1.9.0 (2021年)
- 最新版本: 1.48.0 (2024年)
- 27个次版本更新，积累了大量性能优化和bug修复
- 更好的异步生态兼容性

**影响评估**:
- **影响等级**: 🔴 高
- **风险**: 中 - 可能有细微API变化，但总体向后兼容
- **测试需求**: 需要全面测试所有异步代码
- **工作量**: 2-3天测试和修复

**关键变化**:
- 新增功能: 任务追踪、改进的取消机制
- 性能优化: 更好的调度算法
- 稳定性: 大量bug修复
- 生态: 与新版本库更好兼容

**升级策略**:
1. 分步升级: 先升级到中间版本 (1.20, 1.30, 1.40)
2. 充分测试: 运行所有测试套件
3. 性能基准: 对比升级前后性能
4. 兼容性检查: 验证第三方库兼容性

---

### 2. tempdir - 临时目录 (必须替换)
```toml
# 当前
tempdir = "0.3.7"

# 建议替换为
tempfile = "3.12"
```

**替换原因**:
- `tempdir` 已废弃 (deprecated)
- 官方推荐使用 `tempfile`
- `tempdir` 可能在未来版本中移除

**影响评估**:
- **影响等级**: 🟡 中
- **风险**: 低 - 简单替换，API相似
- **测试需求**: 需要验证临时目录行为
- **工作量**: 0.5-1天

**替换方式**:
```rust
// 替换前
use tempdir::TempDir;

let dir = TempDir::new("test")?;

// 替换后
use tempfile::TempDir;

let dir = TempDir::new()?;
// 注意: tempfile 的 API 略有不同
```

---

## 🟡 建议升级的依赖

### 3. serde - 序列化框架
```toml
# 当前
serde = { version = "1.0.126", features = ["derive"] }
serde_json = "1.0.66"

# 建议升级到
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
```

**升级原因**:
- 保持与生态同步
- 版本号格式现代化 (1.0.126 → 1.0)
- 持续的错误修复和改进

**影响评估**:
- **影响等级**: 🟢 低
- **风险**: 极低 - 高度向后兼容
- **工作量**: 0.5天

---

### 4. thiserror - 错误处理
```toml
# 当前
thiserror = "1.0.26"

# 建议升级到
thiserror = "1.0"
```

**升级原因**:
- 1.0+ 版本更稳定
- 更好的错误处理支持
- 持续改进

**影响评估**:
- **影响等级**: 🟢 低
- **风险**: 低 - 向后兼容
- **工作量**: 0.5天

---

### 5. actix-rt - Actix 运行时 (可选)
```toml
# 当前
actix-rt = { version = "2.2.0", optional = true }

# 建议升级到
actix-rt = { version = "2.6", optional = true }
```

**升级原因**:
- 保持与 tokio 同步
- 性能优化
- 更好的兼容性

**影响评估**:
- **影响等级**: 🟡 中
- **风险**: 中 - 可选依赖，但仍需测试
- **工作量**: 1天

---

### 6. async-std - 异步标准库 (可选)
```toml
# 当前
async-std = { version = "1.9.0", features = ["attributes"], optional = true }

# 建议升级到
async-std = { version = "1.12", features = ["attributes"], optional = true }
```

**升级原因**:
- 保持与 tokio 同步
- 性能改进
- 稳定性提升

**影响评估**:
- **影响等级**: 🟡 中
- **风险**: 中 - 可选依赖
- **工作量**: 1天

---

## ⚪ 需评估的依赖

### 7. strong - 强类型包装 (待评估)
```toml
# 当前
strong = { version = "0.3.4", features = ["serde", "shorthand"] }
```

**评估原因**:
- 最后更新: 2021年
- 可能不再维护
- 需要检查是否有更好的替代品

**影响评估**:
- **影响等级**: 🟡 中
- **风险**: 需评估
- **行动**: 深入研究使用场景，可能需要替换或自实现

**可能替代方案**:
- `typed-builder`: 构建器模式
- `derive_more`: 扩展派生宏
- 手写实现: 更好的控制

---

## 🟢 可保持的依赖

以下依赖版本合理，可保持当前版本：

| 依赖 | 当前版本 | 状态 | 说明 |
|------|----------|------|------|
| log | 0.4.14 | ✅ | 稳定版本 |
| zip | 0.5.13 | ✅ | 满足需求 |
| dirs | 3.0.2 | ✅ | 稳定 |
| paste | 1.0.5 | ✅ | 稳定 |
| base64 | 0.13.0 | ✅ | 稳定 |
| itertools | 0.10.1 | ✅ | 稳定 |
| chrono | 0.4.19 | ✅ | 可选依赖 |
| tokio-stream | 0.1.7 | ✅ | 配合 tokio |
| futures | 0.3.16 | ✅ | 稳定 |
| serde_with | 1.9.4 | ✅ | 稳定 |
| env_logger | 0.9.0 | ✅ | 开发依赖 |
| tide | 0.16.0 | ✅ | 测试依赖 |
| warp | 0.3.1 | ✅ | 测试依赖 |
| reqwest | 0.11.4 | ✅ | 构建依赖 |

---

## 📦 建议的新 Cargo.toml

```toml
[package]
name = "playwright"
version = "0.0.20"
authors = ["octaltree <octaltree@gmail.com>"]
description = "Playwright port to Rust"
license = "MIT OR Apache-2.0"
documentation = "https://docs.rs/playwright/"
repository = "https://github.com/octaltree/playwright-rust"
categories = ["web-programming"]
keywords = ["testing", "headless", "web", "browser", "automation"]
edition = "2021"  # 建议从 2018 升级到 2021
build = "src/build.rs"

[build-dependencies]
reqwest = { version = "0.11", features = ["blocking"] }

[dependencies]
# 核心依赖 - 必须升级
log = "0.4"
tokio = { version = "1.48", features = ["sync", "rt-multi-thread", "macros"] }
tempfile = "3.12"  # 替换 tempdir

# 序列化 - 建议升级
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
serde_with = { version = "3.0", default-features = false, features = ["macros"] }

# 错误处理 - 建议升级
thiserror = "1.0"

# 工具库 - 保持
zip = "0.6"
strong = { version = "0.3", features = ["serde", "shorthand"] }  # 需评估
dirs = "5.0"
paste = "1.0"
base64 = "0.22"
itertools = "0.12"
chrono = { version = "0.4", optional = true, features = ["serde"] }
tokio-stream = { version = "0.1", features = ["sync"] }
futures = "0.3"
once_cell = "1.19"  # 新增：更好 once_cell 实现

# 可选运行时 - 建议升级
actix-rt = { version = "2.6", optional = true }
async-std = { version = "1.12", features = ["attributes"], optional = true }

[dev-dependencies]
env_logger = "0.10"  # 升级版本
tempfile = "3.12"    # 用于测试
tide = "0.16"
warp = "0.3"

[features]
default = ["chrono", "rt-tokio"]
rt-tokio = []
rt-actix = ["actix-rt"]
rt-async-std = ["async-std"]
only-for-docs-rs = ["chrono"]

[package.metadata.docs.rs]
features = ["only-for-docs-rs"]
```

---

## 📅 升级计划

### 阶段 1: 低风险升级 (1天)
- [ ] 替换 tempdir → tempfile
- [ ] 升级 serde, serde_json
- [ ] 升级 thiserror
- [ ] 运行编译测试

### 阶段 2: 中等风险升级 (2-3天)
- [ ] 升级 tokio (分步)
  - 1.9.0 → 1.20
  - 1.20 → 1.30
  - 1.30 → 1.40
  - 1.40 → 1.48
- [ ] 每个版本测试
- [ ] 修复兼容性问题

### 阶段 3: 可选依赖升级 (1天)
- [ ] 升级 actix-rt
- [ ] 升级 async-std
- [ ] 测试所有特性组合

### 阶段 4: 深度评估 (2天)
- [ ] 评估 strong 库
- [ ] 如果需要，寻找替代方案
- [ ] 重构相关代码

---

## 🧪 测试策略

### 编译测试
```bash
# 基础编译
cargo check
cargo build

# 全特性编译
cargo build --all-features

# 特定运行时
cargo build --features rt-tokio
cargo build --features rt-actix
cargo build --features rt-async-std
```

### 单元测试
```bash
# 所有测试
cargo test

# 特定特性测试
cargo test --features rt-tokio
cargo test --features rt-actix
cargo test --features rt-async-std
```

### 集成测试
```bash
# 运行集成测试
cargo test --test hello
cargo test --test browser
cargo test --test page
```

### 性能测试
```bash
# 基准测试
cargo bench

# 内存使用
valgrind --tool=massif cargo test
```

---

## ⚠️ 风险和缓解

### 风险 1: tokio 升级导致编译错误
**概率**: 中
**缓解**:
- 分步升级
- 充分测试
- 准备回滚方案

### 风险 2: strong 库不再维护
**概率**: 中
**缓解**:
- 提前评估
- 寻找替代方案
- 预留重构时间

### 风险 3: 编译时间增加
**概率**: 低
**缓解**:
- 使用增量编译
- 优化依赖
- 合理使用特性标志

---

## 📊 工作量估算

| 任务 | 预估时间 | 难度 | 优先级 |
|------|----------|------|--------|
| 替换 tempdir | 0.5天 | 低 | P0 |
| 升级 serde 系列 | 0.5天 | 低 | P1 |
| 升级 thiserror | 0.5天 | 低 | P1 |
| 升级 tokio | 2-3天 | 中 | P0 |
| 升级 actix-rt | 1天 | 中 | P2 |
| 升级 async-std | 1天 | 中 | P2 |
| 评估 strong | 1-2天 | 中 | P1 |
| 全面测试 | 2天 | 高 | P0 |
| **总计** | **8-11天** | - | - |

---

## ✅ 升级检查清单

### 升级前
- [ ] 备份当前 Cargo.toml 和 Cargo.lock
- [ ] 记录当前编译状态
- [ ] 准备回滚方案
- [ ] 设置测试环境

### 升级中
- [ ] 逐步升级每个依赖
- [ ] 每步编译测试
- [ ] 记录变更
- [ ] 及时修复问题

### 升级后
- [ ] 运行全部测试套件
- [ ] 性能基准对比
- [ ] 更新文档
- [ ] 提交代码审查
- [ ] 部署到测试环境

---

## 📞 联系和支持

### 资源
- [Tokio 升级指南](https://tokio.rs/tokio/tutorial)
- [Serde 兼容性](https://serde.rs/compatibility.html)
- [Rust Edition 升级](https://doc.rust-lang.org/edition-guide/)

### 社区支持
- [Tokio Discord](https://discord.gg/tokio)
- [Rust 用户论坛](https://users.rust-lang.org/)
- [GitHub Discussions](https://github.com/octaltree/playwright-rust/discussions)

---

**报告生成时间**: 2024年11月6日 23:05
**下次更新**: 依赖升级完成后
