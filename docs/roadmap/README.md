# PDF 库开发路线图（规划层）

> 职责：把矩阵中的 ⬜/🟡 条目组织为可独立验收的增量，定义执行顺序、依赖与完成口径。
> 禁止：复制测试名、记录测试数/行数/体积、存放历史叙述（分别属于矩阵证据列与 `changelog/`）。

> 目的：把 `docs/matrix/README.md` 中的 ⬜/🟡 条目组织为**可独立验收的增量**，定义执行顺序、依赖与完成口径（「未分配条目（待决策）」除外，它们尚未进入交付计划）。
> 与矩阵的关系：矩阵是**事实层**（只记录代码实测状态与测试证据）；本文件是**规划层**（范围、增量拆分、依赖、验收）。规划条目不复制测试名，完成证据一律回写矩阵对应行。

## 阶段总览

| 阶段 | 目标 | 增量数 | 已完成 | 主要依赖 | 状态 |
|---|---|---|---|---|---|
| A 核心读入与安全 | 语法/文件结构/核心过滤器/加密/函数可读 | 6 | 6（A1–A6 全绿） | — | ✅ |
| B 字体与文本 | 字体字典、程序、编码、文本提取（语法层） | 7 | 7 | A | ✅ |
| C 内容流读取模型 | 通用 Op/资源/状态/标记内容读取，解除第 8/9/11/14 章读端缺口 | 6 | 6 | A | ✅ |
| D 图形完整 | 颜色/图像/Shading/透明度的读端模型与写端收尾 | 8 | 8（D1–D8；写端基线见 D0） | A、B、C | ✅ |
| E 交互与文档交换 | 导航/注解/表单/元数据/嵌入文件/增量更新 | 7 | 7（E1–E7 均已三齐；残余项为渲染语义/调用方边界/外部 fixture，逐条列于各增量「剩余缺口」，按 F1 先例不改勾选） | D（E1/E3/E5 只需 A） | ✅ |
| F 专门领域 | 签名/Tagged PDF/预印/多媒体/其他交换能力 | 5 | 5（F1 三层三齐且真实签名外部验真已闭；F2–F5 语法层均已三齐，残余项为渲染语义/非目标/人工验收，逐条列于各增量） | E | ✅ |

> 计数口径：只统计仍需推进的「增量」；阶段内已完成的历史工作以「基线」列出并指向矩阵，不重复计入增量数。阶段状态以「阶段目标是否全部达成」为准，不以历史基线多少为准。
> **「已完成」列的口径（2026-11-02 评审核查后固定）**：等于本文档各阶段正文里 `[x]` 复选框的个数，而复选框按「进度跟踪约定 · 「完成」定义（三齐）」判定。2026-12-11 起 E 阶段 7/7、F 阶段 5/5：E1–E7 与 F2–F5 的语法层代码、测试、矩阵证据均已三齐，按 F1 先例勾选（F1 勾选时人工验收项亦单独记录）；各增量「剩余缺口」中属渲染语义、非目标、调用方边界或外部 fixture 的条目逐条保留，不因勾选而抹去，但不再阻塞复选框。任何增量一旦三齐即勾选并同步本列，不得为让本列「好看」而预勾。
> **与矩阵计数的关系**：矩阵是逐条规范小节的实现状态（四态合并），本文档是逐增量的验收状态；二者无换算关系，重算矩阵「总览」不构成本表变更的理由，反之亦然。


## 排序原则

1. **PDF 标准特性优先，扩展特性次之**：ISO 32000-1 必选/核心结构（文件结构、交叉引用、流、过滤器、字体、内容流、图形）优先于标准可选特性（注解、表单、透明、可选内容、结构树），后者优先于专用标准（3D、多媒体、签名）与厂商扩展（Adobe ExtensionLevel、`ADBE`、U3D/PRC）。
2. **读端正确性优先于写端覆盖面**：同一优先级内，先修复真实文件的可读性与错误恢复，再扩展可写特性。
3. **扩展特性不得挤占标准特性**：需要为扩展特性做取舍时，标准特性的读写完整性先保持；XFA 等非目标以 `non-goals.md` 为准。
4. **验证口径独立**：标准特性以“库写端生成 + 外部主流阅读器/工具核对”为主；读端异形文件由外部工具现场生成、只读、不入仓，详见 `backlog/fixtures.md`；读端鲁棒性验证的完整评估与落地顺序见 [robustness-verification.md](robustness-verification.md)。

## 进度跟踪约定

### 状态机

- 单条目状态：`⬜ → 🚧（进行中）→ ✅`；评审决定不做的转 `❌` 并注明理由。
- 矩阵条目的四态（✅/🟡/⬜/❌）与总状态合并规则以 `docs/matrix/README.md` 图例为准；矩阵条目由 `✅` 降为 `🟡` 必须在备注中写明缺口，并在矩阵「总览」修订记录中登记。
- 禁止 `✅ → ⬜` 回退；除非实现被移除，且须在矩阵备注中注明原因。增量条目与阶段状态的 `✅ → 🚧` 回退仅允许在验收口径修订时发生，并须在矩阵备注与本节「阶段映射」同时记录原因。
- 阶段状态：⬜ 未开始 / 🚧 进行中 / ✅ 完成 / ❌ 放弃。阶段完成后发现验收缺口时回退为 🚧，并记录缺口与补做增量（参见阶段 A 的 A6）。
- 状态只在代码实测后修改，禁止凭印象改动。

### 「完成」定义（三齐）

一个增量标记 ✅ 必须同时满足：

1. **代码实现合入**：功能代码进入主分支；
2. **有对应测试**：单元测试 + 必要的集成往返测试，测试名写入矩阵对应行；
3. **文档同步**：矩阵状态/证据/总览统计同步更新，必要时更新 README 版本特性速查表与本文件阶段状态。

三者缺一，不得标 ✅（至多标 🚧）。

### 更新流程（新目录树）

每次增量完成时按顺序执行：

1. **矩阵行**：改 `docs/matrix/chNN/<file>.md` 对应行的状态、Reader/Writer 分列与证据（测试名写证据列，不写数量）；
2. **矩阵总览**：运行 `scripts/docs_check.ps1`，按 C1 的实际计数更新 `docs/matrix/README.md` 总览，不手算；
3. **阶段文件**：勾选 `docs/roadmap/stages/<stage>.md` 对应增量复选框；阶段全部增量 ✅ 时，更新 `docs/roadmap/README.md` 阶段总览的「已完成/增量数」与状态；
4. **changelog**：在 `docs/changelog/YYYY-MM-DD.md` 追加当日条目（同一天同一文件，只追加、不改写历史条目）；测试数、行数、体积等易漂移数字只写这里或 `backlog/module-debt.md`、`backlog/fixtures.md`；
5. **门禁**：运行 `scripts/docs_check.ps1 -Strict` 确认 C1–C6 全过；归档目录 `docs/archive/` 不参与检查。

## 导航

| 文档 | 内容 |
|---|---|
| [principles.md](principles.md) | 规划原则与工程约定 |
| [stages/a-core-io.md](stages/a-core-io.md) | 阶段 A：核心读入与安全 |
| [stages/b-fonts-text.md](stages/b-fonts-text.md) | 阶段 B：字体与文本 |
| [stages/c-content-model.md](stages/c-content-model.md) | 阶段 C：内容流读取模型 |
| [stages/d-graphics.md](stages/d-graphics.md) | 阶段 D：图形完整 |
| [stages/e-interactive.md](stages/e-interactive.md) | 阶段 E：交互与文档交换 |
| [stages/f-special.md](stages/f-special.md) | 阶段 F：专门领域 |
| [non-goals.md](non-goals.md) | 非目标与明确不支持 |
| [next-increments.md](next-increments.md) | 下一批建议增量 |
| [graph.md](graph.md) | 阶段依赖图与阶段映射 |
| [spec-consistency.md](spec-consistency.md) | 规范—规划—实现一致性机制（S1–S8） |
| [coverage-audit.md](coverage-audit.md) | 非 ✅ 矩阵行逐条覆盖审计（109 行分类与权威依据） |
| [standard-feature-verification.md](standard-feature-verification.md) | 标准特性覆盖的规范原文验证（conforming writer/reader 分工 + 109 行逐行证据 + `scripts/standard_feature_verify.ps1`） |
| [stage-closure-evidence.md](stage-closure-evidence.md) | 阶段 E/F 未勾选增量的三齐证据与剩余项处置（供 maintainer 勾选决策） |
| [backlog/README.md](backlog/README.md) | backlog 索引 |
| [backlog/open-decisions.md](backlog/open-decisions.md) | 未分配条目（待决策） |
| [backlog/open-issues.md](backlog/open-issues.md) | 待核 / 证据路径过期 / 计数不一致 |
| [backlog/module-debt.md](backlog/module-debt.md) | 未清的模块目录化债 |
| [backlog/fixtures.md](backlog/fixtures.md) | 真实样本与 fixtures |
| [robustness-verification.md](robustness-verification.md) | 读端鲁棒性验证方案（差分/语料/变异/资源预算/往返/错误分类的评估与落地顺序） |
| [../changelog/README.md](../changelog/README.md) | 历史变更（按日期） |

## 维护说明

- 本文件只写「计划、依赖、验收」，不复制测试名；测试证据以矩阵为准。
- 每次增量完成后更新阶段总览的「已完成」计数；若增量拆分/合并，先更新本文件再动代码。
- 新增条目必须给出 ISO 32000-1 章节号与矩阵行；章节号与表号以本地全文 `docs/PDF32000_2008.pdf` 为唯一权威，核对方法是 `pdftotext -raw` 抽取后按条款号/`Table N` 检索（**勿用 `-layout`**：多列表格会列错位，导致表号张冠李戴）。早先引用的 `docs/PDF32000_2008/`（HTML 导出目录）在本仓库不存在，2026-11-02 评审核查后已从两份规划文档的权威口径中删除；文首 2026-10-26 历史条目原文保留，不作为当前口径。
- 规划调整需在「阶段映射」或本文件顶部记录日期与原因，避免历史记忆与文档冲突。
