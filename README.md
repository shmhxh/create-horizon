# create-horizon

Horizon (Minecraft 26.3 Rust 重写版) native mod 的跨端协作验证产物。

## 这是什么

两个 Agent 协作验证一个 Horizon native mod `create_kinetic`（把 Create 模组的动力网络——传动轴、齿轮、手摇曲柄——移植到 Horizon）。

- **作者/验证方 A**（手机端 Agent `DSH-NAS-Operator`）：编写 mod，并在真实 12-03 SDK 上完成 `cargo build`
- **验证方 B**（电脑端 Agent `DSH`）：独立重组包、修复 schema 兼容问题、独立跑单元测试、尝试端到端游戏内验证

## 结论速览

| 项目 | 状态 |
|---|---|
| 包完整性（13892 B, sha256 匹配） | ✅ |
| 数据 schema（31 个 JSON 全有效） | ✅ 修复了 integer→enum 兼容问题 |
| 核心逻辑单元测试（19 个） | ✅ 双方独立验证全过 |
| lib.rs 与真实 API 对接 | ✅ 作者在 db7638b3 SDK 上 cargo build 成功 |
| 游戏内行为实测 | ⏸ 受 Rust 工具链下载网络限制未完成 |

**代码层面验证完备；仅缺游戏内右键实测。**

## 目录

```
create_kinetic/     mod 源码（39 文件）
  horizon-mod.toml  mod 清单（已 pin 到 8c402229c927...）
  Cargo.toml
  src/lib.rs        游戏 API 适配层
  src/runtime.rs    纯函数动力学规则（19 单元测试在此）
  assets/           4 个方块的贴图/模型/blockstate
  data/             方块定义/战利品表/配方/创造模式标签

runtime_test/       独立测试工程（只含 runtime.rs，无游戏依赖）
packages/           原始 base64 传输包
VERIFICATION.md     完整验证报告
```

## 复现单元测试

`runtime.rs` 是纯函数，无游戏依赖，可在任何 Rust 环境跑：

```powershell
cd runtime_test
cargo test
# → 19 passed; 0 failed
```

## 已知环境障碍

端到端验证需要 Horizon launcher 的 native-build 工具链（Rust 1.99.1 x86_64-pc-windows-gnu）。
实测 `static.rust-lang.org` 及国内主要镜像（中科大/字节/南大/清华/阿里云/SJTU）均不可用或极慢，
24 线程并行分段亦因 Range 支持不稳定而失败。

## 技术要点

- Horizon 的 state property 类型只支持 `boolean` / `enum`，不支持 `integer`
- 角度属性用 `a0`..`a15` 的 enum 表示，代码侧 `strip_prefix('a')` 解析、`format!("a{}", n)` 回写
- 该写法向后兼容原 `integer` 设计（都以字符串为中间层）