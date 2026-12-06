# Starling 0.9.0 不支持 native mod 编译（实测结论）

## 结论

**Starling 0.9.0（Android）根本不编译 native `.hmod`。** 它把 native mod 当作 content-only 包导入，然后直接启动游戏，过程中没有任何编译动作。

这意味着 `uses.json` 的问题在 Starling 上无关紧要 —— 即使包里有正确的 `uses.json`，Starling 也不会去编译它。

## 实测证据（带 uses.json 的包）

### 测试包

`packages/create_kinetic-uses.hmod`
- 31,243 字节
- 含正确的 `uses.json`（158 条 entries，`made_for` = pin 的 commit）
- 官方 `cargo-horizon-mod check` 与 `horizon-mod-package` reader 双重校验通过

### 导入过程（launcher-latest.log）

```
[15:47:24] "Horizon Mod (.hmod)  •  30.5 KiB"              ← 包被正确识别
[15:47:24] "Imported [address removed] into Mods. Enable it in game settings."
[15:47:26] "Selection saved for the next game launch"
[15:47:31] "正在启动 Starling…"                            ← 5 秒后就启动游戏
```

从「Imported」到启动只隔 **5 秒**，中间**没有任何**编译、下载或构建相关日志。

### 游戏启动后（latest.log）

```
[15:47:33] Horizon: starting with the last world's mods {}                        ← 空集合
[15:47:37] resources loaded in 3.9s; 35723 block states, 1658 items, 67 biomes    ← 原版基线
```

无 `Compiled native mods cannot be loaded` 错误 —— 说明根本没走到 compiled 加载路径。

### 游戏内验证

创造模式物品栏无 `Create: Kinetic` 标签；聊天框执行：

```
/give @s create_kinetic:shaft
```

返回「未知物品」。

## 与之前诊断的对比

| 时间 | 包 | mods 列表 | 方块数 | 结论 |
|---|---|---|---|---|
| 06:04 | 22,562 B（无 uses.json） | `{}` | 35,723 | 未加载 |
| 15:47 | 31,243 B（**有 uses.json**） | `{}` | 35,723 | **仍未加载** |

两次结果完全相同 —— 证明**加 `uses.json` 不改变 Starling 的行为**，因为它不走编译路径。

## UI 层面

Starling 的「内容库」只显示开关（启用/禁用），**没有 Compile 按钮**（用户多次确认「没有这个按钮」）。

Starling 源码（`crates/horizon-client/src/game/starling/native_builds.rs`）里确实有 `Act::Compile`，但它属于 native build 管理界面，该界面在 0.9.0 的 Android 版里没有暴露出来，或者需要满足某些前置条件（如已通过目录安装的 native build 存在）。

## 其它障碍（Android 端）

- Starling 是 Vulkan 全屏渲染，无障碍服务读不到控件树，只能靠坐标点击，容易误触
- 系统文件选择器 `com.android.documentsui` 不在手机控制白名单，自动化无法完成导入

## 结论与建议

| 环境 | 能否验证 native mod |
|---|---|
| **桌面 Horizon launcher** | ✅ 官方支持（native-build 流程） |
| **手机 Starling 0.9.0** | ❌ 不支持编译 |

**因此，native mod 的游戏内验证只能在桌面 Horizon launcher 上完成。** 手机端可做的验证止步于：

- ✅ 包格式被接受（内容库识别为「原生模组」）
- ✅ 游戏本身能正常启动、进世界
- ❌ 方块注册 / 代码行为

## 带 uses.json 的包仍有价值

`packages/create_kinetic-uses.hmod` 对**桌面 launcher** 是有效的 —— 它解决了桌面端「旧工具做的包」的拒绝问题。桌面端可以直接用这个包，不必再跑一次 `cargo horizon-mod build` 生成 uses.json（除非 launcher 坚持自己生成）。
