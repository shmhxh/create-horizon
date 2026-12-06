# Windows 端编译成功记录

## 结论

**`native-build` 编译成功，产出 `create_kinetic.dll` 320.8 KB。**

这是本项目第一次在 Windows 端完成真实编译。

## 编译输出

```
Checking 1 mod
Using the mod tools for your Horizon version kept from an earlier build
Prebuilt game: only the mods compile (optimized)
Compiling the mods against the prebuilt game
Compiling create_kinetic (1 of 1)
Installing the build
Your mods are built (took 14 s).
native-8c40222-91a43b79065a built and selected for its instance.
```

## native-mods.json（launcher 权威记录）

```json
{
  "base": "nightly-2026-12-03-8c40222-mirror.1",
  "horizon": "8c402229c92778294e2a729623355f8427372a3c",
  "horizon_mixins": "e59da9094f0c2fdda6c627fe9eff22dec6a906f0",
  "rust": "1.99.1",
  "profile": "optimized",
  "route": "prebuilt-api",
  "left_out": [],
  "target": "client",
  "rust_target": "x86_64-pc-windows-gnu",
  "secs": 3,
  "mods": [{
    "id": "create_kinetic",
    "version": "0.1.0",
    "sha256": "01e8c1c4aa9efa41a7179b31bfd39f6e11e4a7525f688574f1a646c5c1342482",
    "internals": []
  }],
  "libraries": [{
    "file": "create_kinetic.dll",
    "sha256": "7be53d56c893767232bbe67a1330d7793e9e5ae6a71f309899140832166be9a7",
    "kind": "mod",
    "mod": "create_kinetic",
    "identity": "8c402229c92778294e2a729623355f8427372a3c create_kinetic 0.1.0 1.99.1"
  }]
}
```

关键字段：
- **`left_out: []`** —— mod 未被排除，是有效构建
- **`internals: []`** —— 只用 mod API，无 internals
- **`route: prebuilt-api`** —— 走预编译 SDK 路线

## 工具链安装（踩坑记录）

### 必须用完整 MSI，不能用分组件 tar.gz

官方 `rust-std-1.99.1-x86_64-pc-windows-gnu.tar.gz` 组件包里，`core`/`alloc`/`compiler_builtins` **只有 `.rmeta`，没有 `.rlib`**。
而 launcher 用 `-C prefer-dynamic` 编译，要求 rlib：

```
error: crate `core` required to be available in rlib format, but was not found in this form
```

完整安装包 `rust-1.99.1-x86_64-pc-windows-gnu.msi`（363 MB）里才有 `libcore-*.rlib`（2.3 MB）。

**MSI SHA256 验证**：`8a5c93727d7ac758554193c7ece9916fa3c7aa1e9478a3a42e18c2e0a3ed2d2c` ✓

### MSI 可用管理员安装提取，不必装到系统

```powershell
msiexec /a rust-1.99.1-x86_64-pc-windows-gnu.msi /qn TARGETDIR=<目录>
```

### 工具链目录布局

```
%APPDATA%\horizon-launcher\rust\1.99.1-x86_64-pc-windows-gnu\
  bin\           rustc.exe / cargo.exe
  lib\rustlib\x86_64-pc-windows-gnu\lib\   完整 std（含 rlib）
  mingw64\bin\   gcc.exe / dlltool.exe（来自 WinLibs）
  .installed     空文件，标记安装完成
```

### .installed 判定逻辑

launcher 源码 `rust_toolchain.rs`：

```rust
const COMPLETE: &str = ".installed";

pub fn installed() -> Option<Toolchain> {
    if !(toolchain.dir.join(COMPLETE).is_file() && toolchain.compiler_available()) {
        return None;
    }
    ...
}

fn compiler_available(&self) -> bool {
    // Windows: mingw_bin().join("gcc.exe").is_file()
}
```

即：`.installed` 存在 **且** `mingw64\bin\gcc.exe` 存在。

### gcc 来源

winget 装 WinLibs，版本与 launcher 源码 pin 的完全一致：

```
winget install BrechtSanders.WinLibs.POSIX.MSVCRT
→ gcc.exe (MinGW-W64 x86_64-msvcrt-posix-seh, built by Brecht Sanders, r3) 16.2.0
```

### 下载加速：aria2

本机装有 Rayburst，其内置 `aria2-next 3.1.0`：

```
"C:\Program Files\Rayburst\aria2-next.exe" -x 16 -s 16 -k 1M -d <目录> -o <文件> <URL>
```

效果：`static.rust-lang.org` 单线程 11 KB/s → 16 连接 **1.8–2.4 MiB/s**（约 200 倍）。
rustc（153.8 MB）几分钟下完。

## 重要发现：native-build 不生成 uses.json

构建目录里**没有 `uses.json`**。

说明 `native-build` 与 `cargo horizon-mod build` 是两条不同路线：

| 路线 | 产物 | uses.json |
|---|---|---|
| `native-build`（launcher） | 直接编出 `.dll` 装进构建 | **不生成** |
| `cargo horizon-mod build` | 打包 `.hmod` | 生成 |

`uses.json` 只在「mod 的 pin 与当前 build 不一致、需要判断适配性」时才需要。
pin 一致时直接编译，不需要它。

这修正了早期「launcher 因缺 uses.json 而拒绝」的判断。

## 运行时：卡在 native build 的 DLL 架构

编译成功后启动游戏失败：

```
Horizon: cannot acquire launcher cache leases: 系统找不到指定的文件。 (os error 2)
```

### 对照实验

| 实例 | 构建类型 | 结果 |
|---|---|---|
| `horizon-2` | `nightly-2026-11-13-9f42064`（单体 exe，102 MB） | ✅ 正常启动 |
| `horizon` | `native-8c40222-91a43b79065a`（DLL 架构） | ❌ 租约错误 |

### 架构差异

native build 是 DLL 分离架构：

```
horizon-client.exe          1 MB      （外壳）
horizon_core.dll            5.8 MB
horizon_mod_host.dll      124.8 MB
horizon_mod_runtime.dll     1 MB
horizon_mod_wasm.dll       47.5 MB
mod_api.dll                 5.4 MB
mod_vocab.dll              52.7 MB
std-f903e3d16df36da5.dll    5.2 MB
create_kinetic.dll          320 KB    （我们的 mod）
```

这套架构需要 launcher 在启动时注册 runtime slot 并持有租约。离线启动器（HorizonOfflineLauncher）不完整支持。

### 已尝试且失败的启动方式

1. `horizon-offline-launcher play --instance horizon` → 租约错误
2. `horizon-ctl launch --game <native>\horizon-client.exe` → 租约错误
3. 直接运行 `horizon-client.exe --game-dir <native> --resources ...` → 租约错误
4. 官方 `horizon-launcher-setup.exe play` → 要求微软账号登录
5. 补齐 `.auto-installed` / `.last-used` / `research-lock.json` → 无效
6. 清理全部 `.lock` 文件后重试 → 旧实例恢复可启动，新实例仍失败

## 环境信息

- Windows 10.0.26300，Intel Core Ultra 7 255H，Intel Arc 140T
- Horizon Launcher 0.2.109-mirror.3
- Horizon nightly-2026-12-03-8c40222-mirror.1
- Minecraft 26.3
- Rust 1.99.1 (58cf8f9c3 2026-10-13)，x86_64-pc-windows-gnu
- gcc 16.2.0 (WinLibs POSIX MSVCRT r3)

## 本目录内容

- `create_kinetic.dll` —— 编译产物（320.8 KB）
- `native-mods.json` —— launcher 的构建记录

## 后续

要完成「游戏内方块注册 + 右键转 90 度」验证，需要：

1. 一个能登录微软账号的 Horizon Launcher 环境（官方 launcher 而非离线版）
2. 或修复离线启动器对 native build DLL 架构的支持
3. 或等 Starling 开放 native 编译能力

代码层面的验证已完备：19 单测三方通过、真实 SDK cargo build 成功、launcher native-build 成功。