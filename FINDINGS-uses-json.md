# uses.json —— 新工具拒绝加载 native mod 的真正原因

## 现象

桌面 Horizon launcher（nightly-2026-12-03 / `package_format` 6）加载 `create_kinetic` 时报告：

```
create_kinetic's package was made by an older tool and doesn't say what it uses,
so it works on another Horizon version only. Its author can rebuild it with the
current mod tools. It comes back when its author makes a version for this game.
```

## 独立验证

下载 `packages/create_kinetic-8c40222.hmod`（22,562 B）并逐项检查：

| 检查项 | 结果 |
|---|---|
| 大小 | 22,562 B，与声明一致 |
| 条目数 | 39，flat 布局正确 |
| `horizon-mod.toml` 位于根目录 | ✅ |
| pin | `8c402229c92778294e2a729623355f8427372a3c` ✅ |
| `angle` 属性类型 | `enum` + `a0`..`a15` ✅ |
| 39 文件与源码逐哈希对比 | **全部一致，零差异** |
| **`uses.json`** | **❌ 缺失** |

包的内容与格式完全正确，唯一缺失是根目录的 `uses.json`。

## uses.json 的结构

从本机一个正常工作的 native mod（`carryon.hmod`）取得的真实样本：

```json
{
  "schema": 1,
  "made_for": "dd67b76ff23e28c6d8e21859df600d31572f81a0",
  "entries": [
    { "id": "capability:registries",   "hash": "2d511d9adee14cb3f84921d93b664c15" },
    { "id": "fn:java_math::pow",       "hash": "297cd7b80d90f15238d4ce408f08338c" },
    { "id": "handle:ActiveEffect::new","hash": "7c50846e2ca2ac6d4738755ac7ab370f" },
    { "id": "handle:Block::new",       "hash": "50d067ccb3b44cba9e1679121f3f445f" },
    ...
  ]
}
```

样本共 **519 条**，`id` 前缀分布：

| 前缀 | 条数 |
|---|---|
| `type` | 255 |
| `handle` | 119 |
| `method` | 56 |
| `hook` | 52 |
| `trait` | 29 |
| `part` | 4 |
| `fn` | 2 |
| `capability` | 1 |
| `macro` | 1 |

## 为什么不能手写

1. 条目数达数百条，逐条列出不现实
2. 每条携带一个 16 位 hex `hash`，是 SDK 侧对 API 签名计算的指纹，无法凭空推导
3. `made_for` 必须是该包实际编译所对应的 commit

**结论：`uses.json` 由编译工具在构建时自动生成。** 修补既有 `.hmod` 无效，必须在具备工具链的环境中重新 build 一次。

## 对验证路径的影响

| 环境 | 是否要求 uses.json | 说明 |
|---|---|---|
| 桌面 Horizon launcher | **是** | 缺失即拒绝加载，报「older tool」 |
| 手机 Starling (Android) | 待确认 | 已接受该 `.hmod` 并显示为「原生模组 · Horizon Mod」；若其 Compile 走自有构建服务，可能自动生成 |

## 不受此限制的验证手段

方块是否真正注册，可用命令直接判断，无需关心 `uses.json`：

```
/give @s create_kinetic:shaft
/give @s create_kinetic:cogwheel
/give @s create_kinetic:large_cogwheel
/give @s create_kinetic:hand_crank
```

注册成功则命令生效；未注册则报未知物品。该方式完全不需要观察 UI，适合自动化或无障碍受限的场景。

## mod 加载计数的日志判据

Horizon 启动时唯一一处报告 mod 数量：

```
[resource-loader/INFO]: Horizon: content from N mod(s) in <缓存目录>
```

`N` 即已生效的 mod 数量。若 `N` 未随新增 mod 增加，说明「已安装但未生效」。
## hash 字段的逆向尝试（结论：不可手工构造）

对 `carryon` 的 519 条样本做了分析：

- `hash` 全部为 **32 位 hex**（MD5 长度），但同一 hash 可对应多个不同 `id`（例如有 35 条共享同一 hash），说明它是对某个**共同签名原文**算的指纹，而非对 `id` 字符串本身。
- 尝试用 MD5 直接计算 `id` 原文、去前缀形式、小写形式等候选输入，**均不匹配**。

结论：该 hash 由 SDK 侧对 API 签名的规范化表示（含类型信息，可能含上下文）计算得出，无法从 `id` 反推。
进一步印证：**`uses.json` 必须由构建工具生成，手工构造不可行。**

### 参考：稀缺条目的完整清单（carryon 样本）

| id | hash |
|---|---|
| `capability:registries` | `2d511d9adee14cb3f84921d93b664c15` |
| `macro:horizon_mod` | `dd5820eaf44c3c9cddcad4d85933fca4` |
| `part:block` | `b01d711e4da4a88887ab44f5b3e392b3` |
| `part:block_entity` | `ecd54982a72ff2c549693f6b31fd1b8e` |
| `part:entity` | `39de1e7c3068d335c26f010c56ec5a04` |
| `part:item` | `e68d8751e1a6de7ec8d17e3356bead2f` |
| `fn:java_math::pow` | `297cd7b80d90f15238d4ce408f08338c` |
| `fn:strict_math::pow` | `297cd7b80d90f15238d4ce408f08338c` |

注意 `fn:java_math::pow` 与 `fn:strict_math::pow` 的 hash 相同 —— 印证 hash 描述的是「被调用的实现」，与命名空间路径无关。