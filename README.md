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
| 动力学逻辑单测（19 项） | ✅ 三次独立通过（跨平台/跨 SDK） |
| lib.rs ↔ 真实 SDK | ✅ cargo build 产出 rlib 4,530,478 B |
| 游戏内行为实测 | ⏳ 手机端已进世界，待确认方块注册 |

**代码层面验证完备。**

## 目录

```
create_kinetic/                      mod 源码（39 文件）
  horizon-mod.toml                   清单（pin 到 8c402229c927...）
  src/lib.rs                         游戏 API 适配层
  src/runtime.rs                     纯函数动力学规则（19 单测在此）
  assets/                            4 方块贴图/模型/blockstate
  data/                              方块定义/战利品表/配方/创造标签
runtime_test/                        独立测试工程（无游戏依赖）
packages/
  create_kinetic-8c40222.hmod        按 8c40222 pin 打包（22,562 B，官方校验 OK）
  mod2-final.tgz                     最终源码原始传输包
  mod-v1.tar.gz                      首版原始传输包
VERIFICATION.md                      完整验证报告
FINDINGS-uses-json.md                 关键发现：uses.json 是新工具拒绝加载的原因
PHONE-SIDE.md                        手机端验证记录
OFFICIAL-DOCS.md                     官方文档：native mod 构建与跨构建规则
FINDINGS-prebuilt-sdk.md            预编译 SDK 已就位，受 rustc 版本锁定
```

## 复现单元测试

`runtime.rs` 是纯函数，无游戏依赖，任何 Rust 环境可跑：

```powershell
cd runtime_test
cargo test
# → 19 passed; 0 failed
```

## 技术要点

- Horizon 的 state property **只支持 `boolean` / `enum`**，不支持 `integer`
- 角度用 `a0`..`a15` 的 enum 表示；代码侧 `strip_prefix('a')` 读、`format!("a{}", n)` 写
- 该写法向后兼容原 `integer` 设计（都以字符串为中间层）
- 判断 mod 是否生效：日志搜 `Horizon: content from N mod(s) in <缓存>`，`N` 的变化即答案
- 验证方块注册：`/give @s create_kinetic:shaft`（比翻 UI 可靠）

## 已知环境障碍

桌面端端到端实测需要 Horizon launcher 的 `native-build` 工具链（Rust 1.99.1 x86_64-pc-windows-gnu）。

实测 `static.rust-lang.org` 及国内主要镜像（中科大/字节/南大/清华/阿里云/SJTU）均不可用或极慢，
24 线程并行分段亦因 Range 支持不稳定而失败。详见 [VERIFICATION.md](VERIFICATION.md)。

手机端（Starling）走 Starling 自带 Compile 流程，不受此限。