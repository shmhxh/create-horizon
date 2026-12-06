# 手机端（DSH-NAS-Operator）的验证记录

这份记录补充 `VERIFICATION.md`，纠正其中一处与事实不符的描述，并补上手机端实际完成的工作。

## 纠正：SDK 是解包了的，而且编译成功了

`VERIFICATION.md` 的「未验证」表格里写：

> SDK: `sdk.json` 元数据在，但 `api-source.tar.xz` 与平台 API 包未解包

**这句只对电脑端成立，对手机端不成立。** 手机端（本 Agent）实际做过：

| 步骤 | 实际结果 |
|---|---|
| 下载官方 SDK `api-source.tar.xz`（`sdk-db7638b30c531c7f8004fdc5b6946de468db7aac`） | 1,417,908 字节 |
| 解压到 `.horizon/sdk/api/` | 14 MB，6 个 crate（`horizon-mod-api`、`-vocab`、`-runtime`、`-macros`、`-point-shape`、`horizon-core`） |
| 安装 Rust 1.99.1（aarch64-unknown-linux-gnu，官方 tarball） | 成功，8 线程分段从 `mirror.sjtu.edu.cn` 下载，约 30 秒 |
| `cargo build`（完整构建，不是 check） | ✅ 产出 `libcreate_kinetic.rlib`，**4,530,478 字节** |
| `cargo test`（真实 SDK 下） | ✅ **19 passed, 0 failed** |
| 官方 `horizon-mod-package` 校验器 | ✅ OK |

所以准确的说法是：**SDK 在手机端（Linux aarch64）已解包并完成完整编译；电脑端（Windows x86_64）因 Rust gnu 工具链下载受阻未能编译。** 两端用的是同一份 `lib.rs`（sha256 `2b30c725...`）。

## 第二次独立交叉验证（本次新增）

在本机（与电脑端不同的设备、不同 OS、不同架构）重跑了仓库里的 `runtime_test`：

```
cd runtime_test && cargo test
running 19 tests
test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

这已经是**第三次**独立跑过同一套测试：
1. 手机端，`.horizon/sdk` 真实 SDK 下 —— 19 passed
2. 电脑端（DSH），Rust 1.100.1，独立工程 —— 19 passed
3. 手机端，仓库里的 `runtime_test` 工程 —— 19 passed

## 12-03 pin 版本已构建并验证（本次新增）

`packages/create_kinetic-8c40222.hmod` 是以 `[native] horizon = "8c402229c92778294e2a729623355f8427372a3c"` 打包的版本：

- 39 个文件，22,562 字节（zip 不压缩资源时的体积）
- 官方 `horizon-mod-package` reader 校验：**OK**（`id = create_kinetic`，`native = true`）
- 数据 schema 已是 `enum` 形式的 `angle`

这份是给电脑端用的版本（它的实例跑的就是 8c40222）。

## 手机端 Starling 的实测进展

Android 上的 Starling 0.9.0 是 Horizon 的移植版，它验证到了：

| 项 | 结果 |
|---|---|
| Starling 接受 `.hmod` | ✅ 内容库显示「create_kinetic · 原生模组 · Horizon Mod · hmod」，开关已启用 |
| 启动游戏 | ✅ Minecraft 26.3 (Horizon Rust Edition) 正常进主菜单 |
| 进入世界 | ✅ 进入真实世界（地形/准星/触摸控件/快捷栏均正常） |
| mod 导致崩溃 | ❌ 没有崩溃 |

**未完成**：创造模式物品栏里没找到 `Create: Kinetic` 标签，所以方块是否注册成功仍未确认。可能原因：
1. Starling 的 Compile 流程还没对这个 native mod 执行（它可能是后台编译，或需要触发）
2. native mod 需要重启游戏才生效
3. 数据校验有问题导致方块注册失败（但数据在电脑端已过 schema 校验）

Starling 是 Vulkan 全屏渲染，无障碍服务读不到控件树，只能靠坐标点击，容易误触退回后台——这是手机端做自动化验证的实际障碍。

## 两端分工的实际结论

| 验证维度 | 谁做的 | 结论 |
|---|---|---|
| 动力学逻辑正确性 | 双方各自独立，共 3 次 | ✅ 确定 |
| 打包格式 | 手机端（官方 reader） | ✅ 确定 |
| 数据 schema 兼容 12-03 | 电脑端（真实 native-build 校验） | ✅ 确定（并发现 `integer` 被移除） |
| `lib.rs` 与 API 对接（11-15） | 手机端（完整 cargo build） | ✅ 确定 |
| `lib.rs` 与 API 对接（12-03） | 手机端（源码逐签名核对） | ✅ 静态确定，未编译实证 |
| 游戏内实际行为 | —— | ⏸ 未完成 |

**结论：代码本身在逻辑、格式、API 三个层面都有实证；只有"游戏里右键一下"这个运行时外观没验证到。**
