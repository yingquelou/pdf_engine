# 阶段 E/F 未勾选增量的闭合证据（供 maintainer 决策）

> 规划层｜职责：把阶段 E/F 未勾选增量逐条映射到「三齐」证据与剩余项处置，
> 作为是否勾选复选框的**可复核输入**。本文件不代替 maintainer 决定，不自动
> 勾选任何增量；勾选仍按 `README.md`「完成定义（三齐）」执行。
> 事实源：`docs/matrix/`、`docs/roadmap/coverage-audit.md`、
> `docs/roadmap/standard-feature-verification.md`、各 `stages/*.md`。
> 机器校验：`pwsh -File scripts/standard_feature_verify.ps1 -Strict`（V1–V4）、
> `pwsh -File scripts/docs_check.ps1 -Strict`（C1–C8）、`cargo test --workspace`。

## 判定口径

三齐（README.md:42–50）= ①代码合入 ②有对应测试（测试名写入矩阵）③矩阵/文档同步。
验收项中的「真实 fixture」「第三方阅读器语法检查」「外部工具判签名有效」属于
**外部证据**，不是三齐的组成部分；其缺失只影响验收充分性，不改变三齐判定。

## 阶段 E（E1–E7）

| 增量 | ①代码 | ②测试 | ③矩阵/文档 | 剩余项与处置 |
|---|---|---|---|---|
| E1 导航与页面标签 | `reader/navigation/`、`builder/navigation/` | `tests/interactive/navigation*.rs` | ch07 7.7.4、ch12 12.3/12.4.2/12.7.6 | JavaScript 等其它 `/Names` 类别归后续增量；旧式 `/Dests` 不写出（设计边界）；均非 12.3/12.4.2/12.7.6 标准结构缺口 |
| E2 注解通用结构与常用类型 | `reader/annotation/`、`builder/types/annotation/` | `tests/interactive/annotation*.rs` | ch12 注解子表 | Table 169 全 26 种已建模；剩余为外观流内容生成、几何一致性、Redact 涂消应用、Screen 播放——均 §10 渲染或读取器行为（N1） |
| E3 动作 | `reader/action/`、`builder/types/action/` | `tests/interactive/action*.rs` | ch12 12.6 | 远程 `/D` 页面号解析需外部文档页面树（N5 调用方边界） |
| E4 表单 | `reader/form/`、`builder/types/form_field/` | `tests/interactive/form*.rs` | ch12 12.7.2–12.7.5 | XFA 非目标；真实 AcroForm fixture 属外部证据（N3） |
| E5 元数据与文件标识 | `reader/xmp/`、`builder/types/xmp/` | `tests/interactive/metadata.rs` | ch14 14.3.x、ch07 7.5.5 | XMP schema 语义/类型转换属调用方语义（N5） |
| E6 嵌入文件 | `reader/embedded/`、`builder/types/embedded_file.rs` | `tests/interactive/embedded.rs` | ch07 7.11 | 真实附件 fixture 属外部证据（N3） |
| E7 增量更新写出 | `writer/incremental.rs`、`writer/hybrid/` | `tests/interactive/incremental.rs` | ch07 7.5.6 | 对象流重打包/垃圾回收属设计边界（N5） |

## 阶段 F（F1–F5）

| 增量 | ①代码 | ②测试 | ③矩阵/文档 | 剩余项与处置 |
|---|---|---|---|---|
| F1 数字签名（已勾 F1.1–F1.3） | `reader/signature/`、`writer/signature/` | `tests/interactive/signature.rs` | ch12 12.8 | 外部验收已闭：`tests/fixtures/signatures/legacy.pdf`（MIT 真实 `adbe.pkcs7.detached` 签名，来源见 `PROVENANCE.md`）经本库解析 CMS + `messageDigest`↔ByteRange 绑定校验，外部 `pdfsig` 判「Signature is Valid」；密码学/信任链按 `non-goals.md` 委派后端（非目标） |
| F2 逻辑结构/Tagged PDF | `reader/structure/`、`builder/navigation/structure/` | `tests/interactive/structure*.rs`、`external_tool_validation.rs` | ch14 14.7/14.8/14.9 | 剩余为几何布局求值、表单 XObject 递归、BiDi 排序与真实 fixture——渲染语义/库边界（N1/N5）；外部 Poppler 语法检查已由 `external_tool_validation.rs` 机器化 |
| F3 预印 | `reader/opi/`、`builder/types/annotation/{printer_mark,trap_net}.rs` | `tests/interactive/opi.rs`、`annotation_printer_mark.rs`、`annotation_trap_net.rs` | ch14 prepress.md、ch12 注解子表 | 14.11 六条目全部读写；剩余仅第三方阅读器语法检查（外部证据，与 F2 同已由 external validation 部分覆盖） |
| F4 多媒体 | `reader/three_d/`、`reader/rendition.rs`、`reader/sound.rs` | `tests/interactive/three_d.rs`、`rendition.rs`、`sound.rs` | ch13 | 13.6.5 坐标系语义的 U3D 二进制载荷属非目标；音频解码属渲染 |
| F5 其他交换能力 | `writer/linearization/`、`reader/extensions/` | 线性化往返测试 | ch14 general.md、ch07 7.12 | PDF 2.0 输出非目标；线性化集成 `PdfBuilder` 属工程范围（N5） |

## 外部证据现状

- **F1 签名外部验真（2026-12-11 已闭）**：Alpine 宿主可 `apk add openssl poppler-utils qpdf`；从 MIT 许可的 `lsnepomuceno/signet-pdf` 下载真实 `adbe.pkcs7.detached` 签名样本 `legacy.pdf`（来源见 `tests/fixtures/signatures/PROVENANCE.md`）。本库读端解析 CMS + `messageDigest`↔ByteRange 绑定校验通过，外部 Poppler `pdfsig` 判「Signature is Valid」。证书链/信任/吊销仍按 `non-goals.md` 委派后端（样本自签名无信任链，属预期，不构成语法层缺口）。
- **Tagged PDF 外部语法检查（2026-12-11 已闭）**：`tests/interactive/external_tool_validation.rs` 用 `pdfinfo`/`pdftotext -raw` 校验本库写出的真实 Tagged PDF。
- **真实 AcroForm/附件 fixture**：仍为外部证据项（N3），规范不要求库内置；不影响三齐判定。

## 结论（供 maintainer 勾选时引用）

§三齐表显示 E1–E7 与 F2–F5 的代码、测试、矩阵三面均已具备；剩余项按
`standard_feature_verification.md` 的 N1–N6 分类全部落在渲染语义、调用方边界、
外部证据或非目标，不存在因「标准语法/数据模型特性未实现」而阻塞的项。
`standard_feature_verify.ps1 -Strict` PASS 4/4 证明 109 行非 ✅ 行全部有权威处置依据。
Maintainer 若认可上述处置，即可按 `README.md` 流程勾选对应复选框并同步阶段总览。
