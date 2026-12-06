# 官方文档：native mod 的构建与跨构建规则

来源：`arismoko/horizon` @ `8c402229c92778294e2a729623355f8427372a3c`

- `docs/modding/src/how-to/native-mods.md`
- `docs/modding/src/how-to/native-mods/04-what-the-launcher-does.md`
- `docs/modding/src/how-to/native-mods/05-build-log.md`

## 核心规则：mod 只能在其 pin 的 build 上工作，除非满足三个条件

官方原文：

> A native mod is made for one game build (its `[native] horizon` pin). On another build the
> launcher compiles it when it fits: the mod uses only the mod API (no `[native.*]` table, no
> internals), its package lists what it uses (`uses.json`, written by `cargo horizon-mod build`),
> and every item on that list is unchanged in the build's `surface.json`.
>
> A mod with a `[native.*]` table or internals, or a package without the list, works on the build
> it was made for only.

因此跨 build 编译需**同时**满足：

1. 只用 mod API（无 `[native.*]` 表、无 internals）
2. 包内含 `uses.json`（由 `cargo horizon-mod build` 写入）
3. `uses.json` 中每一项在该 build 的 `surface.json` 里都未改变

`create_kinetic` 满足 1，但缺 2 —— 因此落入「只能在 pin 的 build 上工作」。

**这从官方层面确认了 `uses.json` 缺失是跨版本加载失败的直接原因。**

## 构建的 7 个步骤

1. 把 mod 工程复制到不可变的 incoming 目录，校验 pin 与依赖
2. 读游戏 build 的 `sdk.json`，再读 SDK 的 `sdk-<build id>/sdk.json`，对着签名的 `SHA256SUMS` 校验
3. 检查「为另一个 build 做的 mod」是否适配；**不适配的会被排除出本次构建并点名，但不会被删除**
4. 只下载 mod 需要的 SDK 切片：仅用 mod API 时下 `runtime` + `api`；有 `[native.*]`/internals/registry 依赖时还要 `engine`
5. 对着 SDK 的游戏库编译 mod
6. 处理 `[[native.mixin]]` 行（`create_kinetic` 无）
7. 安装 SDK 原版可执行文件 + mod 动态库为 `native-<commit>-<key>`，写 `native-mods.json`，切换实例到该构建

失败时**不会**回退去编译游戏本身。

## 构建拒绝码

| 错误 | 含义 | 处理 |
|---|---|---|
| `E_NATIVE_BUILD_SCRIPT` | mod 含 build script | 删除，改为直接提供生成的 Rust 源；`build = false` 可关闭顺带的 `build.rs` |
| `E_NATIVE_FEATURES` | 声明了自定义 feature | 使用固定 SDK 的 feature 集 |
| `E_NATIVE_HOST` | host 不被 prebuilt SDK 支持 | 在受支持的 host 上构建 |
| `E_MIXIN_STATE_LAYOUT` | 使用 `[[native.state]]` | 改用 attachments 存每对象数据 |

`create_kinetic` 经检查：无 `build.rs`、无 `[features]`、无 `[native.state]` —— 这四个拒绝码均不应触发。

## 构建日志位置

完整日志为 `native/build.log`（launcher 数据目录下，与构建文件夹并列）。每次尝试替换该文件。
命令行 `native-build` 把进度写到 stderr；stderr 被重定向时只报首个与完成时的更新。

注意：Starling（Android）走 GitHub 构建服务，本地可能没有该日志。

## HORIZON_SDK_BASE 环境变量

> `HORIZON_SDK_BASE` replaces that base with a mirror URL or a folder holding `sdk-<build id>/`
> folders ... for example a copy for building offline.

可用于离线构建：把 SDK 文件放到本地目录并指向它。**但这只解决 SDK 下载问题，不解决 Rust 工具链安装问题**（后者由 launcher 内置管理）。

## 发布渠道

官方注册表在 [playhorizon.dev/mods](https://playhorizon.dev/mods)。发布流程：
1. `cargo horizon-mod check target/horizon-mod/<id>.hmod`
2. 把文件附到该仓库的 GitHub release，向 `horizon-rust/horizon-mods` 提 PR
3. 每个新版本用新的 `[[versions]]` 记录发布，已发布版本永不替换

签名使用 Ed25519（minisign 格式，文件旁的 `.minisig`）。

## 本仓库 mod 的处置建议

因缺失 `uses.json` 且无法在无 rustc 1.99.1 的环境生成，当前 `.hmod` 只能在 pin 的 build（8c40222）上使用。
若需跨版本通用，必须在具备匹配工具链的环境中重新执行 `cargo horizon-mod build` / `native-build`。