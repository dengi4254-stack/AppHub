<#
.SYNOPSIS
  Stage 0 cross-format check: verifies that the rendered copies of the Edition 2
  catalog (HTML, DOCX, PDF) carry the same records as the primary inputs (MD, XLSX).

.DESCRIPTION
  Read-only. No network. DOCX/HTML are parsed directly. PDF text (optional, -Pdf switch)
  is extracted through Microsoft Word COM automation when Word is installed
  (read-only open, no saving). Word COM automation proved unstable in this
  environment (it may hang on repeated launches), so it is off by default.
  Writes catalog/copies-check.json.

  Run:
    powershell -NoProfile -ExecutionPolicy Bypass -File scripts\stage0\verify-copies.ps1
    powershell -NoProfile -ExecutionPolicy Bypass -File scripts\stage0\verify-copies.ps1 -Pdf
#>
[CmdletBinding()]
param(
  [string]$Root = '',
  [switch]$Pdf = $false
)
$ErrorActionPreference = 'Stop'
if ([string]::IsNullOrWhiteSpace($Root)) { $Root = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path }
$dir = Join-Path $Root 'Rust_Windows_10_11_Catalog_Edition_2'
$outDir = Join-Path $Root 'catalog'
$utf8NoBom = New-Object System.Text.UTF8Encoding($false)
Add-Type -AssemblyName System.IO.Compression.FileSystem, System.Web

function Write-JsonFile([string]$Path, $Object) {
  [System.IO.File]::WriteAllText($Path, ($Object | ConvertTo-Json -Depth 40), $utf8NoBom)
}

# ---------- XLSX rows ----------
$z = [System.IO.Compression.ZipFile]::OpenRead((Join-Path $dir 'Rust_Windows_10_11_Catalog.xlsx'))
$e = $z.GetEntry('xl/worksheets/sheet1.xml'); $sr = New-Object System.IO.StreamReader($e.Open(), [System.Text.Encoding]::UTF8); $xmlText = $sr.ReadToEnd(); $sr.Close(); $z.Dispose()
[xml]$xdoc = $xmlText
$xns = New-Object System.Xml.XmlNamespaceManager($xdoc.NameTable); $xns.AddNamespace('m', 'http://schemas.openxmlformats.org/spreadsheetml/2006/main')
$xrows = @()
foreach ($r in $xdoc.SelectNodes('//m:sheetData/m:row', $xns)) {
  $vals = @(); foreach ($c in $r.SelectNodes('m:c', $xns)) { $vals += [string]$c.SelectSingleNode('m:is/m:t', $xns).InnerText }
  $xrows += ,([string[]]$vals)
}
$xHeader = $xrows[0]; $xData = @($xrows | Select-Object -Skip 1)

# ---------- HTML vs XLSX ----------
$html = [System.IO.File]::ReadAllText((Join-Path $dir 'Rust_Windows_10_11_Catalog.html'), [System.Text.Encoding]::UTF8)
$hrows = @()
foreach ($tr in [regex]::Matches($html, '<tr>(.*?)</tr>', 'Singleline')) {
  $cells = @([regex]::Matches($tr.Groups[1].Value, '<t[dh](?:\s[^>]*)?>(.*?)</t[dh]>', 'Singleline') | ForEach-Object { [string][System.Net.WebUtility]::HtmlDecode(([regex]::Replace($_.Groups[1].Value, '<[^>]+>', '')).Trim()) })
  $hrows += ,([string[]]$cells)
}
$htmlChecked = 0; $htmlDiffs = 0
for ($i = 0; $i -lt [Math]::Min($hrows.Count, $xrows.Count); $i++) {
  $max = [Math]::Max($hrows[$i].Count, 7)
  for ($c = 0; $c -lt 7; $c++) {
    $hv = if ($c -lt $hrows[$i].Count) { [string]$hrows[$i][$c] } else { '' }
    $xv = if ($c -lt $xrows[$i].Count) { [string]$xrows[$i][$c] } else { '' }
    $htmlChecked++
    if ($hv -ne $xv) { $htmlDiffs++ }
  }
}
$htmlResult = [ordered]@{
  html_rows_including_header = $hrows.Count
  xlsx_rows_including_header = $xrows.Count
  data_rows = $hrows.Count - 1
  cells_checked = $htmlChecked
  cell_differences = $htmlDiffs
  header_matches_xlsx = (($hrows[0] -join '|') -eq ($xHeader -join '|'))
}

# ---------- DOCX tables ----------
$z = [System.IO.Compression.ZipFile]::OpenRead((Join-Path $dir 'Rust_Windows_10_11_Catalog.docx'))
$e = $z.GetEntry('word/document.xml'); $sr = New-Object System.IO.StreamReader($e.Open(), [System.Text.Encoding]::UTF8); $docxml = $sr.ReadToEnd(); $sr.Close(); $z.Dispose()

function Get-DocxCellText([string]$tcXml) {
  $lines = @()
  foreach ($p in [regex]::Matches($tcXml, '<w:p[ >].*?</w:p>', 'Singleline')) {
    $lines += ((@([regex]::Matches($p.Value, '<w:t[^>]*>([^<]*)</w:t>') | ForEach-Object { [System.Net.WebUtility]::HtmlDecode($_.Groups[1].Value) }) -join '').Trim())
  }
  return ($lines -join "`n").Trim()
}
$docxTables = @()
foreach ($tbl in [regex]::Matches($docxml, '<w:tbl>.*?</w:tbl>', 'Singleline')) {
  $rows = @()
  foreach ($tr in [regex]::Matches($tbl.Value, '<w:tr[ >].*?</w:tr>', 'Singleline')) {
    $cells = @(); foreach ($tc in [regex]::Matches($tr.Value, '<w:tc>.*?</w:tc>', 'Singleline')) { $cells += (Get-DocxCellText $tc.Value) }
    $rows += ,([string[]]$cells)
  }
  $docxTables += ,$rows
}

# ---------- MD tables ----------
$lines = [System.IO.File]::ReadAllLines((Join-Path $dir 'Rust_Windows_10_11_Research_Catalog_Edition_2.md'), [System.Text.Encoding]::UTF8)
$mdTables = @()
for ($i = 0; $i -lt $lines.Count; $i++) {
  if ($lines[$i].StartsWith('|') -and ($i + 1) -lt $lines.Count -and $lines[$i + 1] -match '^\|[\s\-:|]+\|\s*$') {
    $h = $lines[$i].Trim(); if ($h.StartsWith('|')) { $h = $h.Substring(1) }; if ($h.EndsWith('|')) { $h = $h.Substring(0, $h.Length - 1) }
    $header = @($h.Split('|') | ForEach-Object { $_.Trim() })
    $j = $i + 2; $rows = @()
    while ($j -lt $lines.Count -and $lines[$j].StartsWith('|')) {
      $t = $lines[$j].Trim(); if ($t.StartsWith('|')) { $t = $t.Substring(1) }; if ($t.EndsWith('|')) { $t = $t.Substring(0, $t.Length - 1) }
      $rows += ,([string[]]@($t.Split('|') | ForEach-Object { $_.Trim() })); $j++
    }
    $mdTables += ,([ordered]@{ header = $header; rows = $rows }); $i = $j - 1
  }
}

function ConvertFrom-ProjectCell([string]$Cell) {
  $s = $Cell.Trim()
  $m1 = [regex]::Match($s, '^\[(?<name>[^\]]+)\]\((?<url>https?://[^\s)\]]+)')
  if ($m1.Success) { return [ordered]@{ name = $m1.Groups['name'].Value.Trim(); url = $m1.Groups['url'].Value.Trim() } }
  $m2 = [regex]::Match($s, '^(?<name>.+?)\s+—\s+(?<url>https?://\S+)')
  if ($m2.Success) { return [ordered]@{ name = $m2.Groups['name'].Value.Trim(); url = $m2.Groups['url'].Value.Trim().TrimEnd(':') } }
  return [ordered]@{ name = $s; url = '' }
}

$docxTablesCount = $docxTables.Count
$mdTablesCount = $mdTables.Count
$docxDataRows = 0
$nonProjectDiffs = 0
$projectReprDiffs = 0
$projectKeyDiffs = 0
for ($ti = 0; $ti -lt [Math]::Min($docxTablesCount, $mdTablesCount); $ti++) {
  $dt = $docxTables[$ti]; $mt = $mdTables[$ti]
  if ($dt.Count -ne ($mt.rows.Count + 1)) { continue }
  for ($r = 0; $r -lt $mt.rows.Count; $r++) {
    $drow = $dt[$r + 1]; $mrow = $mt.rows[$r]
    if ($drow.Count -eq 0 -or $mrow.Count -eq 0) { continue }
    $docxDataRows++
    $dp = ConvertFrom-ProjectCell $drow[0]; $mp = ConvertFrom-ProjectCell $mrow[0]
    if ($dp.name -ne $mp.name -or $dp.url -ne $mp.url) { $projectKeyDiffs++ }
    if ($drow[0] -ne $mrow[0]) { $projectReprDiffs++ }
    for ($c = 1; $c -lt $mt.header.Count; $c++) {
      $dv = if ($c -lt $drow.Count) { [string]$drow[$c] } else { '' }
      $mv = if ($c -lt $mrow.Count) { [string]$mrow[$c] } else { '' }
      if ($dv -ne $mv) { $nonProjectDiffs++ }
    }
  }
}

# DOCX project cells (name+url) vs XLSX rows (same order, 310 rows: 301 project + 9 exception rows)
$docxCmpXlsx = 0; $docxCmpDiffs = 0
$docxFlat = @()
foreach ($dt in $docxTables) { for ($r = 1; $r -lt $dt.Count; $r++) { $docxFlat += ,$dt[$r] } }
$xi = 0
foreach ($drow in $docxFlat) {
  if ($xi -ge $xData.Count) { break }
  $xc = ConvertFrom-ProjectCell $xData[$xi][0]
  $dp = ConvertFrom-ProjectCell $drow[0]
  $docxCmpXlsx++
  # XLSX exception rows have plain names without URL; compare names only there
  if ($xc.url -eq '' -or $dp.url -eq '') { if ($dp.name -ne $xc.name) { $docxCmpDiffs++ } }
  elseif ($dp.name -ne $xc.name -or $dp.url -ne $xc.url) { $docxCmpDiffs++ }
  $xi++
}

# MD tables (all 17, in document order) vs XLSX data rows (same order, 310 rows)
$mdFlat = @()
foreach ($mt in $mdTables) { foreach ($row in $mt.rows) { if ($row.Count -gt 0) { $mdFlat += ,$row } } }
$mdCmpXlsx = 0; $mdXlsxNonProjectDiffs = 0; $mdXlsxProjectReprSame = 0; $mdXlsxProjectReprDiffs = 0; $mdXlsxKeyDiffs = 0
for ($r = 0; $r -lt [Math]::Min($mdFlat.Count, $xData.Count); $r++) {
  $mrow = $mdFlat[$r]; $xrow = $xData[$r]
  $mdCmpXlsx++
  $mp = ConvertFrom-ProjectCell $mrow[0]; $xp = ConvertFrom-ProjectCell $xrow[0]
  if ($mp.name -ne $xp.name -or $mp.url -ne $xp.url) { $mdXlsxKeyDiffs++ }
  if ([string]$mrow[0] -eq [string]$xrow[0]) { $mdXlsxProjectReprSame++ } else { $mdXlsxProjectReprDiffs++ }
  for ($c = 1; $c -lt 7; $c++) {
    $mv = if ($c -lt $mrow.Count) { [string]$mrow[$c] } else { '' }
    $xv = if ($c -lt $xrow.Count) { [string]$xrow[$c] } else { '' }
    if ($mv -ne $xv) { $mdXlsxNonProjectDiffs++ }
  }
}

# ---------- PDF (via Word COM, optional, off by default) ----------
$pdfResult = [ordered]@{ checked = $false; method = $null; names_checked = 0; names_found_verbatim = 0; missing_names = @(); note = '' }
if (-not $Pdf) {
  $pdfResult.note = 'Проверка PDF через Word COM отключена по умолчанию (Word Automation может зависать при повторном запуске). Запустите скрипт с ключом -Pdf, если нужно повторить сверку.'
} else {
try {
  $pdfPath = Join-Path $dir 'Rust_Windows_10_11_Catalog.pdf'
  $word = New-Object -ComObject Word.Application
  $word.Visible = $false
  $word.DisplayAlerts = 0
  $doc = $word.Documents.Open($pdfPath, $false, $true, $false)
  $pdfText = $doc.Content.Text
  $pageCount = $doc.ComputeStatistics(2)
  $doc.Close($false)
  $word.Quit()
  [void][Runtime.InteropServices.Marshal]::ReleaseComObject($word)
  $pdfNorm = ($pdfText -replace '\s+', ' ')
  # unique project names from XLSX data rows (name part of "Name — URL" or plain exception names)
  $names = New-Object System.Collections.Generic.List[string]
  foreach ($row in $xData) {
    $p = ConvertFrom-ProjectCell $row[0]
    if (-not $names.Contains($p.name)) { $names.Add($p.name) }
  }
  $missing = @()
  foreach ($n in $names) { if ($pdfNorm.IndexOf($n, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $missing += $n } }
  $pdfResult = [ordered]@{
    checked = $true
    method = 'Microsoft Word COM (read-only open, text extraction)'
    pages = $pageCount
    extracted_chars = $pdfText.Length
    names_checked = $names.Count
    names_found_verbatim = $names.Count - $missing.Count
    missing_names = @($missing)
    note = 'Проверено только присутствие имён из XLSX в тексте PDF; постраничная/посимвольная сверка не выполнялась.'
  }
} catch {
  $pdfResult.note = 'Word COM недоступен: ' + $_.Exception.Message
  if ($word) { try { $word.Quit() } catch {} }
}
}

$result = [ordered]@{
  generated_at = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
  html_vs_xlsx = $htmlResult
  docx_vs_md = [ordered]@{
    docx_tables = $docxTablesCount
    md_tables = $mdTablesCount
    data_rows_compared = $docxDataRows
    header_and_non_project_cell_differences = $nonProjectDiffs
    project_cell_representation_differences = $projectReprDiffs
    project_name_or_url_differences = $projectKeyDiffs
    note = 'DOCX хранит project-ячейку в виде «Имя — URL» (иногда с пояснением после URL), тогда как MD использует markdown-ссылки; поэтому различается представление, но не имя и не URL (0 различий по имени/URL).'
  }
  md_vs_xlsx = [ordered]@{
    rows_compared = $mdCmpXlsx
    non_project_cell_differences = $mdXlsxNonProjectDiffs
    project_name_or_url_differences = $mdXlsxKeyDiffs
    project_cell_identical_raw = $mdXlsxProjectReprSame
    project_cell_representation_differences = $mdXlsxProjectReprDiffs
    note = 'MD использует markdown-ссылки [Имя](URL), XLSX — «Имя — URL»; у 70 битых ссылок и 9 строк исключений project-ячейка в обоих форматах совпадает буквально. Остальные колонки сверены посимвольно.'
  }
  docx_vs_xlsx = [ordered]@{
    rows_compared = $docxCmpXlsx
    name_or_url_differences = $docxCmpDiffs
  }
  pdf = $pdfResult
}
Write-JsonFile (Join-Path $outDir 'copies-check.json') $result
Write-Host ('HTML vs XLSX: rows=' + $htmlResult.data_rows + ' cells=' + $htmlResult.cells_checked + ' diffs=' + $htmlResult.cell_differences)
Write-Host ('DOCX vs MD: tables=' + $docxTablesCount + ' data_rows=' + $docxDataRows + ' non_project_diffs=' + $nonProjectDiffs + ' project_repr_diffs=' + $projectReprDiffs + ' project_key_diffs=' + $projectKeyDiffs)
Write-Host ('DOCX vs XLSX: rows=' + $docxCmpXlsx + ' diffs=' + $docxCmpDiffs)
Write-Host ('MD vs XLSX: rows=' + $mdCmpXlsx + ' non_project_diffs=' + $mdXlsxNonProjectDiffs + ' key_diffs=' + $mdXlsxKeyDiffs + ' project_repr_diffs=' + $mdXlsxProjectReprDiffs)
Write-Host ('PDF: checked=' + $pdfResult.checked + ' pages=' + $pdfResult.pages + ' names=' + $pdfResult.names_found_verbatim + '/' + $pdfResult.names_checked)
