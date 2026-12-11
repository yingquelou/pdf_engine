# 真实签名 fixture 来源与许可

`legacy.pdf`、`tagged.pdf`、`six-signatures.pdf` 来自
[lsnepomuceno/signet-pdf](https://github.com/lsnepomuceno/signet-pdf)
的 `samples/` 目录（MIT License，仓库 metadata `spdx_id: MIT`），
下载于 2026-12-11。`README.md` 是上游样本说明原文。

这些样本用上游提交的自签名测试证书签署（`CN=Test Certificate`，
自签名、无信任链）。外部工具 `pdfsig` 判定：

- `legacy.pdf`：`Signature is Valid`，`adbe.pkcs7.detached`，SHA-256，
  ByteRange 覆盖整个文件；证书因自签名而 `issuer isn't Trusted`（预期）。

`tests/interactive/signature.rs::real_signed_pdf_passes_external_signature_validation`
用本库读端解析该真实签名（签名字典、CMS SignedData、
`messageDigest` ↔ ByteRange 摘要绑定），并在 `pdfsig` 可用时交叉核对
「Signature is Valid」。信任链/吊销/时间戳判定按 `non-goals.md` 委派后端，
不在本库范围；样本的自签名证书只用于验证结构完整性与摘要绑定。
