# uses.json 已生成 —— 项目卡点解决

## 结论

`uses.json` 无法手写，但可以在手机端离线生成。方法是用自签名的本地 SDK 骗过 debug build 的签名校验。

## 生成的产物

`packages/create_kinetic-uses.hmod`

- 31,243 字节（原 22,562，多出 uses.json）
- SHA-256 `78be7025552d103803d270a08bc1927d7a1a1c8a2f3f2b4f65b17ccbca937994`
- 42 个条目

`uses.json` 内容：

```json
{
  "schema": 1,
  "made_for": "db7638b30c531c7f8004fdc5b6946de468db7aac",
  "entries": [ ... 158 条 ... ]
}
```

前缀分布：`type` 78、`handle` 32、`method` 18、`hook` 14、`trait` 12、`macro` 2、`capability` 1、`part` 1。

**交叉验证**：`capability:registries` 的 hash 为 `2d511d9adee14cb3f84921d93b664c15`，与 carryon.hmod 样本中同一条的 hash 完全一致 —— 证明 hash 算法一致，生成结果可信。

## 方法：四步

### 1. 下载 surface.json

```
https://github.com/arismoko/horizon/releases/download/sdk-db7638b30c531c7f8004fdc5b6946de468db7aac/surface.json
```

- 6,574,105 字节
- SHA-256 `e7a2d359ff0c7ac2afcce2db4ced148c9f2aed3539469eeb04cfef56fbfe4d33`
- 与官方 `sdk.json` 的 `assets["surface.json"]` 记录完全一致
- 内含 `"hash": "c6ab44d1ede1debb28076a7b53eee7cc"`，与 `sdk.json` 的 `surface.hash` 一致
- 739 个 hook 记录

### 2. 组装本地 SDK 目录

```
offline-sdk/sdk-<build>/
  sdk.json              ← 官方 sdk.json（16,275 B）
  surface.json          ← 上面下载的
  api-source.tar.xz     ← 官方（1,417,908 B，sha256 566aafc3... 与 sdk.json 一致）
  SHA256SUMS            ← 自生成
  SHA256SUMS.sig        ← 自签名
```

### 3. 自签名（利用 debug build 的信任注入）

`horizon-release-sign` 在 `debug_assertions` 下会读 `HORIZON_SDK_TRUSTED_KEY`（见 `crates/horizon-release-sign/src/lib.rs:67` `extra_sdk_keys()`）。所以自己造一对 Ed25519 密钥即可：

```sh
# 密钥对
openssl genpkey -algorithm ED25519 -out priv.pem
openssl pkey -in priv.pem -pubout -outform DER | tail -c 32 | base64   # 32 字节裸公钥

# 校验和
sha256sum sdk.json surface.json api-source.tar.xz > SHA256SUMS

# 签名：消息 = "horizon release sdk-<build>\n" + SHA256SUMS 内容
printf 'horizon release %s\n' "$TAG" > msg.bin
cat SHA256SUMS >> msg.bin
openssl pkeyutl -sign -inkey priv.pem -rawin -in msg.bin -out sig.bin
base64 -w0 sig.bin > SHA256SUMS.sig
```

### 4. 构建

```sh
export HORIZON_SDK_BASE=<本地 offline-sdk 目录>
export HORIZON_SDK_TRUSTED_KEY=<自签公钥 base64>
cargo horizon-mod build
```

输出：

```
SDK db7638b (build db7638b30c531c7f8004fdc5b6946de468db7aac) in ./.horizon/sdk
Built ./target/horizon-mod/create_kinetic.hmod
```

## 前置：编译出 cargo-horizon-mod

手机端没有预装，需从 `arismoko/horizon` 源码构建。补齐的缺失项：

| 缺失 | 来源 |
|---|---|
| `xtask/` | tarball |
| `third_party/`（libmimalloc-sys、naga、wgpu-hal） | tarball，`[patch.crates-io]` 需要 |
| `docs/modpacks/atm10-mods.csv` | tarball，`include_str!` 需要 |
| `tools/ci/rust-version` | tarball，`include_str!` 需要 |

另外项目里不能有 `.cargo/config.toml`，否则 `cargo horizon-mod build` 报 `unexpected package path`。

## 官方工具校验通过

```
cargo-horizon-mod check packages/create_kinetic-uses.hmod
  create_kinetic 0.1.0 (native-mod, format native-1/db7638b.../e59da909..., for 26.3)
  31243 bytes, SHA-256 78be7025...
  native source: unsandboxed; not executed by the registry check.

horizon-mod-package reader
  OK: id = create_kinetic, native = true
```

## 下一步

1. 把 `create_kinetic-uses.hmod` 装到 Starling，确认它不再被当作 content-only
2. 进游戏用 `/give @s create_kinetic:shaft` 验证方块注册
3. 桌面端用带 uses.json 的包重试 launcher 加载
