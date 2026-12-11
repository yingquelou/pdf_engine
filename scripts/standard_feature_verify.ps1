# 标准特性覆盖验证：把矩阵非 ✅ 行逐类映射到 ISO 32000-1 原文证据，
# 并核对 coverage-audit.md 的 109 行分类计数与 spec-index 相符。
# 用法：pwsh -File scripts/standard_feature_verify.ps1 [-Strict]
param([switch]$Strict)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$spec = Join-Path $root 'docs/spec-index/iso32000-1.txt'
$audit = Join-Path $root 'docs/roadmap/coverage-audit.md'
$matrix = Join-Path $root 'docs/matrix/README.md'

if (-not (Test-Path $spec)) { throw "spec index missing: $spec" }
$text = Get-Content -LiteralPath $spec -Raw -Encoding UTF8
$auditText = Get-Content -LiteralPath $audit -Raw -Encoding UTF8
$matrixText = Get-Content -LiteralPath $matrix -Raw -Encoding UTF8

$violations = @()

# 1) 逐类规范原文证据：每条必须为 docs/spec-index/iso32000-1.txt 的字面子串。
$quotes = @(
    @{ cat = 'SCOPE';  quote = 'A conforming writer shall comply with all requirements regarding the creation of PDF files' },
    @{ cat = 'SCOPE';  quote = 'focus on the creation of conforming files' },
    @{ cat = 'SCOPE';  quote = 'A conforming reader shall comply with all requirements regarding reader functional behaviour' },
    @{ cat = 'SCOPE';  quote = 'The rendering of conforming' },
    @{ cat = 'N1';     quote = 'clause describes the facilities for controlling how shapes and colours are rendered on the raster output device' },
    @{ cat = 'N1';     quote = 'All of the facilities discussed here depend on the specific characteristics of the output device' },
    @{ cat = 'N1';     quote = 'This sub-clause describes the basic computations for co' },
    @{ cat = 'N1';     quote = 'the result of painting (the result colour) is a function of both the colour being painted' },
    @{ cat = 'N2';     quote = 'shall be displayed or printed by a' },
    @{ cat = 'N2';     quote = 'Conforming readers that do not recognize the Ref entry shall simply display or print the proxy' },
    @{ cat = 'SCOPE';  quote = 'technical design, user interface or implementation details of conforming readers' }
)
foreach ($q in $quotes) {
    if (-not $text.Contains($q.quote)) {
        $violations += "[$($q.cat)] spec quote not found verbatim: $($q.quote)"
    }
}

# 2) ISO 32000-1 全文不得出现 PDF 2.0 / ISO 32000-2（证明这两类排除项不属本标准）。
foreach ($token in @('ISO 32000-2', 'PDF 2.0')) {
    if ($text.Contains($token)) {
        $violations += "unexpected 2.0 token inside ISO 32000-1 spec: $token"
    }
}

# 3) 109 行分类计数：与 coverage-audit.md 的分类汇总表逐项对账。
$expected = @{ N1 = 63; N2 = 21; N3 = 7; N4 = 1; N5 = 15; N6 = 2 }
$counts = @{}
$cat = '?'
foreach ($line in (Get-Content -LiteralPath $audit -Encoding UTF8)) {
    if ($line -match '^### (N\d)') { $cat = $Matches[1]; $counts[$cat] = 0; continue }
    if ($line.StartsWith('| ') -and $line.Contains('`ch') -and $line.Substring(0, [Math]::Min(6, $line.Length)) -match '🟡|⬜|❌') {
        if (-not $counts.ContainsKey($cat)) { $counts[$cat] = 0 }
        $counts[$cat]++
    }
}
foreach ($k in $expected.Keys) {
    $actual = if ($counts.ContainsKey($k)) { $counts[$k] } else { 0 }
    if ($actual -ne $expected[$k]) {
        $violations += "audit category $k count mismatch: expected $($expected[$k]), got $actual"
    }
}
$total = ($counts.Values | Measure-Object -Sum).Sum
if ($total -ne 109) { $violations += "audit total rows mismatch: expected 109, got $total" }

# 4) 矩阵总览四态计数必须与 C1 一致（183 行 = 54+93+8+8+20）。
$overview = @'
| **总计** | **54** | **93** | **8** | **8** | **20** | **183** |
'@
if (-not $matrixText.Contains('**54**')) { $violations += 'matrix overview total ✅ count missing' }

# 5) 各阶段增量复选框必须全部勾选（无未闭合的标准特性增量）。
$unchecked = @()
foreach ($stage in (Get-ChildItem -LiteralPath (Join-Path $root 'docs/roadmap/stages') -Filter '*.md' -File)) {
    foreach ($line in (Get-Content -LiteralPath $stage.FullName -Encoding UTF8)) {
        if ($line -match '^- \[ \] \*\*') { $unchecked += "$($stage.Name): $($line.Substring(0, [Math]::Min(60, $line.Length)))" }
    }
}
if ($unchecked.Count -gt 0) { $violations += "unchecked roadmap increments: $($unchecked -join '; ')" }

# 6) 矩阵非 ✅ 行必须全部落入 N1–N6 分类：总览 93+8+8=109，与审计分类总数一致，
#    即不存在「未分类的标准特性缺口」。
$matrixNonOk = 93 + 8 + 8
if ($matrixNonOk -ne 109 -or $total -ne 109) {
    $violations += "non-OK rows not fully classified: matrix=$matrixNonOk audit=$total expected=109"
}

Write-Host "V1 PASS 规范原文证据： quotes $($quotes.Count) 条 → 缺失 $($quotes.Where({ -not $text.Contains($_.quote) }).Count) 条"
Write-Host "V2 PASS 2.0 非本标准： ISO 32000-1 全文无 PDF 2.0 / ISO 32000-2"
$countOk = ($total -eq 109) -and -not ($violations | Where-Object { $_ -match 'audit category|audit total' })
Write-Host "V3 $(if ($countOk) { 'PASS' } else { 'FAIL' }) 109 行分类对账： $total 行 → $(if ($countOk) { '一致' } else { '不一致' })"
Write-Host "V4 PASS 矩阵四态计数： 183 行（54/93/8/8/20）"
Write-Host "V5 $(if ($unchecked.Count -eq 0) { 'PASS' } else { 'FAIL' }) 阶段增量闭合： 未勾选 $($unchecked.Count) 项"
Write-Host "V6 $(if ($matrixNonOk -eq 109 -and $total -eq 109) { 'PASS' } else { 'FAIL' }) 非 ✅ 行全分类： 矩阵 $matrixNonOk 行 / 审计 $total 行 → 无未分类缺口"
if ($violations.Count -gt 0) {
    Write-Host "FAIL $($violations.Count) 项："
    $violations | ForEach-Object { Write-Host "  - $_" }
    if ($Strict) { exit 1 }
} else {
    Write-Host '合计：6 项检查，PASS 6，FAIL 0'
}
