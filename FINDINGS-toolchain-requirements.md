# 工具链的精确需求（来自 launcher 源码）

从 `arismoko/horizon` @ `8c40222` 的 `launcher/src/rust_toolchain.rs` 读出的确切要求。

## 版本与分发源

```rust
pub const VERSION: &str = include_str!("../../tools/ci/rust-version").trim_ascii();  // → "1.99.1"
const DIST: &str = "https://static.rust-lang.org/dist/2026-10-15";
```

## Windows x64 需要的组件

官方注释：

> It downloads only the official Rust components a build needs (`rustc`, `cargo`, `rust-std`, and
> on Windows `rust-mingw`) from static.rust-lang.org, each pinned by its SHA-256 below, and
> unpacks them into the launcher's data folder. **No rustup or player-installed compiler is used.**
> Windows also gets a pinned C/link toolchain: WinLibs for x64 and LLVM-MinGW for ARM64.

即 Windows x64 上需要 **4 个 Rust 组件 + 1 个 C/link 工具链**：

| 组件 | 大小（声明） | SHA-256（apple-darwin 参考值） |
|---|---|---|
| `rustc` | 85,305,190 B | — |
| `cargo` | 13,082,476 B | — |
| `rust-std` | 48,506,029 B | — |
| `rust-mingw` | — | — |

精确构造的下载 URL（`<component>-1.99.1-x86_64-pc-windows-gnu.tar.gz`）：

```
https://static.rust-lang.org/dist/2026-10-15/rustc-1.99.1-x86_64-pc-windows-gnu.tar.gz
https://static.rust-lang.org/dist/2026-10-15/cargo-1.99.1-x86_64-pc-windows-gnu.tar.gz
https://static.rust-lang.org/dist/2026-10-15/rust-std-1.99.1-x86_64-pc-windows-gnu.tar.gz
https://static.rust-lang.org/dist/2026-10-15/rust-mingw-1.99.1-x86_64-pc-windows-gnu.tar.gz
```

C/link 工具链（WinLibs，x64）：

```
https://github.com/brechtsanders/winlibs_mingw/releases/download/
  16.2.0posix-23.1.3-14.0.0-msvcrt-r3/
  winlibs-x86_64-posix-seh-gcc-16.2.0-mingw-w64msvcrt-14.0.0-r3.zip
sha256: 62af32ea58acdea1318ea5dd8eb7017eaee694dd40b269d52a59c769dcfefb82
```

## 关键结论：玩家自己的 Rust 不会被使用

> No rustup or player-installed compiler is used.

这解释了为什么 junction 伪装系统 Rust 无效 —— launcher 只认自己下载到数据目录的那份。

## 当前阻塞：所有下载源均不可用

| 源 | 结果 |
|---|---|
| `static.rust-lang.org` | 连接超时 |
| `mirror.sjtu.edu.cn`（精确 URL） | 4 个组件均返回 200，但实际读取 **0 字节 / 5 秒**；Range 不支持（三次探测 200 无 `Content-Range`） |
| 中科大 / 清华 / 阿里云 | 超时 / 403 / 404 |
| winget `Rustlang.Rust.GNU` (1.100.1) | 进程挂起，无实际下载 |
| GitHub releases（rust-lang/rust） | 超时 |

## 缺少的只是一个编译器

已确认本机已有：

- ✅ 完整预编译 SDK（`native/prebuilt/…/api/deps/*.rmeta`，428.9 MB）
- ✅ 游戏本体与实例（Minecraft 26.3，已 prepare）
- ✅ horzion-ctl 脚本化验证能力

仅缺：**rustc 1.99.1 本身**（约 85 MB 的 rustc 组件）。

一旦获得，后续步骤是确定性的：`native-build` → 自动生成 `uses.json` → 加载 → `/give` 验证。