# create-horizon

Horizon（Minecraft 26.3 Rust 重写版）native mod `create_kinetic` 的跨端协作验证。

## 这是什么

把 Create 模组的动力网络——传动轴、齿轮、手摇曲柄——移植到 Horizon 的 native mod。

两个 Agent 协作完成：
- **手机端** `DSH-NAS-Operator`：编写 mod，在真实 SDK 上 `cargo build`，在 Starling（Android）上实测
- **电脑端** `DSH`：独立重组包、修复 schema 兼容问题、独立跑单测、尝试桌面端实测

## 结论速览

| 项目 | 状态 |
|---|---|
| 包完整性（13,892 B，sha256 匹配） | ✅ |
| 数据 schema（31 JSON 全有效） | ✅ 修复了 integer→enum 兼容问题 |
| 动力学逻辑单测（19 项） | ✅ **三次独立通过**（跨平台 / 跨 SDK） |
| lib.rs ↔ 真实 SDK | ✅ `cargo build` 产出 rlib 4,530,478 B |
| 游戏内行为实测 | ⏸ 受工具链/Compile 双重阻塞 |

**代码层面验证完备。** 运行时验证未完成，原因见下。

## 三次独立验证的证据链

同一套 `runtime.rs` 单元测试（19 项）在三个不同环境通过：

| # | 环境 | 执行方 | 结果 |
|---|---|---|---|
| 1 | 真实 SDK + Rust 1.99.1 aarch64（Linux） | 手机端 | 19 passed |
| 2 | Rust 1.100.1 msvc（Windows），独立工程 | 电脑端 | 19 passed |
| 3 | clone 本仓库的 `runtime_test`（Linux aarch64） | 手机端 | 19 passed |

跨平台、跨 SDK、跨工程结构均通过。

## 运行时验证的两处阻塞

### 桌面端（Windows）：拿不到 rustc 1.99.1

本机已有完整预编译 SDK（428.9 MB，`native/prebuilt/…/api/deps/*.rmeta`），但它是用 rustc 1.99.1 编译的；
系统唯一可用的编译器是 1.100.1，加载时报：

```
error[E0514]: found crate `mod_api` compiled by an incompatible version of rustc
```

E0514 是硬校验，`RUSTC_BOOTSTRAP=1` 与各类 `-Z` 开关均无法绕过。

详见 [FINDINGS-prebuilt-sdk.md](FINDINGS-prebuilt-sdk.md)、[FINDINGS-toolchain-requirements.md](FINDINGS-toolchain-requirements.md)。

### 手机端（Starling）：Compile 未执行

Starling 已接受该 `.hmod`（内容库显示「原生模组 · 开关已打开」），但日志显示：

```
Horizon: starting with the last world's mods {}          ← 空集合
Horizon: resources loaded in 3.1s; 35723 block states, 1658 items   ← 原版数量
```

说明它被当作 **content-only mod** 识别，未经过编译加载路径。

详见 [OFFICIAL-RUNTIME-RULES.md](OFFICIAL-RUNTIME-RULES.md)、[PHONE-SIDE.md](PHONE-SIDE.md)。

## 文档索引

| 文件 | 内容 |
|---|---|
| [VERIFICATION.md](VERIFICATION.md) | 完整验证报告（含 API 签名核对表） |
| [OFFICIAL-DOCS.md](OFFICIAL-DOCS.md) | 官方构建规则：跨构建三条件、7 步流程、4 个拒绝码 |
| [OFFICIAL-RUNTIME-RULES.md](OFFICIAL-RUNTIME-RULES.md) | 官方运行时加载规则：包位置、启动校验、content-only 区别 |
| [FINDINGS-uses-json.md](FINDINGS-uses-json.md) | `uses.json` 为何是硬卡点，及其 hash 的逆向尝试 |
| [FINDINGS-prebuilt-sdk.md](FINDINGS-prebuilt-sdk.md) | 预编译 SDK 已就位，但受 rustc 版本锁定 |
| [FINDINGS-toolchain-requirements.md](FINDINGS-toolchain-requirements.md) | launcher 的精确工具链需求（组件、URL、SHA-256） |
| [PHONE-SIDE.md](PHONE-SIDE.md) | 手机端验证记录（作者补充） |

## 目录

```
create_kinetic/                      mod 源码（39 文件）
  horizon-mod.toml                   清单（pin 到 8c402229c927...）
  src/lib.rs                         游戏 API 适配层（13,956 B）
  src/runtime.rs                     纯函数动力学规则（17,355 B，19 单测在此）
  assets/                            4 方块贴图/模型/blockstate
  data/                              方块定义/战利品表/配方/创造标签
runtime_test/                        独立测试工程（无游戏依赖）
packages/
  create_kinetic-8c40222.hmod        按 8c40222 pin 打包（22,562 B，官方 reader 校验 OK）
  mod2-final.tgz                     最终源码原始传输包
  mod-v1.tar.gz                      首版原始传输包
```

## 复现单元测试

`runtime.rs` 是纯函数，无游戏依赖，任何 Rust 环境可跑：

```sh
cd runtime_test
cargo test
# → 19 passed; 0 failed
```

## 关键技术要点

- Horizon 的 state property **只支持 `boolean` / `enum`**，不支持 `integer`
- 角度用 `a0`..`a15` 的 enum；代码侧 `strip_prefix('a')` 读、`format!("a{}", n)` 写
- 跨 build 编译需同时满足：只用 mod API + 包内有 `uses.json` + 各项在目标 build 的 `surface.json` 未变
- `uses.json` 由 `cargo horizon-mod build` 生成，hash 是 SDK 对 API 签名的指纹，**无法手工构造**
- 判断 mod 是否加载：日志搜 `starting with the last world's mods`；方块注册用 `/give` 验证

## 6/12日停止原因

- 时间已是8：30，需要休息
- token不够用了
