# 构建流水线

两条 GitHub Actions，职责分开：**推送只构建，发布靠手动**。

| 文件 | 触发 | 产物 |
|---|---|---|
| `.github/workflows/build.yml` | push 到 `main`（`create_kinetic/**` 或自身改动）、PR、手动 | 工作流 artifact（30 天保留），**不创建 release** |
| `.github/workflows/release.yml` | 仅手动（Actions → release → Run workflow） | GitHub Release + `.hmod` |

## 共同点

两条流程的构建步骤完全一样，都做这三件事：

1. **编译官方工具** `cargo-horizon-mod`
   它不在 crates.io，必须从 `arismoko/horizon` 的 pinned commit 源码编译。
   编译一次后按 `仓库+commit+工具链` 缓存，后续直接命中。

2. **拉取并验证 pinned SDK**
   从 `sdk-<commit>` 这个 signed release 下载 `SHA256SUMS`、`SHA256SUMS.sig`、`sdk.json`、`surface.json`、`api-source.tar.xz`。
   签名用**编译进工具里的 Horizon release keys** 验证，所以：
   - 不需要任何 secret
   - 镜像或篡改过的文件会被拒绝

3. **构建 + 校验 + 单测**
   `cargo horizon-mod build` → 生成带 `uses.json` 的 `.hmod`
   `cargo horizon-mod check` → 官方校验
   `cargo test` → 19 个动力学规则单测

## build.yml

- 没有任何写权限（`permissions: contents: read`），结构上不可能创建 release
- artifact 名字带上 build 短 sha 和包 sha256 前 8 位，便于辨认
- PR 也会跑，所以外部贡献能先看构建是否通过

## release.yml

发布是一个需要人决定的事，所以 `workflow_dispatch` 三个输入：

| 输入 | 必填 | 说明 |
|---|---|---|
| `version` | 是 | 例如 `0.1.0`，**必须与 `create_kinetic/horizon-mod.toml` 一致** |
| `prerelease` | 否 | 勾选则标记为 pre-release |
| `notes` | 否 | 追加到自动生成的 release notes 后面的补充说明 |

发布前有三道校验，任何一道不过就中止：

1. `version` 格式合法（semver-ish）
2. `version` 等于 manifest 里的 `version`
3. tag `<version>` 尚不存在 —— 已存在则拒绝，不覆盖

release notes 会自动写清：安装方法、sha256、pin 的 commit、**这是未沙箱的原生代码**，以及「已验证的是编译，不是游戏内行为」。

## 关键设计决定

### 为什么不用 `--locked`

mod 的 `.hmod` 里不带 `Cargo.lock`（launcher 自己解析，且作者机器的 lock 不是 mod 的身份）。
没有 lock 文件时 `cargo --locked` 会拒绝创建它并报错，所以单测用裸 `cargo test`。

### 为什么 `HORIZON_SDK_BASE` 指向本地目录

工具默认走 GitHub 的 releases API。指向本地文件夹后：
- 只做普通的 asset 下载，不依赖 API（避免 API 限流）
- SDK 目录结构 `$BASE/sdk-<build>/<file>` 与工具期望一致
- 工具仍会对内容做官方签名验证

### 为什么读 zip 用 Python 而不是 `unzip`

`unzip` 不是所有环境都有（本项目的验证容器里就没有）。Python 在所有 GitHub runner 上都有，
且这里同时要做 JSON 解析和条目数断言，用 Python 一步到位。

### pin 必须是有官方 SDK 的 build

`horizon-mod.toml` 的 `[native] horizon` 只能是**发布过 signed SDK release** 的 commit。截至写作时官方有 6 个：

```
db7638b30c531c7f8004fdc5b6946de468db7aac   ← 本项目 pin
4dc6455d4a6773224792eb1f121a9b939dff3170
bade262391477ff2a668e3ae5ea6ee34f3115035
77b62ef6b606e1a1c340ffe387c0cb15923d14a1
42c5f703e3a0414297c1e1f00d62d4d4b4b2e580
0cad862ddcd8c80f184070eaab40c0d64b9a846d
```

`8c40222...`（Starling nightly 用的那个）**没有** 官方 SDK release，CI 无法用它构建。
workflow 里 `env.HORIZON_BUILD` 与 manifest 的 pin 做了交叉校验，改了 pin 忘了改 workflow 会立即失败并指出原因。

## 本地复现 CI 构建

```sh
# 工具（只需一次）
curl -fsSL https://codeload.github.com/arismoko/horizon/tar.gz/db7638b30c531c7f8004fdc5b6946de468db7aac \
  -o /tmp/horizon.tar.gz
tar -xzf /tmp/horizon.tar.gz -C /tmp/horizon-src --strip-components=1
cargo build --release --locked -p cargo-horizon-mod --manifest-path /tmp/horizon-src/Cargo.toml
export PATH="$PWD/target/release:$PATH"     # 或把二进制拷进 PATH

# SDK（工具会自己校验签名）
export HORIZON_SDK_BASE=/tmp/sdk   # 下面这种结构：/tmp/sdk/sdk-<build>/<files>
# ... 用 build.yml 里那 5 个 curl 拉下来

# 构建
cd create_kinetic
cargo horizon-mod build
cargo horizon-mod check target/horizon-mod/create_kinetic.hmod
cargo test
```

## 实际运行记录

两条流水线都在真实 GitHub Actions 上跑通了，不是纸面推演。

### build.yml

| run | 结果 | 说明 |
|---|---|---|
| [47627229782](https://github.com/shmhxh/create-horizon/actions/runs/47627229782) | ✅ success | 首次运行，缓存未命中，从源码编译工具 |
| [47647135018](https://github.com/shmhxh/create-horizon/actions/runs/47647135018) | ✅ success | 缓存命中（`Build cargo-horizon-mod` 被 skip） |

产物：`create_kinetic-db7638b-447481e5.hmod`，21,834 字节（zip 压缩后）。

### release.yml

| run | 结果 | 说明 |
|---|---|---|
| [47628093205](https://github.com/shmhxh/create-horizon/actions/runs/47628093205) | ❌ failure | **顺序 bug**，见下 |
| [47647482233](https://github.com/shmhxh/create-horizon/actions/runs/47647482233) | ✅ success | 修复后完整发布 |

### 修掉的真实 bug：test 在 build 之前

第一次运行失败在 `Run the unit tests`：

```
error: no matching package named `horizon-mod-api` found
location searched: .../create_kinetic/.horizon/sdk/api/crates/horizon-mod-api
```

原因是原写法先 `rm -rf .horizon` 再 `cargo test`。**只有 `cargo horizon-mod build` 会拉取并解包 SDK**；
`cargo test` 只是解析路径依赖，没法自己创建它。

值得记录的是：**这次失败正确地阻止了发布** —— `Check the package`、`Prepare the release asset`、
`Publish the release` 全部 skipped，没有产出半成品 release。闸门按设计工作。

修复：构建在前并接管全新开始（`rm -rf .horizon target`），单测跑在它解包的 SDK 上。

### 已发布的 release

[`0.1.0`](https://github.com/shmhxh/create-horizon/releases/tag/0.1.0)（pre-release，标注为流水线验证）

```
create_kinetic-0.1.0.hmod   26,854 bytes
sha256  447481e5e5809a5aaccdae0bf96ddedc16ebae9810c10f5aa9b3718ed8673999
```

从 release URL 下载后复核过：

- sha256 与 CI 摘要一致
- 官方 `horizon-mod-package` reader → `OK, native = true`
- `uses.json` → schema 1，158 条，`made_for` 是 pin 的 commit
