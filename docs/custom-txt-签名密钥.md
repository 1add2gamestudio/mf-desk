# custom.txt 签名密钥

> 对应代码：`src/common.rs` 中的 `CUSTOM_CLIENT_SIGN_PK`（当前为空字符串，**占位，不是有效密钥**）。
> 对应函数：`read_custom_client`，它用这个公钥校验 `custom.txt`。

## 1. 现状

- 原 RustDesk 的官方签名公钥已从代码中删除。不能继续用它，否则官方签发的配置文件会被我们的客户端接受。
- `CUSTOM_CLIENT_SIGN_PK` 为空时，`get_rs_pk` 返回 `None`，`read_custom_client` 直接拒绝读取（只记一条错误日志）。也就是说，**未配置密钥前，custom.txt 不生效**，这是安全的默认值。
- 仓库里**没有**提交任何私钥。

## 2. 方案选择

采用**代码常量 + 人工填入**，不做构建期注入。理由：

- 公钥本身不是机密，直接进源码即可，便于审查。
- 构建期注入需要改 CI（W0 的 workflow），而且当前构建参数里的 `PROD_RENDEZVOUS_SERVER` 注入已经失效（见 M0 报告 §6），再加一条注入路径容易出错。
- 轮换时只需改一个常量，发一个新版本。

如果以后要区分内部构建和对外构建，再改成构建期注入。

## 3. 生成方法

在一台**离线、可信**的机器上操作，私钥不要离开这台机器，也不要进 Git、聊天记录或 CI 日志。

### 3.1 生成密钥对（ed25519）

客户端用 libsodium 的 `crypto_sign`（附带签名模式，即 `sign::verify` 对应的格式）。下面用 PyNaCl，它的 `SigningKey.sign()` 输出与之相同的格式。

```bash
python3 -m venv /secure/location/custom-sign-venv
/secure/location/custom-sign-venv/bin/pip install pynacl
/secure/location/custom-sign-venv/bin/python - <<'PY'
import base64
from nacl.signing import SigningKey
sk = SigningKey.generate()
print("PRIVATE (keep offline):", base64.b64encode(bytes(sk)).decode())
print("PUBLIC  (goes into code):", base64.b64encode(bytes(sk.verify_key)).decode())
PY
```

- 私钥是 32 字节 seed（PyNaCl 的 `SigningKey` 输出），**只存放在密码管理器或离线介质中**。
- 公钥是 32 字节，base64 后 44 个字符，填入 `CUSTOM_CLIENT_SIGN_PK`。

### 3.2 签名一份配置

配置内容是一个 JSON 对象，客户端读取的键见 `read_custom_client`（如 `app-name`、`default-settings`、`override-settings` 等）。

```bash
cat > /secure/location/custom.json <<'JSON'
{"app-name": "ManfenDesk", "default-settings": {}}
JSON
/secure/location/custom-sign-venv/bin/python - <<'PY'
import base64
from nacl.signing import SigningKey
sk = SigningKey(base64.b64decode("<PRIVATE_SEED_BASE64>"))  # 只在离线机器上执行
data = open("/secure/location/custom.json", "rb").read()
# SignedMessage 的字节形式就是 签名||原文，与 libsodium crypto_sign 附带模式一致
signed = bytes(sk.sign(data))
open("/secure/location/custom.txt", "w").write(base64.b64encode(signed).decode())
PY
```


`custom.txt` 的内容是 **标准 base64（带填充）** 的 `签名||原文`。客户端先 `decode64`（标准 base64），再 `sign::verify`。

> 上面的 Python 只是一种写法。签名之后，必须在一次实际运行中验证：用一台带新公钥的测试构建读取该文件，日志里不能出现 `Failed to dec custom client config`。

### 3.3 验证

1. 把新公钥填入 `CUSTOM_CLIENT_SIGN_PK`，本地构建。
2. 把 `custom.txt` 放到客户端的读取位置（`read_custom_client` 的调用入口）。
3. 确认 `app-name` 生效，并且改掉一个字节后读取失败。

## 4. 保管与轮换

- 私钥至少保存两份（密码管理器与离线介质），并记录在 `docs/` 之外的保管清单中，清单里只写“在谁手里”，不写密钥内容。
- 轮换：生成新密钥对，替换常量，发新版本；旧 `custom.txt` 在新版本上失效，需要重新签名。
- 私钥泄露：立即停止使用该密钥，换新密钥并发布新版本。

## 5. 与其他密钥的区别

| 密钥 | 用途 | 位置 |
|---|---|---|
| hbbs 密钥对（`id_ed25519`） | 服务端签名 `(id, pk)`，四台节点共用 | 服务器，`RS_PUB_KEY` 填公钥 |
| custom.txt 签名密钥 | 签 `custom.txt` | 离线；公钥在 `CUSTOM_CLIENT_SIGN_PK` |

两者不能混用。
