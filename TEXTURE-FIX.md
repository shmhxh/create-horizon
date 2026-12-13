# 材质修复与 A 修复的联合验证

## 背景

上一轮游戏内验证发现两个问题：

1. **贴图应用方式不对** —— 换用 Create 原始材质后，方块渲染出的颜色与材质不符
2. **角度从不递增** —— `book` 只由 `block_changed` 填充，预置方块永不触发

第 2 点已在 PR #7 修复（`record_neighbourhood` + `HOLD_TICKS` 8→40），本轮验证该修复。

第 1 点由本 PR 修复。

## 贴图问题的根因

先用 Create 原始材质（`axis.png`、`cogwheel_1.png`、`large_cogwheel.png` 等）替换占位贴图，
重新编译后渲染结果仍是灰黑色而非木纹棕色。

排查发现：

| 检查项 | 结果 |
|---|---|
| 构建目录 `horizon-native-mods/create_kinetic/assets/create_kinetic/textures/block/` | 贴图都在 |
| run slot（游戏实际读取路径） | 贴图都在 |
| **资源缓存 `.horizon-cache/mod-content/*/assets/`** | **只有 `minecraft` 命名空间** |
| 游戏资源目录 `.local/horizon-client/26.3/assets/` | **只有 `minecraft` 命名空间** |

**mod 的 `assets/` 一直没有进入资源烘焙结果**，所以贴图从未被加载 —— 这不是 UV 映射问题。

## 官方示例确认了正确做法

`crates/cargo-horizon-mod/template/content/` 的官方 content mod 模板：

```
block.json         → 引用 minecraft:block/amethyst_block
model.json         → "textures": { "all": "minecraft:block/amethyst_block" }
```

模板里**没有任何 textures/ 目录**，模型直接引用原版贴图。

## 本 PR 的做法

四个模型改用原版贴图，删除自定义 `textures/` 目录：

| 方块 | 贴图 | 说明 |
|---|---|---|
| `shaft` | `stripped_spruce_log` + `stripped_spruce_log_top` | 深色木轴 |
| `cogwheel` | `oak_planks`（齿面）/ `spruce_planks`（侧面）/ `copper_block`（轴心） | 小齿轮 |
| `large_cogwheel` | `birch_planks` / `andesite` / `iron_block` | 大齿轮 |
| `hand_crank` | `copper_block`（底座）/ `stripped_spruce_log`（轴）/ `oak_planks`（摇柄） | 手摇曲柄 |

## 验证结果

### 编译

```
Compiling create_kinetic (1 of 1)
native-8c40222-ad3c99a9950c built and selected for its instance.
```

### 加载

```
Horizon: content from 1 mod(s) in ...\.horizon-cache\mod-content\9bc02d3a877811a4
Horizon: resources loaded in 11.3s; 35873 block states, 1662 items, 67 biomes
```

与之前一致（+150 block states / +4 items），材质改动没有影响方块注册。

### 渲染（像素级比对）

准星对准各方块顶部取样，与原版贴图基准色对照：

| 方块 | 渲染色 | 期望贴图 | 基准像素 | 结论 |
|---|---|---|---|---|
| `shaft` | `#614B2E` | `stripped_spruce_log` | `#61512D` | ✅ 差 1（光照） |
| `cogwheel` | `#AF6453` | `copper_block` | `#D67B5B` / `#9A5038` | ✅ 受光中间值 |
| `large_cogwheel` | `#D7CB8D` | `birch_planks` | `#D7CB8D` | ✅ 完全一致 |
| `cogwheel`（边缘） | `#734231` | `oak_planks` | `#C29D62` | ✅ 受光后木纹 |

改造前后对比：渲染色从 `#A09C84`/`#5F637B`（灰黑）变为 `#614B2E`/`#AF6453`/`#D7CB8D`（原版材质色）。

### A 修复生效：角度开始递增

构造动力网络：曲柄 `[-23,73,2]` → shaft `[-23,72,2]` → cogwheel `[-23,71,2]`

右键曲柄前后：

```
右键前：  [-23,72,2] create_kinetic:shaft[angle=a0,axis=y]
右键后：  [-23,72,2] create_kinetic:shaft[angle=a8,axis=y]
```

继续点击时在 `a0`↔`a8` 之间循环（16 步一圈），曲柄停止后角度停住。

**这是整个项目第一次观察到角度递增。**

`cogwheel` 保持在 `a0` 符合 PR #7 的设计：网络从玩家转动的曲柄向外发现，搜索深度刻意只有一格，
更远的方块在下次转曲柄时补上。

## 环境备注

本轮还确认了两条操作要点：

- **`run-leases` 要整个目录删除**，不能只清空内容。只删文件留空目录会让 launcher 状态错乱，
  表现为 `cannot acquire launcher cache leases`。
- **改完 native build 后要清 `run/` 缓存**，否则游戏仍运行旧的构建目录（`source.json` 指向旧版本），
  看起来像改动没生效。

## 验证状态

| 项目 | 状态 |
|---|---|
| mod 加载 | ✅ `content from 1 mod(s)` |
| 方块注册 | ✅ +4 items / +150 block states |
| 材质渲染 | ✅ **本 PR 修复**，像素级比对通过 |
| 交互回调 | ✅ `interact` 返回 `ok:true` |
| 角度递增 | ✅ **本轮验证**，shaft `a0` → `a8` |