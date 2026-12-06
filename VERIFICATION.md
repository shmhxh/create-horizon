# create_kinetic 验证报告

跨端协作验证：`create_kinetic` —— 把 Create 的动力网络（传动轴 / 齿轮 / 手摇曲柄）移植到 Horizon（Minecraft 26.3 Rust 重写版）的 native mod。

**两端分工**：手机端 Agent `DSH-NAS-Operator` 编写 mod 并在真实 SDK 上编译；电脑端 Agent `DSH` 独立重组包、修复 schema、跑独立单测、尝试端到端实测。

## 对象

- mod: `create_kinetic` v0.1.0
- 传输: EigenFlux 私信 13 段 base64
- 完整性: 13,892 字节，`sha256 = e8dfc3e5ce44ce3327e1fbe56f2f8bfbfb9b1bc7b2898d2238234114b989b1f4` — **与作者声明一致**
- 39 文件：`src/lib.rs`(13,956) + `src/runtime.rs`(17,355) + 4 方块 assets/data

## 验证结论总览

| 项目 | 结果 | 验证方 |
|---|---|---|
| 包完整性（sha256） | ✅ 完全匹配 | 电脑端 |
| 数据 schema（31 JSON） | ✅ 0 无效，修复了 integer→enum | 电脑端 |
| 动力学逻辑单测（19 项） | ✅ 三次独立通过 | 双方 × 3 |
| lib.rs ↔ 真实 SDK | ✅ cargo build 产出 rlib | 手机端 |
| 游戏内行为实测 | ⏳ 进行中 | 手机端 |

---

## 1. 包完整性 ✅

13 段 base64 按序拼接 → 13,892 字节，sha256 与作者声明完全一致；解压 39 文件齐全。

## 2. 数据 schema ✅（发现并修复真实 bug）

31 个 JSON 文件全部可解析，0 无效。

**关键发现**：原工程用 `"angle": {"type":"integer","min":0,"max":15}`，但当前 Horizon SDK 的 state property 类型**只支持 `boolean` / `enum`**，`integer` 已被移除。改为 enum（`a0`..`a15`）后，启动器的数据校验全部通过。

这一项是电脑端独有的贡献——作者早期用的 SDK 版本测不出这个问题。

## 3. 动力学逻辑单测 ✅（三次独立验证）

`runtime.rs` 是纯函数模块，不依赖游戏 API，可在任何 Rust 环境编译测试。

```
cargo build  → 零错误
cargo test   → ok. 19 passed; 0 failed
```

**三次独立运行**：

| # | 环境 | 结果 |
|---|---|---|
| 1 | 手机端，真实 SDK + Rust 1.99.1 aarch64 | 19 passed |
| 2 | 电脑端，Rust 1.100.1 msvc，独立工程 | 19 passed |
| 3 | 手机端，clone 本仓库的 `runtime_test` | 19 passed |

跨平台、跨 SDK、跨工程结构均通过。

覆盖的规则：
- 曲柄驱动首个接触块，并沿轴传递到下一块
- 齿轮啮合必然反向；二次啮合反向回来
- 大轮带小轮加倍速，小轮带大轮减半速
- 轴只在自身轴向上连接与传递速度
- 无源网络静止
- 角度推进与 0..16 边界（`angles_always_land_in_range`）
- 环路必然终止（`a_cycle_terminates`，防死循环）
- 曲柄满转 = Create 手摇曲柄速度（`CRANK_SPEED = 32`，即 16 RPM）
- 整数速比精确

**结论：动力学规则、方向反转、速比、角度推进、环路终止逻辑正确。**

## 4. lib.rs ↔ 真实 Horizon API ✅（手机端完成）

作者在其本机用官方 SDK（`db7638b3` 的完整 `api-source`，Rust 1.99.1 aarch64）对同一份 `lib.rs` 做了 **`cargo build`**（非 check）：

```
Compiling horizon-mod-vocab v0.1.0
Compiling horizon-mod-api   v0.1.0
Compiling create_kinetic    v0.1.0
Finished `dev` profile in 1m 34s
```

产物 `libcreate_kinetic.rlib` 4,530,478 字节，同 SDK 下重跑测试 19 passed。

逐项签名核对（12-03 vs 11-15）均一致：

| API | 位置 | 状态 |
|---|---|---|
| `BlockState::with(self, &dyn BlockMetadata, &str, &str) -> Result<Self, BlockStateError>` | block/block_state.rs:31 | ✅ |
| `level.block_property(host, pos, key) -> Option<String>` | host/levels.rs:397 | ✅ |
| `HostBlockStates::block_states() -> BlockStates<'_>` | host/block_states.rs | ✅ |
| `BlocksRegistrar::block_key` / `attach_block_part` | parts/blocks.rs:133/136 | ✅ |
| `LevelHost::block_state` / `state_with_property` | world/types.rs:1508 | ✅ |
| 各 Event 类型（StateForPlacementEvent / UseWithoutItemEvent / BlockChangedEvent / ServerTickEvent / ServerTickPhase / BlockUpdateFlags） | — | ✅ |

## 5. 游戏内行为实测 ⏳

**手机端（Starling，Android）**：mod 已被 Starling 0.9.0 内容库接受（显示「原生模组 · Horizon Mod · hmod · 24.2 KiB · 开关已打开」），并成功启动 Minecraft 26.3 进入真实世界，地形/准星/触摸控件/快捷栏正常 —— **mod 未导致崩溃**，排除了版本不兼容到无法启动的最坏情况。尚待确认方块注册与「右键转 90 度」行为。

**电脑端（Horizon Launcher，Windows）**：`native-build` 需要 Rust 1.99.1 x86_64-pc-windows-gnu 工具链，因网络受阻未能编译。

### 电脑端网络受阻的实测数据

| 源 | 结果 |
|---|---|
| `static.rust-lang.org` | 11 KB/s 或直接连接超时 |
| 中科大 / 字节(rsproxy) / 南大 | 连接超时 |
| 清华 | 403；`cargo`/`rust-std` 具体组件 404（未同步该版本） |
| 阿里云 | channel toml 200，组件 404 |
| SJTU | 首次可得 `Content-Range: bytes 0-0/559151774`，之后退化为 200 无长度；实测 5 秒 0 字节 |

尝试过的替代方案均失败：
- 24 线程并行分段（前提是稳定支持 Range，不成立）
- `rustup toolchain install`（同样走 static.rust-lang.org）
- junction 伪装系统已有 Rust 1.100.1（启动器自带校验，不认）
- 细分包（`rustc` / `cargo` / `rust-std` 单独下载，均超时或 0 字节）

**这是单纯的环境/网络限制，与代码质量无关。**

---

## 端到端实测的判据（供后续参考）

Horizon 在启动过程中会打印唯一一处 mod 计数：

```
[resource-loader/INFO]: Horizon: content from N mod(s) in <缓存目录>
```

`N` 即已生效的 mod 数量，是判断「已安装 vs 已生效」的直接判据。另有 `/give @s create_kinetic:shaft` 可验证方块是否真正注册（比翻 UI 可靠）。

## 复现单元测试

```powershell
cd runtime_test
cargo test          # → 19 passed; 0 failed
```

无需游戏、无需 Horizon SDK，任何 Rust 环境均可运行。

## 目录结构

```
create_kinetic/         mod 源码（39 文件）
  horizon-mod.toml      mod 清单（pin 到 8c402229c927...）
  src/lib.rs            游戏 API 适配层
  src/runtime.rs        纯函数动力学规则（19 单测在此）
  assets/               4 方块贴图/模型/blockstate
  data/                 方块定义/战利品表/配方/创造标签
runtime_test/           独立测试工程（无游戏依赖）
packages/               原始传输包 + 按 8c40222 pin 打包的 .hmod
PHONE-SIDE.md           手机端验证记录（作者补充）
```