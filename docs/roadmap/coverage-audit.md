# 非 ✅ 矩阵行覆盖审计（逐条分类）

> 规划层｜职责：把矩阵中每一条非 ✅ 的 PDF 标准特性行逐条归类，给出「已实现 / 非目标 / 待决策 / 人工验收」的权威依据，回答「剩余行是否构成语法层未实现特性」。｜禁止：改写矩阵状态、复制测试名、统计数字。

## 口径

- **数据源**：`docs/matrix/ch07..ch14/**/*.md` 与矩阵导览中的全部 🟡/⬜/❌ 行，共 109 行，与 `scripts/docs_check.ps1` C1 的「🟡93 + ⬜8 + ❌8」逐行一致（解析器镜像 C1 的 `Split-Cells`：过滤空单元格后按 8 列/7 列两种表型定位状态列）。
- **分类依据**：每行的备注/缺口列文本 + `docs/roadmap/non-goals.md` + `docs/roadmap/backlog/open-decisions.md` + 阶段 E/F 验收标准；并按条款所在章节兜底（§10/§11 的「无对应代码」归渲染语义）。
- **复核方法**：关键词归类后逐条人工复核；结论以当前源码与测试为准。所有 `REVIEW`（未能归类）行必须为 0，否则本审计不成立。
- **结论边界**：本审计是规划层证据链，不修改矩阵事实层；任何行状态变更仍以 `docs/matrix/README.md`「维护说明」的流程为准。

## 分类汇总

| 分类 | 行数 | 权威依据 |
|---|---|---|
| N1 渲染语义（第 10 章 / 第 11 章成像模型，非目标） | 63 | `docs/roadmap/non-goals.md` 第 1 条（第 10 章渲染） |
| N2 标准版本、扩展与安全策略（设计决策 / 非目标） | 21 | `docs/roadmap/non-goals.md`（PDF 2.0 / XFA / PostScript / 公钥安全 / 加密写出 / CCITT 写端编码器条目） |
| N3 第三方二进制载荷、真实 fixture 与人工验收 | 7 | `docs/roadmap/stages/e-interactive.md` / `f-special.md` 验收标准（人工验收项独立登记） |
| N4 规划层待决策（未分配条目，不阻塞验收） | 1 | `docs/roadmap/backlog/open-decisions.md`（未分配条目表） |
| N5 语法层边界（调用方提供、原值透传、规范未定义） | 15 | 矩阵行证据列的实现描述；`docs/roadmap/principles.md` 工程约定 |
| N6 读端宽容与严格性选择（不因畸形拒绝文档） | 2 | `docs/roadmap/robustness-verification.md`（宽容读端口径） |
| **合计** | **109** | 与 C1 对账一致；未归类 0 行 |

## 逐条清单

### N1 渲染语义（第 10 章 / 第 11 章成像模型，非目标）

权威依据：`docs/roadmap/non-goals.md` 第 1 条（第 10 章渲染）。

| 状态 | 矩阵文件 | 小节 |
|---|---|---|
| 🟡 | `ch07/filters.md` | 7.4.7 |
| 🟡 | `ch08/color.md` | 8.6.2–8.6.3 |
| 🟡 | `ch08/color.md` | 8.6.5 |
| 🟡 | `ch08/color.md` | 8.6.6 |
| 🟡 | `ch08/graphics-state.md` | 8.4.4 / 8.4.5 |
| 🟡 | `ch08/images.md` | 8.9.2–8.9.4 |
| 🟡 | `ch08/images.md` | 8.9.5 |
| 🟡 | `ch08/images.md` | 8.9.6 |
| 🟡 | `ch08/paths.md` | 8.5.3 |
| 🟡 | `ch08/patterns.md` | 8.7 |
| 🟡 | `ch08/xobjects.md` | 8.10.1 / 8.10.2 |
| 🟡 | `ch08/xobjects.md` | 8.10.3 |
| 🟡 | `ch09/fonts-simple.md` | 9.6.2 |
| 🟡 | `ch09/fonts-simple.md` | 9.6.3 |
| 🟡 | `ch09/fonts-simple.md` | 9.6.5 |
| 🟡 | `ch09/text-extraction.md` | 9.10 |
| 🟡 | `ch09/text-extraction.md` | 9.10.3 |
| 🟡 | `ch09/text-model.md` | 9.2 |
| ⬜ | `ch10/README.md` | 10.2 |
| ⬜ | `ch10/README.md` | 10.3 |
| 🟡 | `ch10/README.md` | 10.4 |
| 🟡 | `ch10/README.md` | 10.5 |
| ⬜ | `ch10/README.md` | 10.6 |
| ❌ | `ch11/README.md` | 11.3.1–11.3.4、11.3.6–11.3.8 |
| 🟡 | `ch11/README.md` | 11.3.5 |
| 🟡 | `ch11/README.md` | 11.6.2–11.6.3、11.6.6、8.4.5 |
| 🟡 | `ch11/README.md` | 11.6.4 |
| 🟡 | `ch11/README.md` | 11.4 / 11.6.6 |
| 🟡 | `ch11/README.md` | 11.5 / 11.6.5 |
| ❌ | `ch11/README.md` | 11.6.7 |
| ⬜ | `ch11/README.md` | 11.7.4 |
| ⬜ | `ch11/README.md` | 11.7 其余 |
| 🟡 | `ch12/annotations/README.md` | 12.5.1–12.5.6 |
| 🟡 | `ch12/annotations/markup-attachment.md` | Highlight |
| 🟡 | `ch12/annotations/markup-attachment.md` | Underline |
| 🟡 | `ch12/annotations/markup-attachment.md` | Squiggly |
| 🟡 | `ch12/annotations/markup-attachment.md` | StrikeOut |
| 🟡 | `ch12/annotations/markup-attachment.md` | Stamp |
| 🟡 | `ch12/annotations/markup-attachment.md` | Ink |
| 🟡 | `ch12/annotations/markup-attachment.md` | FileAttachment |
| 🟡 | `ch12/annotations/markup-attachment.md` | Sound |
| 🟡 | `ch12/annotations/media-form-prepress.md` | Screen |
| 🟡 | `ch12/annotations/media-form-prepress.md` | PrinterMark |
| 🟡 | `ch12/annotations/media-form-prepress.md` | Watermark |
| 🟡 | `ch12/annotations/media-form-prepress.md` | Redact |
| 🟡 | `ch12/annotations/text-geometry.md` | Text |
| 🟡 | `ch12/annotations/text-geometry.md` | Link |
| 🟡 | `ch12/annotations/text-geometry.md` | FreeText |
| 🟡 | `ch12/annotations/text-geometry.md` | Line |
| 🟡 | `ch12/annotations/text-geometry.md` | Square |
| 🟡 | `ch12/annotations/text-geometry.md` | Circle |
| 🟡 | `ch12/annotations/text-geometry.md` | Polygon |
| 🟡 | `ch12/annotations/text-geometry.md` | PolyLine |
| 🟡 | `ch12/forms.md` | 12.7.2–12.7.4 |
| 🟡 | `ch12/measurement.md` | 12.9 |
| 🟡 | `ch12/navigation.md` | 12.3 |
| 🟡 | `ch12/navigation.md` | 12.4 |
| 🟡 | `ch13/README.md` | 13.2 |
| 🟡 | `ch13/README.md` | 13.3 |
| 🟡 | `ch13/README.md` | 13.6 |
| 🟡 | `ch14/general.md` | 14.6 |
| 🟡 | `ch14/structure.md` | 14.7 |
| 🟡 | `ch14/tagged-pdf.md` | 14.8 |

### N2 标准版本、扩展与安全策略（设计决策 / 非目标）

权威依据：`docs/roadmap/non-goals.md`（PDF 2.0 / XFA / PostScript / 公钥安全 / 加密写出 / CCITT 写端编码器条目）。

| 状态 | 矩阵文件 | 小节 |
|---|---|---|
| 🟡 | `ch07/document-objects.md` | 7.11 |
| ❌ | `ch07/file-structure.md` | 7.5.2（文件头版本）/ 附录 I（PDF Versions and Compatibility，仅 1.x 兼容） |
| 🟡 | `ch07/filters.md` | 7.4.10 |
| 🟡 | `ch07/security.md` | 7.6.2 |
| ❌ | `ch07/security.md` | 7.6.3（扩展） |
| ❌ | `ch07/security.md` | 7.6.4 |
| ❌ | `ch08/xobjects.md` | 8.8.2 |
| ⬜ | `ch08/xobjects.md` | 8.10.4 |
| 🟡 | `ch09/fonts-program.md` | 9.9 |
| 🟡 | `ch09/fonts-simple.md` | 9.6.2.3 |
| 🟡 | `ch09/fonts-simple.md` | 9.6.4 |
| ❌ | `ch09/fonts-simple.md` | 9.6.4（扩展） |
| 🟡 | `ch09/text-model.md` | 9.6–9.9 |
| 🟡 | `ch12/annotations/markup-attachment.md` | Caret |
| ⬜ | `ch12/annotations/media-form-prepress.md` | RichMedia |
| ⬜ | `ch12/annotations/media-form-prepress.md` | Projection |
| 🟡 | `ch12/forms.md` | 12.7.5 |
| 🟡 | `ch12/forms.md` | 12.7.7 |
| ❌ | `ch12/forms.md` | 12.7.8 |
| 🟡 | `ch12/measurement.md` | 12.10 |
| 🟡 | `ch14/general.md` | 14.2 |

### N3 第三方二进制载荷、真实 fixture 与人工验收

权威依据：`docs/roadmap/stages/e-interactive.md` / `f-special.md` 验收标准（人工验收项独立登记）。

| 状态 | 矩阵文件 | 小节 |
|---|---|---|
| 🟡 | `ch07/filters.md` | 7.4.9 |
| 🟡 | `ch09/fonts-cid.md` | 9.7.6 |
| 🟡 | `ch12/annotations/media-form-prepress.md` | TrapNet |
| 🟡 | `ch12/signatures.md` | 12.8 |
| 🟡 | `ch13/README.md` | 13.5 |
| 🟡 | `ch14/accessibility.md` | 14.9 |
| 🟡 | `ch14/general.md` | 14.3.1–14.3.2 |

### N4 规划层待决策（未分配条目，不阻塞验收）

权威依据：`docs/roadmap/backlog/open-decisions.md`（未分配条目表）。

| 状态 | 矩阵文件 | 小节 |
|---|---|---|
| 🟡 | `ch07/document-objects.md` | 7.7.4 |

### N5 语法层边界（调用方提供、原值透传、规范未定义）

权威依据：矩阵行证据列的实现描述；`docs/roadmap/principles.md` 工程约定。

| 状态 | 矩阵文件 | 小节 |
|---|---|---|
| 🟡 | `ch07/document-objects.md` | 7.7.3 |
| 🟡 | `ch07/document-objects.md` | 7.8 |
| 🟡 | `ch07/file-structure.md` | 7.5.6 |
| 🟡 | `ch07/file-structure.md` | 7.5.8.4 |
| 🟡 | `ch07/file-structure.md` | 附录 F |
| 🟡 | `ch07/filters.md` | 7.4.1 |
| 🟡 | `ch07/filters.md` | 7.4.6 |
| 🟡 | `ch07/filters.md` | 7.4.8 |
| 🟡 | `ch08/images.md` | 8.9.7 |
| 🟡 | `ch08/xobjects.md` | 8.8 |
| 🟡 | `ch09/fonts-cid.md` | 9.7.5 |
| 🟡 | `ch12/annotations/markup-attachment.md` | Popup |
| 🟡 | `ch12/annotations/media-form-prepress.md` | Widget |
| 🟡 | `ch12/annotations/media-form-prepress.md` | 3D |
| 🟡 | `ch12/navigation.md` | 12.7.6 |

### N6 读端宽容与严格性选择（不因畸形拒绝文档）

权威依据：`docs/roadmap/robustness-verification.md`（宽容读端口径）。

| 状态 | 矩阵文件 | 小节 |
|---|---|---|
| 🟡 | `ch08/images.md` | 8.9.5.4 |
| 🟡 | `ch09/fonts-cid.md` | 9.7.4 |

## 本轮复核中闭合的缺口

- **Caret 注解符号键名（12.5.6.11 Table 180）**：矩阵 Caret 行原登记「实现偏差（代码待修）：读写端用 `Symbol`，规范键名为 `/Sy`」。已改为读 `/Sy` 优先、`/Symbol` 兼容回退，写端改发 `/Sy`，扩充往返测试；该行仍为 🟡 仅因写端 `/RD` 仅 FreeText 通道可写（语法层边界）。
- **Halftone Type 5（10.5.5.6 Table 134）**：原 `3..=5` 并入 Unmodeled，已按标准建模类型 5 多色料字典并写回矩阵 10.5 行。
- **类型化 Page 模型（7.7.3 Table 30）**：原注「完整属性继承 API 与类型化 Page 模型仍缺」，已落地 `Document::page` 并写回矩阵 7.7.3 行。

## 重点行的直接核验（源码 + ISO 全文）

下列行未只依赖关键词分类，而是逐条对照 `docs/PDF32000_2008.pdf`（`pdftotext -raw` 抽取）与当前源码核验：

| 矩阵行 | 核验结论 | 证据 |
|---|---|---|
| 12.5.6.11 Caret | `/Sy` 是 Table 180 规范键（值 `P`/`None`）；`/Symbol` 属 PDF 2.0 改名。已修读写键名并补测试 | `reader/annotation/subtype/mod.rs`、`builder/assemble/annotation/dict.rs`；测试 `caret_annotation_reads_symbol_and_absent_entries_stay_none` |
| 10.5 Halftones | Table 129 的 PDF 类型为 1/5/6/10/16；类型 3/4 是 PostScript 专有。类型 5（Table 134）已建模；阈值求值属渲染 | `reader/graphics_state/halftone/mod.rs`、`builder/types/halftone.rs` |
| 7.7.3 页面树 | 公开类型化页面模型已落地；写端页面树仍由 `assemble_document` 生成，属设计边界 | `reader/page_model.rs::Document::page`；测试 `typed_page_model_roundtrips_through_parser` |
| 12.3.4 缩略图 | 12.3.4「其余 Table 89 条目应忽略」已实现（剥掉无意义条目）；E1 阶段旧注为过期描述 | `reader/thumbnail.rs::thumbnail_image_value`；测试 `thumbnail_images_are_limited_to_gray_rgb_and_indexed` |
| 8.6.6 DeviceN | NChannel 是属性字典 `Subtype`（已建模），不是独立色彩空间族；把 `/NChannel` 当族名拒绝是正确行为 | `reader/color_space/parse.rs:52`、`reader/color_space/model.rs::DeviceNAttributeSubtype` |
| 13.6.5 3D 坐标系 | PDF 字典层可落地部分（12 数 4×4 矩阵、逆、复合）已实现；`aw` 矩阵在 U3D 二进制载荷中，属非目标 | `reader/three_d/view.rs::ThreeDMatrix`；测试 `three_d_matrix_maps_points_per_13_6_5` |
| 14.10 Web Capture / 7.12 Extensions | 矩阵均为 ✅，F5 阶段「剩 Web Capture」注为过期 | `docs/matrix/ch14/general.md`、`ch07/document-objects.md` |
| 附录 F 线性化 | 读端按普通路径可读、写端独立入口已具备六张 hint 表与布局；集成 `PdfBuilder` 属工程范围 | `writer/linearization/file.rs::write_linearized`、集成 `written_linearized_file_is_detected_by_reader` |

## 仍属人工验收/渲染的残余项（不构成语法层缺口）

- 阶段 E/F 的「外部工具判签名有效」「真实签名/AcroForm/Tagged PDF/附件 fixture」「第三方阅读器语法检查」按 `docs/roadmap/stages/e-interactive.md` 与 `f-special.md` 验收标准为人工验收项，独立登记、不替代结构断言。
- 第 10 章颜色转换、扫描转换、半调求值等由 `non-goals.md` 第 1 条明确排除。
- 线性化接入 `PdfBuilder` 常规输出路径（附录 F）：独立入口 `write_linearized` 已具备六张 hint 表与布局写端；集成属 `open-decisions.md` 待决策/工程范围项，不改变线性化文件按普通路径可读的事实。

## 阶段 E/F 剩余缺口逐项处置

依据 `docs/roadmap/stages/e-interactive.md` 与 `f-special.md` 的「剩余缺口」原文，逐项给出处置口径：

| 增量 | 缺口原文要点 | 处置 |
|---|---|---|
| E1 | 缩略图读端未按 12.3.4 忽略无关条目 | 已实现（`reader/thumbnail.rs::thumbnail_image_value`），阶段注过期 |
| E1 | 自动换页行为、演示状态不建模 | 渲染/交互运行时，非目标 |
| E2 | 外观流内容生成、标记外观（高亮 BM/波浪流）不建模 | 渲染语义，非目标 |
| E2 | 几何一致性不校验、reply 链状态流转不建模 | 读端宽容/严格性选择（N6） |
| E3 | `/D` 远程目标页面号解析未做 | 远程文档无页面树，无法解析，非目标 |
| E4 | XFA 未实现 | 设计决策不实现（non-goals） |
| E4 | 无真实 AcroForm fixture | 人工验收，独立登记 |
| E5 | XMP schema 语义与类型转换、xpacket 包装 | 调用方负责的语义边界（N5） |
| E6 | `/RF` 只读不写 | 已实现写端（`builder/types/embedded_file.rs::with_related_file`），阶段注过期 |
| E6 | Sound/Screen/Movie 与 Launch/GoToR 的 Filespec 未联动 | 调用方显式关联（N5） |
| E7 | 对象流重打包/历史垃圾回收/无源字节增量 | 设计边界（N5） |
| F1 | 无真实签名 fixture、外部工具判签名有效 | 人工验收，独立登记 |
| F2 | 结构树严格性（跨页声称/OC 不可见/写端可见注解须声称预检） | 严格性选择（N6）；结构树类型化读写已落地 |
| F3 | 第三方阅读器语法检查 | 人工验收，独立登记 |
| F4 | 13.6.5 坐标系、`aw` 矩阵在 U3D 载荷 | PDF 字典层已实现，二进制载荷非目标 |
| F5 | 剩 Web Capture、线性化输出与 hint 流、PDF 2.0 差异 | Web Capture 矩阵 ✅、线性化独立入口已落地、PDF 2.0 输出非目标；阶段注过期 |

> 结论：E/F 的「剩余缺口」中三条为过期注记（E1 缩略图、E6 `/RF`、F5 Web Capture），其余均落在人工验收、渲染语义、设计边界或严格性选择，不构成 ISO 32000-1 语法层未实现特性。

## 第二轮逐条语义复核（本轮补充）

对 109 行缺口文本逐条通读（非关键词分类），并对疑似语法层条目对照 `docs/PDF32000_2008.pdf` 与源码核验。结果：

- **新发现并闭合**：着色图案字典 `/ExtGState`（§8.7.4.2 Table 76、§11.6.7）。原 11.6.7 注称 `/ExtGState` 与 `/Background` 均不建模；实测 `/Background` 早已由 `ShadingOptions` 建模，`/ExtGState` 为真实缺口。读写两侧已补齐并补往返测试（见 changelog 2026-12-07）。
- **已闭合的旧注（非新缺口）**：`/RF` 写端（E6）、12.3.4 缩略图忽略无关条目（E1）、Web Capture（F5）、Polygon/PolyLine `/Measure`、注解 `/NM`/`/DS` 语言转义——均已在代码中实现，阶段/矩阵注记过期，已就地更正。
- **核验为非目标或边界**：`/EF` 嵌套/数组载体（规范 Table 44 明示每值应为单一嵌入流，写端单流是合规行为）；`/Stm` 仅 Form XObject（Table 324 允许任意内容流，但标准示例与 appearances 场景均走 Form/外观流，当前为设计边界）；11.6.7 隐式透明组与逐 tile 合成（渲染语义）；其余 63 行中除上述两条均为外观流生成、几何一致性校验、求值/播放语义或人工验收。

> 第二轮结论：通读未发现新的未实现 ISO 32000-1 语法层特性；此前被归类的「渲染语义」行中，唯一真实的语法层缺口是 `/ExtGState`，现已闭合。
