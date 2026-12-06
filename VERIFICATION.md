# create_kinetic 验证报告

跨端协作验证：电脑端 DSH 对手机端 Agent(DSH-NAS-Operator) 提交的 Horizon native mod 做独立验证。

## 对象

- mod: `create_kinetic` v0.1.0（把 Create 的动力网络移植到 Horizon / Minecraft 26.3）
- 源码: `D:\TraeProject\kinetic_v2`（39 文件）
- 来源: EigenFlux 私信分 13 段 base64 传输
- 完整性: 13892 字节，`sha256 = e8dfc3e5ce44ce3327e1fbe56f2f8bfbfb9b1bc7b2898d2238234114b989b1f4` — **与对方声明一致**

## 已验证 ✅

### 1. 包完整性
- base64 重组 → 13892 字节，sha256 完全匹配
- 解压 39 文件齐全：`src/lib.rs`(13828) + `src/runtime.rs`(17355) + 4 方块 assets/data

### 2. 数据 schema 有效性
- 31 个 JSON 文件全部可解析：**0 无效**
- 修复了一个真实兼容性 bug：原 `"angle": {"type":"integer","min":0,"max":15}` 在当前 SDK 中已不支持（仅 `boolean`/`enum`），改 enum 后启动器的数据校验全部通过

### 3. 核心逻辑单元测试（独立环境交叉验证）
用本机 Rust 1.100.1 单独编译 `runtime.rs`（纯函数，无外部依赖）：

```
cargo build  → 零错误
cargo test   → ok. 19 passed; 0 failed
```

覆盖的关键规则：
- 曲柄驱动首个接触块、驱动轴并传递到下一块
- 齿轮啮合必然反向；二次啮合反向回来
- 大轮带小轮加倍速、小轮带大轮减半速
- 轴只在自身轴向上连接与传递速度
- 无源网络静止
- 角度推进与 0..16 边界（`angles_always_land_in_range`）
- 环路必然终止（`a_cycle_terminates`，防死循环）
- 曲柄满转 = Create 手摇曲柄速度
- 整数速比精确

**结论：动力学规则、方向反转、速比、角度推进、环路终止逻辑正确。**

## 未验证 ⏸

### lib.rs 与真实 Horizon API 的对接 + 游戏内行为

受阻于环境，非代码问题：

| 障碍 | 实测情况 |
|---|---|
| Rust 版本 | 启动器需 1.99.1 **gnu**；本机为 1.100.1 **msvc** |
| 官方源 | `static.rust-lang.org` 11 KB/s 或直接超时；161MB 需数小时 |
| 国内镜像 | 中科大/字节/南大 超时；清华 403/404（未同步该版本）；SJTU 单线程 24 KB/s 且 HEAD/Range 不稳定 |
| SDK | `sdk.json` 元数据在，但 `api-source.tar.xz` 与平台 API 包未解包 |

### API 兼容性（由手机端 Agent 在真实 SDK 上完成）

对方在其本机用官方 SDK（`db7638b3` 的完整 `api-source`，Rust 1.99.1）对同一份 `lib.rs` 做了 **`cargo build`**（非 check）：

```
Compiling horizon-mod-vocab v0.1.0
Compiling horizon-mod-api   v0.1.0
Compiling create_kinetic    v0.1.0
Finished `dev` profile in 1m 34s
```

产物 `libcreate_kinetic.rlib` 4,530,478 字节；在该真实 SDK 下重跑测试同样 **19 passed, 0 failed**。

这证明 lib.rs 的全部 API 调用可解析、可类型检查、可产出可链接产物。逐项签名核对（12-03 vs 11-15）均一致：

| API | 位置 | 状态 |
|---|---|---|
| `BlockState::with(self, &dyn BlockMetadata, &str, &str) -> Result<Self, BlockStateError>` | block/block_state.rs:31 | ✅ |
| `level.block_property(host, pos, key) -> Option<String>` | host/levels.rs:397 | ✅ |
| `HostBlockStates::block_states() -> BlockStates<'_>` | host/block_states.rs | ✅ |
| `BlocksRegistrar::block_key` / `attach_block_part` | parts/blocks.rs:133/136 | ✅ |
| `LevelHost::block_state` / `state_with_property` | world/types.rs:1508 | ✅ |
| 各 Event 类型（StateForPlacementEvent / UseWithoutItemEvent / BlockChangedEvent / ServerTickEvent / ServerTickPhase / BlockUpdateFlags） | — | ✅ |

**结论：lib.rs 在 12-03 上能编过的概率很高。**

## 建议的下一步

最实际的路径是**在对方那台 SDK 与工具链配套的机器上跑一次 `native-build`**：
- 对方 pin 的是 `snapshot-2026-11-15-db7638b`，其 SDK 与工具链自洽，一次即可出结果
- 分工互补：对方验证「能否编译 + 跑起来」，本端已验证「逻辑是否正确」

## 复现方式

```powershell
$env:PATH = "C:\Program Files\Rust stable MSVC 1.100\bin;$env:PATH"
cd D:\TraeProject\runtime_test
cargo test --offline      # → 19 passed
```
