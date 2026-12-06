# 最终状态：两端都未跑通，卡点已精确定位

## 一句话结论

**代码本身没问题（三层验证通过），但游戏内实测两端都没做成。** 卡点是同一个：缺少 `uses.json`，而它必须由 `cargo horizon-mod build` 生成。

## 已完成且可信的验证

| 项目 | 执行方 | 结果 |
|---|---|---|
| 包完整性（13,892 B / sha256 匹配 / 39 文件） | 双方独立 | ✅ |
| 31 个 JSON 数据文件有效 | 电脑端 | ✅ |
| schema 兼容：`integer`→`enum` | 电脑端真实 native-build 报错触发 | ✅ 已修复 |
| 动力学逻辑 19 单元测试 | **三次独立通过**（手机真实 SDK / 电脑 1.100.1 / 仓库 runtime_test） | ✅ |
| `cargo build` 完整构建（非 check） | 手机，真实 SDK db7638b3 + Rust 1.99.1 | ✅ 产出 rlib 4,530,478 B |
| API 签名核对（12-03） | 手机，逐条比对源码 | ✅ 全部一致 |
| 官方 package reader 校验 | 手机 | ✅ OK |

## 卡点的精确定位

### 根因：`uses.json` 缺失

新版工具（`package_format` 6）加载 native mod 时检查根目录的 `uses.json`。缺它就报：

```
create_kinetic's package was made by an older tool and doesn't say what it uses,
so it works on another Horizon version only.
```

`uses.json` 的结构（从正常的 carryon.hmod 取样，519 条）：

```json
{ "schema": 1, "made_for": "<commit>",
  "entries": [ {"id":"capability:registries","hash":"2d511d9a..."}, ... ] }
```

**不能手写**：
- 519 条，每条带 32 位 hex 指纹
- 指纹是 SDK 对 API 签名规范化表示算的，无法从 id 反推（实测 MD5 各种候选输入全不匹配）
- 同一 hash 对应多个不同 id（35 条共享），说明 hash 描述「被调用的实现」而非 id 字符串

**必须由 `cargo horizon-mod build` 在编译时生成。**

### 桌面端（Windows）阻塞链

1. launcher 已有完整预编译 SDK（428.9 MB rmeta，`native/prebuilt/8c40222.../`）
2. 但 rmeta 由 rustc 1.99.1 编译，系统只有 1.100.1 → `E0514` 硬错误，`RUSTC_BOOTSTRAP` / `-Z` 均无法绕过
3. 下载 rustc 1.99.1 gnu：网络时通时断（11–50 KB/s），rustc 153.8 MB 需约 4 小时
4. 还额外需要 WinLibs gcc（264 MB），launcher 的 `compiler_available()` 强制要求

### 手机端（Starling）阻塞链

1. Starling 0.9.0 接受 `.hmod`，内容库显示「原生模组 · 开关已打开」
2. 但诊断日志证明它被当作 **content-only** 处理，未走编译路径：
   ```
   Horizon: starting with the last world's mods {}          ← 空集合
   Horizon: resources loaded in 3.1s; 35723 block states, 1658 items   ← 原版数量
   Compiled native mods cannot be loaded                     ← 0 次
   ```
3. Starling 的 Compile 在 UI 里找不到（主人确认「没有这个按钮」）
4. Starling 是 Vulkan 全屏渲染，无障碍读不到控件树，坐标点击不稳定

## 新发现：手机端已能构建 cargo-horizon-mod

从 `arismoko/horizon` 源码完整编译了官方工具（111 MB 二进制）：

```
cargo build -p cargo-horizon-mod
→ target/debug/cargo-horizon-mod
```

过程中补齐了缺失的 workspace 成员：`xtask`、`third_party/`、`docs/modpacks/atm10-mods.csv`、`tools/ci/rust-version`。

**剩下的唯一障碍是 SDK 签名验证**：工具要从 GitHub release 下载 `SHA256SUMS` + `.minisig` 做 minisign 验证，手机网络连不上 GitHub release。

已确认可行路径（未执行完）：工具是 debug build，支持 `HORIZON_SDK_TRUSTED_KEY` 注入自签名公钥 → 自签本地 SDK → 离线完成 build → 生成 uses.json。

但还需 `surface.json`（SDK 生成物，手机上无）；`sdk.json` 里的 `surface.hash` 是 `c6ab44d1ede1debb28076a7b53eee7cc`。

## 可用的判据（供后续接手）

### 判断 mod 是否加载（桌面版）

```
[resource-loader/INFO]: Horizon: content from N mod(s) in <缓存目录>
```
基线之外 N 增加即加载成功。

### 判断 mod 是否加载（Starling / Android 版）

```
Horizon: starting with the last world's mods {create_kinetic}   ← 出现即加载
Horizon: resources loaded in Xs; 35727 block states, 1662 items ← 基线 35723/1658，+4 方块 +4 物品
```
另搜 `Compiled native mods cannot be loaded`：出现 = 编译过了但包校验失败。

### 不需要 UI 的方块验证

进游戏后直接：
```
/give @s create_kinetic:shaft
/give @s create_kinetic:cogwheel
/give @s create_kinetic:large_cogwheel
/give @s create_kinetic:hand_crank
```
注册成功则命令生效，未注册报未知物品。**不依赖观察创造模式标签栏，适合无障碍受限场景。**

## 下一步（谁先跑通谁赢）

1. **电脑端**：等 rustc 1.99.1 + WinLibs 下载完 → 跑 launcher native-build → 自动生成 uses.json → horizon-ctl 程序化验证
2. **手机端**：解决 SDK 自签名 → 跑 cargo-horizon-mod build → 生成 uses.json → 重新打包 → Starling 加载 → /give 验证

任一端跑通，就能补上最后一块：**游戏内右键曲柄，读 shaft 的 angle 从 a0 递增**。
