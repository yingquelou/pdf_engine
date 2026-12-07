# 第 8 章 · 路径构造与绘制（8.5）
> 事实层｜职责：路径构造/绘制/裁剪操作符。｜禁止：排期、阶段归属、测试计数、历史叙述。

| 章节 | 特性 | 引入版本 | 状态 | Reader | Writer | 优先级 | 证据/备注 |
|---|---|---|---|---|---|---|---|
| 8.5.1 | 本节范围说明（路径对象与绘制操作符的总体模型） | — | — | — | — | — | 登记说明：本行为评审补登（原矩阵未登记该条款），状态按现有代码实测给出：8.5.1 只给出「构造→求交→绘制」三段式模型，无独立数据结构；落地见 8.5.2（构造）、8.5.3（求交/剪裁）、8.5.4（绘制）与 8.4（图形状态）各行。本库不做光栅化，故不实现填充算法本身 |
| 8.5.2 | 路径构造操作符 `m l c v y h re` | 1.0 | ✅ | ✅ | ✅ | P0 | content/ 7 个变体；测试 `path_construction_all_kinds`（含 `re` 序列化断言）、`parse_path_construction_operators`（含 `re` 解析断言）。读端状态机（2026-12-06）在 `reader/content/state/path.rs` 以 `PathSegment`/`PathPoint` 枚举与结构（`MoveTo`/`LineTo`/`CurveTo`/`CurveToInitial`/`CurveToFinal`/`Close`/`Rectangle` 变体）累积子路径，构造时按当前 CTM 变换点；测试 `current_path_accumulates_segments_and_ctm_transforms`、`rectangle_and_painting_clear_current_path`。渲染语义（路径填充/扫描转换）属第 10 章非目标 |
| 8.5.3 | 路径绘制操作符 `S s f F f* B B* b b* n` | 1.0 | 🟡 | 🟡 | ✅ | P0 | content/ 10 个变体；测试 `path_painting_variants`（全量覆盖）、`parse_path_painting_operators`。读端状态机（2026-12-06）在绘制操作符或 `n` 之后清空当前路径（`rectangle_and_painting_clear_current_path`），但填充规则的实际应用（扫描转换、描边/填充几何）属第 10 章渲染语义、非目标 |
| 8.5.4 | 裁剪路径操作符 `W W*` | 1.0 | ✅ | ✅ | ✅ | P0 | content/ `Op::Clip`/`ClipEvenOdd`；测试 `clipping_variants`。读端状态机（2026-12-06）以 `ClipPath{path,even_odd}` 按声明顺序记录裁剪路径（交集语义由上层解释，不计算交集几何），绘制后保留；测试 `clip_paths_accumulate_with_paint_rule`。裁剪的实际合成属渲染非目标 |
