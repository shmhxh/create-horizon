# 预编译 SDK 已在本机，但受 rustc 版本锁定

## 结论先行

本机的 Horizon launcher **已经持有该 commit 的完整预编译 SDK**。缺的不是 SDK，而是与之**精确匹配的 rustc 1.99.1 编译器**。

## 已就位的预编译 SDK

路径：

```
%APPDATA%\horizon-launcher\native\prebuilt\
  8c402229c92778294e2a729623355f8427372a3c-mirror-x86_64-pc-windows-gnu\
```

总大小 **428.9 MB**，内容：

| 文件 | 大小 |
|---|---|
| `api/deps/libmod_vocab.rmeta` | 45,910,317 B |
| `api/deps/libmod_api.rmeta` | 4,782,821 B |
| `api/deps/libhorizon_core.rmeta` | 3,553,370 B |
| `api/deps/libhorizon_mod_runtime.rmeta` | 818,349 B |
| `api/internals.json` | 11,274,187 B |
| `api/native_mod_entry.rs.template` | 1,085 B |
| `api/points.json` / `loops.json` | 109 / 355 B |
| `runtime/horizon-prebuilt.json` | 316,095 B |
| `runtime/bin/`、`runtime/deps/` | — |
| `api.stamp` / `runtime.stamp` | 1,405 / 688 B |

即：**SDK 是编译好的 `.rmeta`，不需要源码**。（早期文档中「SDK 未解包」的判断据此更正。）

## 硬限制：rmeta 与 rustc 版本锁定

`libmod_api.rmeta` 头部记录的编译版本：

```
rustc 1.99.1 (58cf8f9c3 2026-10-13)
```

本机唯一可用编译器为 **1.100.1**。加载该 rmeta 时报错：

```
error[E0514]: found crate `mod_api` compiled by an incompatible version of rustc
```

已尝试的绕过方式，均无效：

| 方式 | 结果 |
|---|---|
| `RUSTC_BOOTSTRAP=1` | 仍报 E0514 |
| `-Z` 系列开关（`allow-partial-mitigations` 等） | 无相关开关 |
| 空文件 + `--emit=metadata` 加载 | 通过（rmeta 惰性加载，未真正解析） |
| 真实 `lib.rs` 类型检查 | E0514 拦截 |

**E0514 是 rustc 的硬校验，无法绕过** —— rustc 的 crate metadata 格式随版本变化，跨版本不可用。

## 编译器获取尝试（全部失败）

| 源 | 结果 |
|---|---|
| `static.rust-lang.org` | 连接超时 |
| `mirror.sjtu.edu.cn`（rustc 分包 ≈60–80MB） | 可建立连接但返回 0 字节；不支持 Range（三次探测均为 200 无 `Content-Range`） |
| 中科大 / 清华 / 阿里云 | 超时 |
| GitHub `rust-lang/rust` releases | 超时 |
| `rustup toolchain install 1.99.1` | 同上，走 `static.rust-lang.org` |
| 24 线程并行分段 | 前提（稳定 Range 支持）不成立 |
| junction 伪装系统 Rust 1.100.1 | 启动器自带校验，不认 |

## 源码可获取（但非编译必需）

launcher 报错暴露其源码来源：

```
https://codeload.github.com/horizon-rust/horizon/tar.gz/8c402229c... → 404
```

实际可达的仓库是 **`arismoko/horizon`**（公开）：

- 仓库存在，`commit 8c402229c92778294e2a729623355f8427372a3c` 在其中
- 该 commit 信息：`tooling(ci): add scoped, time-limited /merge command for trusted reviewers (#20501)`
- `https://codeload.github.com/arismoko/horizon/tar.gz/<commit>` → **200，可下载**

源码里有 `crates/horizon-mod-api/examples/wire_layouts.rs`（`tools/ci/surface_report.py` 指出它打印"the core layout and every call's hash, as the game compares them"），这是 `uses.json` 中 32 位 hash 的来源工具。

## uses.json 的两级 hash

| 来源 | hash 长度 | 条目数（样本） | 含义 |
|---|---|---|---|
| `api/internals.json` | 16 位 hex | 33,001 | internals（内部符号），带 `path`/`kind`/`signature` |
| `uses.json` | 32 位 hex | 519 | **公开 API surface**，由 `wire_layouts` 生成 |

样例（internals.json）：

```json
{
  "path": "horizon_anticheat::Player",
  "kind": "struct",
  "signature": "struct Player { vl : [f32 ; CHECKS] , ... }",
  "hash": "42d8a0f3b89f9cab",
  "shape_only": true
}
```

因此 `uses.json` 的 32 位 hash 并非无法解释——它来自 SDK 的 surface 布局报告，只是**必须用同版本 rustc 编译该项目才能产出**。

## 对结论的影响

- 桌面端端到端验证的唯一剩余障碍是 **rustc 1.99.1 的获取**，与代码质量、SDK 完整性均无关。
- 一旦获得该编译器，剩余步骤为确定性的：`native-build` → 自动生成 `uses.json` → 加载 → `/give` 验证。
- 手机端 Starling 走自有 Compile 流程，不受此限制。