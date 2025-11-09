# 环境准备方案

**分析日期**: 2024年11月6日
**目标**: 为 playwright-rust 升级准备完整的开发环境

---

## 📊 当前环境分析

### 现有 CI/CD 配置
```yaml
# 当前 .github/workflows/ci.yml
- 平台: Ubuntu, Windows
- Rust: stable
- 组件: rustfmt, clippy
- 测试: 基础测试
- 覆盖率: 基础 (ubuntu only)
- 触发: master 分支 push/PR
```

### 分支策略
```bash
# 当前分支
* Playwright-1.50+  (当前工作分支)
  master           (主分支)
```

### 不足之处
- ❌ 缺少 macOS 测试
- ❌ 缺少 ARM64 测试
- ❌ 无多版本测试矩阵
- ❌ 缺少安全扫描
- ❌ 缺少性能测试
- ❌ 缺少文档构建检查
- ❌ 分支策略不清晰

---

## 🎯 目标环境

### 技术目标
- ✅ 多平台支持 (Linux, Windows, macOS, ARM64)
- ✅ 多版本 Rust (stable, beta, nightly)
- ✅ 全面测试覆盖
- ✅ 自动化工作流
- ✅ 安全扫描
- ✅ 性能监控

### 质量目标
- 编译成功率: 100%
- 测试通过率: > 95%
- 覆盖率: > 90%
- 构建时间: < 10分钟
- 平均恢复时间 (MTTR): < 1天

---

## 🏗️ 分支策略

### 分支模型
```
main (生产分支)
  ↑
  ← 保护分支
  ← 仅接受 PR
  ← 自动化检查
  ← 发布标签

dev (开发分支)
  ← 集成测试
  ← 每日构建
  ← 发布候选

feature/* (功能分支)
  ← 功能开发
  ← 短期分支
  ← PR 到 dev

hotfix/* (热修复分支)
  ← 紧急修复
  ← 直接 PR 到 main
  ← 快速发布
```

### 详细分支说明

#### main 分支
```bash
# 保护规则
- 要求 PR 审查: 2 人
- 要求状态检查: 全部通过
- 要求分支最新: 是
- 限制推送到此分支: 管理员除外

# 自动检查
✅ 所有 CI 通过
✅ 代码覆盖率 > 90%
✅ 无关键漏洞
✅ 文档已更新
✅ 性能基准通过
```

#### dev 分支
```bash
# 特性
- 每日自动合并
- 自动化集成测试
- 发布候选版本
- 压力测试

# 流程
feature/* → dev (通过 PR)
dev → main (发布时)
```

#### feature 分支
```bash
# 命名规范
feature/assertions-system
feature/fixtures-framework
feature/locator-enhancement
bugfix/crash-on-close
hotfix/security-patch

# 生命周期
- 创建: 从 dev 分支
- 开发: 独立开发
- 测试: 本地 + CI
- 合并: PR 到 dev
- 删除: 合并后删除
```

---

## ⚙️ CI/CD 升级方案

### 新 CI 流水线架构
```
┌─────────────────────────────────────────┐
│         GitHub Trigger                  │
│  (push, pull_request, schedule)         │
└────────────────┬────────────────────────┘
                 ↓
┌─────────────────────────────────────────┐
│       1. Code Quality                    │
│  - 格式检查 (fmt)                        │
│  - 静态分析 (clippy)                     │
│  - 安全扫描 (cargo-audit)                │
│  - 依赖检查 (cargo-outdated)            │
└────────────────┬────────────────────────┘
                 ↓
┌─────────────────────────────────────────┐
│       2. Build Matrix                   │
│  - OS: Ubuntu, Windows, macOS           │
│  - Arch: x64, arm64                     │
│  - Rust: stable, beta, nightly          │
│  - Features: rt-tokio, rt-actix         │
└────────────────┬────────────────────────┘
                 ↓
┌─────────────────────────────────────────┐
│       3. Test Suite                     │
│  - 单元测试                              │
│  - 集成测试                              │
│  - 跨平台测试                            │
│  - 端到端测试                            │
└────────────────┬────────────────────────┘
                 ↓
┌─────────────────────────────────────────┐
│       4. Coverage & Quality             │
│  - 代码覆盖率                            │
│  - 文档构建                              │
│  - 示例测试                              │
└────────────────┬────────────────────────┘
                 ↓
┌─────────────────────────────────────────┐
│       5. Publish                        │
│  - 内部注册表                            │
│  - GitHub Release                       │
│  - Docker 镜像                          │
└─────────────────────────────────────────┘
```

### 新的 CI 配置文件

#### .github/workflows/ci.yml (升级版)
```yaml
name: CI

on:
  push:
    branches: [ main, dev ]
  pull_request:
    branches: [ main, dev ]
  schedule:
    # 每日凌晨 2 点运行
    - cron: '0 2 * * *'
  workflow_dispatch: # 手动触发

env:
  CARGO_TERM_COLOR: always
  RUST_LOG: info
  PLAYWRIGHT_BROWSERS_PATH: 0

jobs:
  # 1. 代码质量检查
  quality:
    name: Code Quality
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Install Rust
        uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
          components: rustfmt, clippy
          override: true

      - name: Cache cargo registry
        uses: actions/cache@v3
        with:
          path: ~/.cargo/registry
          key: ${{ runner.os }}-cargo-registry-${{ hashFiles('**/Cargo.lock') }}

      - name: Cache cargo index
        uses: actions/cache@v3
        with:
          path: ~/.cargo/git
          key: ${{ runner.os }}-cargo-index-${{ hashFiles('**/Cargo.lock') }}

      - name: Check formatting
        run: cargo fmt --all -- --check

      - name: Clippy (all targets)
        run: cargo clippy --all-targets --all-features -- -D warnings

      - name: Audit dependencies
        run: |
          cargo install --no-default-features cargo-audit
          cargo audit

      - name: Check outdated dependencies
        run: |
          cargo install --no-default-features cargo-outdated
          cargo outdated -R
        continue-on-error: true  # 不阻止构建

  # 2. 构建矩阵测试
  build:
    name: Build
    strategy:
      fail-fast: false
      matrix:
        include:
          # Linux x64
          - os: ubuntu-22.04
            arch: x64
            rust: stable
            features: rt-tokio
            target: x86_64-unknown-linux-gnu
          - os: ubuntu-22.04
            arch: x64
            rust: beta
            features: rt-tokio
            target: x86_64-unknown-linux-gnu
          - os: ubuntu-22.04
            arch: arm64
            rust: stable
            features: rt-tokio
            target: aarch64-unknown-linux-gnu

          # macOS
          - os: macos-13
            arch: x64
            rust: stable
            features: rt-tokio
            target: x86_64-apple-darwin
          - os: macos-14
            arch: arm64
            rust: stable
            features: rt-tokio
            target: aarch64-apple-darwin

          # Windows
          - os: windows-2022
            arch: x64
            rust: stable
            features: rt-tokio
            target: x86_64-pc-windows-msvc

          # 特性测试
          - os: ubuntu-22.04
            arch: x64
            rust: stable
            features: rt-actix
            target: x86_64-unknown-linux-gnu

    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v4

      - name: Install Rust
        uses: actions-rs/toolchain@v1
        with:
          toolchain: ${{ matrix.rust }}
          target: ${{ matrix.target }}
          override: true

      - name: Cache cargo registry
        uses: actions/cache@v3
        with:
          path: ~/.cargo/registry
          key: ${{ runner.os }}-cargo-registry-${{ hashFiles('**/Cargo.lock') }}

      - name: Build
        run: cargo build --target ${{ matrix.target }} --features ${{ matrix.features }}

  # 3. 测试套件
  test:
    name: Test
    needs: [quality, build]
    strategy:
      fail-fast: false
      matrix:
        include:
          - os: ubuntu-22.04
            features: rt-tokio
            target: x86_64-unknown-linux-gnu
          - os: macos-14
            features: rt-tokio
            target: aarch64-apple-darwin
          - os: windows-2022
            features: rt-tokio
            target: x86_64-pc-windows-msvc

    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v4

      - name: Install Rust
        uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
          target: ${{ matrix.target }}
          override: true
          components: rustfmt, clippy

      - name: Install playwright browsers
        run: |
          npx playwright install --with-deps
        env:
          PLAYWRIGHT_BROWSERS_PATH: 0

      - name: Prepare driver
        run: |
          cargo test hello --no-run
        env:
          PLAYWRIGHT_BROWSERS_PATH: 0

      - name: Run tests
        run: cargo test --features ${{ matrix.features }} -- --nocapture
        env:
          PLAYWRIGHT_BROWSERS_PATH: 0

      - name: Run integration tests
        run: |
          cargo test --test hello --features ${{ matrix.features }}
        env:
          PLAYWRIGHT_BROWSERS_PATH: 0

  # 4. 代码覆盖率
  coverage:
    name: Coverage
    needs: [quality, build]
    runs-on: ubuntu-22.04
    steps:
      - uses: actions/checkout@v4

      - name: Install Rust
        uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
          override: true
          components: rustfmt, clippy

      - name: Install playwright
        run: |
          npx playwright install --with-deps
        env:
          PLAYWRIGHT_BROWSERS_PATH: 0

      - name: Install tarpaulin
        run: cargo install cargo-tarpaulin

      - name: Generate coverage
        run: |
          cargo tarpaulin \
            --out xml \
            --verbose \
            --all-features \
            --exclude-files "tests/" "scripts/" "src/build.rs" "src/main.rs" "src/generated.rs"
        env:
          PLAYWRIGHT_BROWSERS_PATH: 0

      - name: Upload to codecov
        uses: codecov/codecov-action@v3
        with:
          file: cobertura.xml
          flags: unittests
          name: codecov-umbrella
          fail_ci_if_error: true

  # 5. 文档检查
  docs:
    name: Documentation
    runs-on: ubuntu-22.04
    steps:
      - uses: actions/checkout@v4

      - name: Install Rust
        uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
          override: true
          components: rustdoc

      - name: Build documentation
        run: |
          cargo doc --no-deps --document-private-items
        continue-on-error: true

      - name: Check documentation links
        run: |
          cargo install --no-default-features cargo-docs-rs
          cargo docs-rs --all
        continue-on-error: true

  # 6. 发布 (仅 main 分支)
  release:
    name: Release
    if: github.ref == 'refs/heads/main' && github.event_name == 'push'
    needs: [quality, build, test, coverage, docs]
    runs-on: ubuntu-22.04
    steps:
      - uses: actions/checkout@v4
        with:
          fetch-depth: 0

      - name: Create Release
        uses: actions/create-release@v1
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
        with:
          tag_name: v${{ steps.version.outputs.version }}
          release_name: Release v${{ steps.version.outputs.version }}
          draft: false
          prerelease: false
```

### 安全扫描工作流

#### .github/workflows/security.yml
```yaml
name: Security

on:
  push:
    branches: [ main, dev ]
  pull_request:
    branches: [ main ]
  schedule:
    - cron: '0 0 * * 1' # 每周一

jobs:
  security:
    name: Security Audit
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Install Rust
        uses: actions-rs/toolchain@v1
        with:
          toolchain: stable

      - name: Security audit
        run: |
          cargo install --no-default-features cargo-audit
          cargo audit
          cargo install --no-default-features cargo-deny
          cargo deny check

      - name: License check
        run: |
          cargo install --no-default-features cargo-license
          cargo license --json > licenses.json
```

### 性能测试工作流

#### .github/workflows/performance.yml
```yaml
name: Performance

on:
  push:
    branches: [ main ]
    paths: [ 'src/**', 'Cargo.toml' ]
  schedule:
    - cron: '0 4 * * *' # 每日凌晨

jobs:
  benchmark:
    name: Benchmarks
    runs-on: ubuntu-22.04
    steps:
      - uses: actions/checkout@v4

      - name: Install Rust
        uses: actions-rs/toolchain@v1
        with:
          toolchain: nightly
          override: true
          components: rust-src

      - name: Run benchmarks
        run: |
          cargo install cargo-criterion
          cargo criterion --message-format=json > criterion.json

      - name: Store benchmark result
        uses: benchmark-action/github-action-benchmark@v1
        with:
          tool: 'cargo'
          output-file-path: criterion.json
          github-token: ${{ secrets.GITHUB_TOKEN }}
          auto-push: true
```

---

## 🐙 GitHub 配置

### 分支保护规则

#### main 分支
```bash
# 要求拉取请求审查
- 要求审查人数: 2
- 要求代码所有者审查: 是
- 允许自己审查: 否

# 要求状态检查通过
- 检查: 全部必须通过
- 要求分支为最新: 是
- 限制只有具有推送权限的人员可推送到匹配的分支: 是
```

#### dev 分支
```bash
# 宽松规则
- 要求拉取请求: 否
- 要求状态检查: 基础检查
- 自动合并: 每日凌晨
```

### 标签和徽章

#### 标签
```
# 优先级
P0 - Critical
P1 - High
P2 - Medium
P3 - Low

# 类型
bug - Bug
enhancement - Enhancement
feature - New Feature
documentation - Documentation
question - Question
help-wanted - Help Wanted

# 状态
in-progress - In Progress
ready-for-review - Ready for Review
blocked - Blocked
needs-info - Needs Info
```

#### 徽章
在 README.md 中添加:
```markdown
![CI](https://github.com/octaltree/playwright-rust/actions/workflows/ci.yml/badge.svg)
![Coverage](https://codecov.io/gh/octaltree/playwright-rust/branch/master/graph/badge.svg)
![License](https://img.shields.io/crates/l/playwright)
![Version](https://img.shields.io/crates/v/playwright)
```

---

## 🔧 本地开发环境

### 开发工具安装

#### 1. Rust 工具链
```bash
# 安装 Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env

# 安装组件
rustup component add rustfmt clippy

# 安装额外工具
cargo install cargo-watch    # 文件监控自动重编译
cargo install cargo-audit    # 安全审计
cargo install cargo-outdated # 检查过期依赖
cargo install cargo-tarpaulin # 覆盖率测试
```

#### 2. 代码格式化
```bash
# 格式化所有代码
cargo fmt

# 格式化并检查
cargo fmt --all -- --check
```

#### 3. 静态分析
```bash
# 运行 clippy
cargo clippy --all-targets --all-features

# 修复可自动修复的问题
cargo clippy --fix
```

#### 4. 测试
```bash
# 快速测试
cargo test

# 所有目标测试
cargo test --all-targets

# 覆盖率测试
cargo tarpaulin --out html

# 特定特性测试
cargo test --features rt-tokio
cargo test --features rt-actix
cargo test --features rt-async-std
```

### 开发工作流

#### 1. 创建功能分支
```bash
# 从 dev 分支创建
git checkout dev
git pull origin dev
git checkout -b feature/assertions-system

# 开发...
git add .
git commit -m "feat: implement assertions system"

# 推送到远程
git push origin feature/assertions-system
```

#### 2. 提交规范
```
<type>(<scope>): <subject>

[optional body]

[optional footer]
```

**类型**:
- `feat`: 新功能
- `fix`: 错误修复
- `docs`: 文档
- `style`: 格式
- `refactor`: 重构
- `test`: 测试
- `chore`: 构建

**示例**:
```
feat(assertions): add expect_visible method
fix(page): resolve timeout issue
docs(readme): update installation guide
```

---

## 🚨 回滚机制

### 回滚策略

#### 1. 代码回滚
```bash
# 查看回滚点
git log --oneline -20

# 简单回滚
git revert <commit-hash>

# 交互式回滚
git reset --hard <commit-hash>  # 谨慎使用

# 创建回滚分支
git checkout <commit-hash>
git checkout -b hotfix/rollback-to-v0.0.20
```

#### 2. 发布回滚
```bash
# 标记当前版本
git tag -a v0.1.0-rollback -m "Rollback from v0.1.0"

# 回滚到前一个版本
git checkout v0.0.20
git checkout -b hotfix/rollback
```

#### 3. 依赖回滚
```toml
# Cargo.toml.rollback
[dependencies]
# 记录好回滚版本
tokio = "1.9.0"      # 从 1.48 回滚
serde = "1.0.126"    # 保持
```

### 监控和告警

#### CI 状态检查
- [ ] 所有检查通过
- [ ] 关键测试通过
- [ ] 性能无回退
- [ ] 安全扫描通过

#### 部署后监控
- [ ] 编译成功率
- [ ] 测试通过率
- [ ] 用户反馈
- [ ] 性能指标

---

## 📊 成功指标

### CI/CD 指标
- [ ] 构建成功率 > 95%
- [ ] 平均构建时间 < 10分钟
- [ ] 测试覆盖率 > 90%
- [ ] 零关键安全漏洞

### 开发效率指标
- [ ] PR 审查时间 < 24小时
- [ ] 功能分支生命周期 < 1周
- [ ] 回滚频率 < 5%
- [ ] 自动化覆盖率 > 80%

---

## 📅 实施计划

### 阶段 1: 基础设置 (1天)
- [ ] 更新 CI 配置文件
- [ ] 设置分支保护
- [ ] 创建开发指南
- [ ] 配置标签和徽章

### 阶段 2: 工具集成 (1天)
- [ ] 安装本地开发工具
- [ ] 配置格式化规则
- [ ] 设置钩子
- [ ] 测试 CI 流水线

### 阶段 3: 文档和培训 (1天)
- [ ] 编写贡献指南
- [ ] 创建示例 PR
- [ ] 记录常见问题
- [ ] 培训团队

### 阶段 4: 试运行 (2-3天)
- [ ] 使用新环境开发
- [ ] 收集反馈
- [ ] 修复问题
- [ ] 优化流程

**总计**: 5-6天

---

## 📞 联系和支持

### 资源
- [GitHub Actions 文档](https://docs.github.com/en/actions)
- [Rust CI 最佳实践](https://github.com/rust-lang/crater)
- [GitHub 分支保护](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/defining-the-mergeability-of-pull-requests/about-protected-branches)

### 支持渠道
- GitHub Issues
- GitHub Discussions
- 内部 Slack (如果有)

---

**文档版本**: 1.0
**最后更新**: 2024年11月6日
**负责人**: DevOps 团队
