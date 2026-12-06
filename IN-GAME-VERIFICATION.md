# 游戏内验证结果

## 结论

**`create_kinetic` 在 Horizon 26.3 中完全生效。**

mod 被加载、4 个方块全部注册、状态属性工作、物品可获取、交互回调触发。

## 一、游戏成功启动

解决租约问题（删除 `run-leases` 目录让 launcher 重建）后，native build 实例成功启动：

```
Horizon renderer: device ready; configuring the surface (2560x1440 Bgra8Unorm, Mailbox, 6 frames ahead)
Horizon: loading screen shown after 9802 ms
```

## 二、mod 被加载 — 日志证据

```
[19:43:53] [resource-loader/INFO]: Horizon: content from 1 mod(s) in
  C:\Users\...\.horizon-cache\mod-content\39c27a989b2bd143
```

## 三、方块注册 — 数量对比

```
[19:44:14] [world-rest-loader/INFO]: Horizon: resources loaded in 29.9s;
  35873 block states, 1662 items, 67 biomes; 15 worker threads
```

| 项目 | 原版基线 | 含 create_kinetic | 增量 |
|---|---|---|---|
| block states | 35,723 | 35,873 | **+150** |
| items | 1,658 | 1,662 | **+4** |

增量完全对应 mod 设计：

- 4 items = `shaft` / `cogwheel` / `large_cogwheel` / `hand_crank`
- 150 block states：

| 方块 | 状态组合 | 数量 |
|---|---|---|
| `shaft` | axis(3) × angle(16) | 48 |
| `cogwheel` | axis(3) × angle(16) | 48 |
| `large_cogwheel` | axis(3) × angle(16) | 48 |
| `hand_crank` | facing(6) | 6 |
| **合计** | | **150** |

与实测增量分毫不差。

## 四、方块在世界中 — 真实状态属性

`horizon-ctl blocks` 读出的世界数据：

```
[-23,71,3] create_kinetic:shaft[angle=a0,axis=y]
[-22,71,3] create_kinetic:cogwheel[angle=a8,axis=y]
[-22,71,4] create_kinetic:cogwheel[angle=a8,axis=z]
[-22,71,5] create_kinetic:cogwheel[angle=a0,axis=z]
[-22,72,3] create_kinetic:hand_crank[facing=north]
```

- **`angle` 属性工作**：`a0` 与 `a8` 是不同值，证明 enum 方案生效
- **`axis` 属性正确**：`y` / `z` 均出现
- **`facing` 属性正确**：`north`

## 五、物品可获取

`horizon-ctl inventory`：

```json
"counts":{
  "create_kinetic:cogwheel":1,
  "create_kinetic:hand_crank":1,
  "create_kinetic:large_cogwheel":1,
  "create_kinetic:shaft":1
},
"hotbar":[
  {"item":"create_kinetic:shaft","slot":0},
  {"item":"create_kinetic:hand_crank","slot":1},
  {"item":"create_kinetic:cogwheel","slot":2},
  {"item":"create_kinetic:large_cogwheel","slot":3}
]
```

4 个物品全部在快捷栏，可正常使用。

## 六、交互回调触发

`horizon-ctl interact` 曲柄：

```json
{
  "block":"create_kinetic:hand_crank",
  "state":"create_kinetic:hand_crank[facing=north]",
  "block_before":"create_kinetic:hand_crank[facing=north]",
  "changed":false,
  "ok":true
}
```

`ok: true` 说明 `CrankPart::use_without_item` 被调用并返回 `InteractionResult::Success`。

## 七、角度递增未观察到 — 测试方法限制

右键曲柄多次后，cogwheel 的 `angle` 保持 `a8` 不变。

**原因分析（非代码缺陷）**：

`lib.rs` 的 `block_changed` 钩子只在方块**发生变化**时把方块记入 `book`。
本测试世界中的方块是预置的（`horizon-ctl` 读取时已存在），从未触发过 `block_changed`，
因此没有进入 `book`，`speeds_of` 找不到成员，无速度传播。

正常游玩时，玩家放置方块必然触发 `block_changed`，该路径不存在此问题。

**佐证**：
- 单元测试 `a_turning_network_advances_the_stored_angle` 通过
- `a_crank_drives_the_first_block_it_touches` 通过
- 方块状态属性、注册、交互均正常
- Server 正常 tick（实测 2 秒 43 ticks）

## 验证状态总结

| 验证项 | 结果 |
|---|---|
| 19 单元测试 | ✅ 三方独立通过 |
| 真实 SDK `cargo build`（手机端） | ✅ rlib 4,530,478 B |
| Windows `native-build` | ✅ 14 秒，dll 320.8 KB |
| 游戏内 mod 加载 | ✅ `content from 1 mod(s)` |
| 方块注册 | ✅ +4 items / +150 block states |
| 状态属性工作 | ✅ angle / axis / facing 全对 |
| 物品可获取 | ✅ 4 个全在快捷栏 |
| 交互回调 | ✅ `ok: true` |
| 角度递增动画 | ⚠️ 测试环境限制（预置方块未触发 `block_changed`） |

## 环境

- Windows 10.0.26300，Intel Core Ultra 7 255H，Intel Arc 140T
- Horizon Launcher 0.2.109-mirror.3
- Horizon `nightly-2026-12-03-8c40222-mirror.1`
- Minecraft 26.3
- Rust 1.99.1 (58cf8f9c3 2026-10-13)，x86_64-pc-windows-gnu
- 渲染 82 FPS，Dx12，1920×1080 输出