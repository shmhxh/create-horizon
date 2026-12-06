# 运行时加载规则（官方文档）

来源：`arismoko/horizon` @ `8c40222` 的 `docs/modding/src/how-to/native-mods/13-runtime-packages-and-identity.md`

这些规则解释了「mod 已安装、开关已开，但方块不注册」的现象。

## 1. 包的读取位置

> The game reads each compiled mod's package from `<executable directory>/horizon-native-mods/<id>/`,
> not the working directory or a build record.

包必须在**可执行文件同级目录**的 `horizon-native-mods/<id>/` 下。仅产出编译产物而包位置不对，仍无法加载。

## 2. 启动时的强校验

> **Startup validation**: Before installing hooks or starting a world, the game refuses missing,
> unreadable, content-only or identity-mismatched packages. The error begins
> `Compiled native mods cannot be loaded:` and lists the affected mods and paths.
> Restore the packages exported with that executable or rebuild it.

**判定 Compile 是否成功的最直接依据**：在日志中搜索

```
Compiled native mods cannot be loaded
```

| 搜索结果 | 含义 |
|---|---|
| 出现该行 | Compile 已过，但包校验失败（后续列出 mod id 与路径） |
| 未出现，且 mods 列表含该 mod | 加载成功 |
| 未出现，且 `mods {}` 为空 | Compile 从未执行 |

## 3. 身份三方一致

> The package's `id`, `version` and `side` must match the embedded inventory.

`horizon-mod.toml` 的 `id` / `version` / `side` 必须与游戏内嵌清单完全一致。
`create_kinetic` 为 `id=create_kinetic, version=0.1.0, side=both`。

## 4. content-only 与 compiled 的区别

> Content-only mods: These use the working directory, player toggles and explicit `--dev-mod` paths.
> A content package cannot shadow a compiled mod's id.

**这是本项目在 Starling 上现象的解释**：

- 内容库显示「原生模组 · Horizon Mod · 开关已打开」→ 说明被识别为 **content-only**
- 但日志 `starting with the last world's mods {}` 为空、方块数为原版数量 → 无编译产物被加载

content-only 走工作目录 + 玩家开关，不经过 compiled 加载路径，因此方块不注册。

## 5. native-mods.json 的性质

> `native-mods.json` is provenance and rebuild status, not game identity, authentication,
> announcements or startup input.

它只是 launcher 的构建溯源记录，**不能**用来判断游戏实际加载了哪些 mod。

## 6. 分发时的注意事项

> Move the executable, prepared resources and `horizon-native-mods/` package directory together
> when you distribute a native build. Keep each copied project's flat manifest, crate, assets and data.

分发 native 构建时，可执行文件、已准备资源与 `horizon-native-mods/` 三者必须一起移动。

## 对 Starling（Android）的推断

Starling 走自己的 Compile 流程（上传 GitHub 构建服务 → 下载 `.so` → 重启）。
其日志中缺少桌面版的 `content from N mod(s)` 行，等价位是：

```
Horizon: starting with the last world's mods {}          ← 世界存档记录的 mod 列表
Horizon: resources loaded in Xs; N block states, M items ← N/M 判断有无新内容
```

基线（无 mod）：35,723 block states，1,658 items。
`create_kinetic` 应增加 4 个方块。