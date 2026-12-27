<#
.SYNOPSIS
  Stage 0 build script: audits the Edition 2 catalog and produces the draft
  normalized dataset (catalog/apps.json) and machine-readable audit data
  (catalog/audit-data.json).

.DESCRIPTION
  Reads ONLY the original files (MD + XLSX of Edition 2). Does not modify them.
  No network access. No installers are executed. Windows PowerShell 5.1 compatible.

  Run:
    powershell -NoProfile -ExecutionPolicy Bypass -File scripts\stage0\build-stage0.ps1
#>
[CmdletBinding()]
param(
  [string]$Root = ''
)

$ErrorActionPreference = 'Stop'
if ([string]::IsNullOrWhiteSpace($Root)) {
  $Root = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
}
$catalogDir = Join-Path $Root 'Rust_Windows_10_11_Catalog_Edition_2'
$mdPath   = Join-Path $catalogDir 'Rust_Windows_10_11_Research_Catalog_Edition_2.md'
$xlsxPath = Join-Path $catalogDir 'Rust_Windows_10_11_Catalog.xlsx'
$outDir   = Join-Path $Root 'catalog'

$utf8NoBom = New-Object System.Text.UTF8Encoding($false)
$sourceDate = '2026-12-27'
Add-Type -AssemblyName System.IO.Compression.FileSystem

# ---------------------------------------------------------------------------
# helpers
# ---------------------------------------------------------------------------
function Write-JsonFile([string]$Path, $Object) {
  $json = $Object | ConvertTo-Json -Depth 100
  [System.IO.File]::WriteAllText($Path, $json, $utf8NoBom)
}

function Get-Sha256([string]$Path) {
  $sha = [System.Security.Cryptography.SHA256]::Create()
  try {
    $fs = [System.IO.File]::OpenRead($Path)
    try { $hash = $sha.ComputeHash($fs) } finally { $fs.Dispose() }
  } finally { $sha.Dispose() }
  return ([System.BitConverter]::ToString($hash) -replace '-', '').ToLowerInvariant()
}

function Split-TableRow([string]$Line) {
  $t = $Line.Trim()
  if ($t.StartsWith('|')) { $t = $t.Substring(1) }
  if ($t.EndsWith('|')) { $t = $t.Substring(0, $t.Length - 1) }
  $cells = @()
  foreach ($c in $t.Split('|')) { $cells += $c.Trim() }
  return ,([string[]]$cells)
}

function Test-SeparatorRow([string]$Line) {
  return ($Line -match '^\|[\s\-:|]+\|\s*$')
}

function Get-CellLink([string]$Cell) {
  $s = $Cell.Trim()
  $m = [regex]::Match($s, '^\[(?<name>[^\]]+)\]\((?<url>https?://[^\s)]+)(?<rest>.*)$')
  if ($m.Success) {
    $rest = $m.Groups['rest'].Value
    return [ordered]@{
      name           = $m.Groups['name'].Value.Trim()
      url            = $m.Groups['url'].Value.Trim()
      malformed_link = (-not $rest.TrimStart().StartsWith(')'))
      trailing       = $rest.Trim()
    }
  }
  return [ordered]@{ name = $s; url = ''; malformed_link = $false; trailing = '' }
}

function Get-UrlInfo([string]$Url) {
  $u = ''
  if ($null -ne $Url) { $u = $Url.Trim() }
  if ([string]::IsNullOrWhiteSpace($u)) {
    return [ordered]@{ link_status = 'missing_url'; repository = $null; homepage = $null; releases = $null }
  }
  if ($u -match '^https://github\.com/shrink-glitch/Awesome-Rust-Apps-for-Windows') {
    # Aggregator/awesome-list repository referenced by the catalog itself, not the app's upstream.
    return [ordered]@{ link_status = 'catalog_aggregator_url'; repository = $null; homepage = $null; releases = $null }
  }
  if ($u -match '^https://github\.com/search') {
    return [ordered]@{ link_status = 'search_url'; repository = $null; homepage = $null; releases = $null }
  }
  if ($u -match '^https://github\.com/?$' -or $u -match '^https://github\.com/[^/]+/?$') {
    return [ordered]@{ link_status = 'generic_github_url'; repository = $null; homepage = $null; releases = $null }
  }
  if ($u -match '^https://github\.com/(?<owner>[^/]+)/(?<repo>[^/?#]+)/?$') {
    $repo = 'https://github.com/' + $matches['owner'] + '/' + ($matches['repo'] -replace '\.git$', '')
    return [ordered]@{ link_status = 'repository'; repository = $repo; homepage = $null; releases = $repo + '/releases' }
  }
  return [ordered]@{ link_status = 'homepage'; repository = $null; homepage = $u; releases = $null }
}

function Get-NameKey([string]$Name) {
  $k = $Name.Trim().ToLowerInvariant()
  $k = [regex]::Replace($k, '\s*/\s*', '/')
  $k = [regex]::Replace($k, '\s+', ' ')
  return $k
}

function ConvertTo-Slug([string]$Name) {
  $s = $Name.Trim().ToLowerInvariant()
  $s = [regex]::Replace($s, '[^a-z0-9]+', '-')
  $s = $s.Trim('-')
  if ([string]::IsNullOrWhiteSpace($s)) { $s = 'app' }
  return $s
}

# Manual alias table: alternate name key -> canonical name key.
# Filled only when the same project is spelled differently in the source files.
$script:aliases = @{
  'mullvad vpn app'    = 'mullvad vpn'
  'mullvad vpn client' = 'mullvad vpn'
  'litho'              = 'deepwiki-rs/litho'
  'teka file manager'  = 'teka'
}

function Resolve-NameKey([string]$Name) {
  $k = Get-NameKey $Name
  if ($script:aliases.ContainsKey($k)) { return $script:aliases[$k] }
  return $k
}

# Section -> canonical category keys (mechanical mapping of catalog headings).
$script:sectionCategories = @{
  '3.1'  = @('desktop_shell')
  '3.2'  = @('files')
  '3.3'  = @('monitoring')
  '3.4'  = @('network')
  '3.5'  = @('security')
  '3.6'  = @('backup')
  '3.7'  = @('development')
  '3.8'  = @('data')
  '3.9'  = @('documents')
  '3.10' = @('graphics_media')
  '3.11' = @('communications')
  '3.12' = @('productivity_finance')
  '4.1'  = @('ai_tools')
}
$script:section5Categories = @{
  'Терминалы / SSH / shell' = @('terminals')
  'Сеть / прокси / диагностика' = @('network')
  'Мониторинг / диски / процессы' = @('monitoring')
  'Загрузки' = @('downloads')
  'Git / DevOps / поиск кода' = @('development')
  'Редакторы / IDE' = @('development')
  'Браузеры / ссылки' = @('browsers')
  'Launchers / clipboard / desktop' = @('desktop_shell')
  'Устройства / remote / input' = @('devices_remote')
  'Файлы / документы / CLI' = @('files')
  'Заметки / офис / продуктивность' = @('documents')
  'Графика / мультимедиа' = @('graphics_media')
  'Коммуникации / cloud / database / finance / games' = @('communications_data_finance_games')
  'AI / ML / coding agents' = @('ai_tools')
}

# ---------------------------------------------------------------------------
# 1. Parse markdown catalog
# ---------------------------------------------------------------------------
$lines = [System.IO.File]::ReadAllLines($mdPath, [System.Text.Encoding]::UTF8)

$mdTables = New-Object System.Collections.ArrayList
$bullets12 = New-Object System.Collections.ArrayList
$groups22 = New-Object System.Collections.ArrayList
$eco42 = New-Object System.Collections.ArrayList
$sec5 = New-Object System.Collections.ArrayList
$h1 = ''
$h2 = ''

for ($i = 0; $i -lt $lines.Count; $i++) {
  $line = $lines[$i]
  if ($line -match '^# (.+)$') { $h1 = $matches[1].Trim(); $h2 = ''; continue }
  if ($line -match '^## (.+)$') { $h2 = $matches[1].Trim(); continue }
  if ($line -match '^###') { continue }

  if ($line.StartsWith('|')) {
    if (($i + 1) -lt $lines.Count -and (Test-SeparatorRow $lines[$i + 1])) {
      $header = Split-TableRow $line
      $j = $i + 2
      $rows = New-Object System.Collections.ArrayList
      while ($j -lt $lines.Count -and $lines[$j].StartsWith('|')) {
        $cells = Split-TableRow $lines[$j]
        [void]$rows.Add([ordered]@{ line = $j + 1; cells = $cells })
        $j++
      }
      $secId = ''
      $mSec = [regex]::Match($h2, '^(\d+\.\d+)\s')
      if ($mSec.Success) { $secId = $mSec.Groups[1].Value }
      elseif ($h1 -match '^Редакция 2') { $secId = 'edition2' }
      elseif ($h1 -match '^6\.') { $secId = '6' }
      [void]$mdTables.Add([ordered]@{
        h1 = $h1; h2 = $h2; section = $secId
        line = $i + 1; header = $header; rows = $rows
      })
      $i = $j - 1
    }
    continue
  }

  if ($line -match '^- ') {
    if ($h2 -match '^1\.2\s' -or $h2 -match '^1\.2') {
      $mB = [regex]::Match($line, '^- \[(?<name>[^\]]+)\]\((?<url>https?://[^\s)]+)\)?\s*[—-]\s*(?<desc>.*)$')
      if ($mB.Success) {
        [void]$bullets12.Add([ordered]@{ name = $mB.Groups['name'].Value.Trim(); url = $mB.Groups['url'].Value.Trim(); description = $mB.Groups['desc'].Value.Trim(); line = $i + 1 })
      }
    }
    if ($h2 -match '^2\.2\s') {
      $mG = [regex]::Match($line, '^- \*\*(?<group>[^*]+)\*\*\s*(?<names>.*)$')
      if ($mG.Success) {
        $names = @($mG.Groups['names'].Value -split ',' | ForEach-Object { $_.Trim().TrimEnd('.') } | Where-Object { $_ -ne '' })
        [void]$groups22.Add([ordered]@{ group = $mG.Groups['group'].Value.Trim().TrimEnd(':'); names = $names; line = $i + 1 })
      }
    }
    if ($h2 -match '^4\.2\s') {
      $mE = [regex]::Match($line, '^- \*\*(?<name>[^*]+)\*\*\s*[—-]\s*(?<desc>.*)$')
      if ($mE.Success) {
        [void]$eco42.Add([ordered]@{ name = $mE.Groups['name'].Value.Trim(); description = $mE.Groups['desc'].Value.Trim(); line = $i + 1 })
      }
    }
    continue
  }

  # Section 5: plain semicolon-separated name lists under "## <group>" headings
  if ($h1 -match '^5\. ' -and $h2 -ne '' -and $line -notmatch '^\s*$' -and $line -notmatch '^\*\*' -and $line -notmatch '^---' -and $line -notmatch '^#') {
    $names = @($line -split ';' | ForEach-Object { $_.Trim().TrimEnd('.') } | Where-Object { $_ -ne '' })
    if ($names.Count -gt 0) {
      [void]$sec5.Add([ordered]@{ group = $h2; names = $names; line = $i + 1 })
    }
  }
}

# ---------------------------------------------------------------------------
# 2. Parse XLSX
# ---------------------------------------------------------------------------
function Get-XlsxSheetRows([string]$Path, [string]$EntryName) {
  $zip = [System.IO.Compression.ZipFile]::OpenRead($Path)
  try {
    $e = $zip.GetEntry($EntryName)
    $sr = New-Object System.IO.StreamReader($e.Open(), [System.Text.Encoding]::UTF8)
    $xmlText = $sr.ReadToEnd()
    $sr.Close()
  } finally { $zip.Dispose() }
  [xml]$xml = $xmlText
  $ns = New-Object System.Xml.XmlNamespaceManager($xml.NameTable)
  $ns.AddNamespace('m', 'http://schemas.openxmlformats.org/spreadsheetml/2006/main')
  $out = New-Object System.Collections.ArrayList
  foreach ($r in $xml.SelectNodes('//m:sheetData/m:row', $ns)) {
    $vals = @()
    foreach ($c in $r.SelectNodes('m:c', $ns)) {
      $t = $c.SelectSingleNode('m:is/m:t', $ns)
      if ($null -ne $t) { $vals += $t.InnerText } else { $vals += '' }
    }
    [void]$out.Add([ordered]@{ excel_row = [int]$r.GetAttribute('r'); cells = [string[]]$vals })
  }
  return ,$out
}

$xlsxSheet1 = Get-XlsxSheetRows $xlsxPath 'xl/worksheets/sheet1.xml'
$xlsxHeader = $xlsxSheet1[0].cells
$xlsxRows = @($xlsxSheet1 | Select-Object -Skip 1)
foreach ($r in $xlsxRows) {
  $c0 = ([string]$r.cells[0]).Trim()
  $mX = [regex]::Match($c0, '^(?<name>.+?)\s+—\s+(?<rest>https?://.*)$')
  if ($mX.Success) {
    $rest = $mX.Groups['rest'].Value.Trim()
    $mU = [regex]::Match($rest, '^https?://\S+')
    $r['name'] = $mX.Groups['name'].Value.Trim()
    $r['url'] = $mU.Value.TrimEnd(':')
    $r['xlsx_col0_format'] = 'name_dash_url'
  } else {
    # Some XLSX cells contain raw markdown fragments like "[Name](https://github.com/search?..." without a closing bracket,
    # or a plain name (exception rows).
    $lk = Get-CellLink $c0
    $r['name'] = $lk.name
    $r['url'] = ([string]$lk.url).TrimEnd(':')
    $r['xlsx_col0_format'] = $(if ($lk.url -ne '') { 'markdown_link_fragment' } else { 'plain_name' })
  }
}

# ---------------------------------------------------------------------------
# 3. Normalize into MD occurrences
# ---------------------------------------------------------------------------
$script:apps = [ordered]@{}      # key -> app draft
$script:order = New-Object System.Collections.ArrayList

function Get-OrCreateApp([string]$Name) {
  $key = Resolve-NameKey $Name
  if (-not $script:apps.Contains($key)) {
    $script:apps[$key] = [ordered]@{
      key = $key
      name = $Name.Trim()
      record_type = 'application'
      summary = ''
      summary_section = ''
      stack = ''
      license = 'unknown'
      license_tokens = @()
      maturity = 'unknown'
      architectures = @()
      url_candidates = New-Object System.Collections.ArrayList
      occurrences = New-Object System.Collections.ArrayList
      categories = New-Object System.Collections.Generic.List[string]
      catalog_groups = New-Object System.Collections.Generic.List[string]
      catalog_sections = New-Object System.Collections.Generic.List[string]
      edition2 = $null
      flags = New-Object System.Collections.Generic.List[string]
      notes = New-Object System.Collections.Generic.List[string]
    }
    [void]$script:order.Add($key)
  }
  return $script:apps[$key]
}

function Add-Unique($list, [string]$value) {
  if (-not [string]::IsNullOrWhiteSpace($value) -and -not $list.Contains($value)) { $list.Add($value) }
}

# XLSX lookup by (name-key, url) and by name-key
$xlsxByKeyUrl = @{}
$xlsxByKey = @{}
foreach ($r in $xlsxRows) {
  $k = Get-NameKey $r.name
  $ku = $k + '|' + $r.url
  if (-not $xlsxByKeyUrl.ContainsKey($ku)) { $xlsxByKeyUrl[$ku] = New-Object System.Collections.ArrayList }
  [void]$xlsxByKeyUrl[$ku].Add($r)
  if (-not $xlsxByKey.ContainsKey($k)) { $xlsxByKey[$k] = New-Object System.Collections.ArrayList }
  [void]$xlsxByKey[$k].Add($r)
}
$matchedXlsx = New-Object System.Collections.Generic.HashSet[int]

$script:mdTableRowCount = 0
$script:mdTableRowsBySection = [ordered]@{}
$script:cellCountMismatches = New-Object System.Collections.ArrayList
$script:malformedLinks = New-Object System.Collections.ArrayList
$script:exceptionsRows = New-Object System.Collections.ArrayList
$script:xlsxMdDiffs = New-Object System.Collections.ArrayList
$script:mdRowsWithoutXlsx = New-Object System.Collections.ArrayList

foreach ($t in $mdTables) {
  $header = $t.header
  $type = ''
  if ($header[0] -like 'Проект/класс*') { $type = 'exceptions' }
  elseif ($header.Count -eq 5 -and $header[1] -match 'Windows') { $type = 'edition2' }
  elseif ($header.Count -eq 6) { $type = 'general6' }
  elseif ($header.Count -eq 4) { $type = 'general4' }
  else { $type = 'unknown' }
  $t['type'] = $type

  foreach ($row in $t.rows) {
    $cells = $row.cells
    if ($cells.Count -ne $header.Count) {
      [void]$script:cellCountMismatches.Add([ordered]@{ line = $row.line; section = $t.section; expected = $header.Count; actual = $cells.Count; first = $cells[0] })
      # fix padding so processing can continue
      while ($cells.Count -lt $header.Count) { $cells += '' }
    }
    if ($type -eq 'exceptions') {
      [void]$script:exceptionsRows.Add([ordered]@{ line = $row.line; cls = $cells[0]; why = $cells[1] })
      $ek = Get-NameKey $cells[0]
      if ($xlsxByKey.ContainsKey($ek)) {
        foreach ($cand in $xlsxByKey[$ek]) { if (-not $matchedXlsx.Contains($cand.excel_row)) { $matchedXlsx.Add($cand.excel_row) | Out-Null; break } }
      }
      continue
    }
    $script:mdTableRowCount++
    if (-not $script:mdTableRowsBySection.Contains($t.section)) { $script:mdTableRowsBySection[$t.section] = 0 }
    $script:mdTableRowsBySection[$t.section]++

    $link = Get-CellLink $cells[0]
    if ($link.malformed_link) {
      [void]$script:malformedLinks.Add([ordered]@{ line = $row.line; section = $t.section; name = $link.name; url = $link.url })
    }
    $app = Get-OrCreateApp $link.name

    $occ = [ordered]@{
      source = 'md'
      kind = 'table_row'
      table_type = $type
      section = $t.section
      section_title = $(if ($t.section -eq 'edition2') { $t.h2 } else { $t.h2 })
      line = $row.line
      name_raw = $link.name
      url = $link.url
      malformed_link = $link.malformed_link
      cells = $cells
    }

    # match xlsx row
    $ku = (Get-NameKey $link.name) + '|' + $link.url
    $xr = $null
    if ($xlsxByKeyUrl.ContainsKey($ku)) {
      foreach ($cand in $xlsxByKeyUrl[$ku]) { if (-not $matchedXlsx.Contains($cand.excel_row)) { $xr = $cand; break } }
    }
    if ($null -eq $xr -and $xlsxByKey.ContainsKey((Get-NameKey $link.name))) {
      foreach ($cand in $xlsxByKey[(Get-NameKey $link.name)]) { if (-not $matchedXlsx.Contains($cand.excel_row) -and ($cand.url -eq '' -or $link.url -eq '' -or $cand.url -eq $link.url)) { $xr = $cand; break } }
    }
    if ($null -ne $xr) {
      $matchedXlsx.Add($xr.excel_row) | Out-Null
      if ((Get-NameKey $xr.name) -ne (Get-NameKey $link.name) -or $xr.url -ne $link.url) {
        [void]$script:xlsxMdDiffs.Add([ordered]@{ md_line = $row.line; xlsx_row = $xr.excel_row; section = $t.section; md_name = $link.name; md_url = $link.url; xlsx_name = $xr.name; xlsx_url = $xr.url })
      }
      $occ['excel_row'] = $xr.excel_row
      [void]$app.occurrences.Add($occ)
      [void]$app.occurrences.Add([ordered]@{ source = 'xlsx'; kind = 'table_row'; sheet = 'Каталог'; excel_row = $xr.excel_row; table_type = $type; cells = $xr.cells })
    } else {
      [void]$app.occurrences.Add($occ)
      [void]$script:mdRowsWithoutXlsx.Add([ordered]@{ line = $row.line; section = $t.section; name = $link.name; url = $link.url })
    }

    if ($link.url -ne '') { [void]$app.url_candidates.Add([ordered]@{ url = $link.url; section = $t.section; malformed_link = $link.malformed_link }) }
    Add-Unique $app.catalog_sections $t.section
    Add-Unique $app.catalog_groups $t.h2

    if ($type -eq 'edition2') {
      $app.edition2 = [ordered]@{
        checked_on = $sourceDate
        windows = $cells[1]
        stack_license = $cells[2]
        findings = $cells[3]
        recommendation = $cells[4]
      }
      Add-Unique $app.catalog_sections 'edition2'
    } else {
      # general6: cells[1]=summary, [2]=stack, [3]=compat, [4]=free, [5]=grade
      # general4: cells[1]=summary, [2]=stack, [3]=extra
      $summary = $cells[1]
      $stack = $cells[2]
      if (-not [string]::IsNullOrWhiteSpace($summary) -and [string]::IsNullOrWhiteSpace($app.summary)) {
        $app.summary = $summary
        $app.summary_section = $t.section
      }
      if (-not [string]::IsNullOrWhiteSpace($stack) -and [string]::IsNullOrWhiteSpace($app.stack)) {
        $app.stack = $stack
      }
      if ($type -eq 'general6' -and $cells.Count -ge 6) {
        $grade = $cells[5].Trim()
        if ($grade -ne '' -and $app.maturity -eq 'unknown') {
          $app.maturity = (($grade -split ';')[0].Trim())
        }
      }
      if (($t.section -in @('3.1','3.2','3.3','3.4','3.5','3.6','3.7','3.8','3.9','3.10','3.11','3.12','4.1'))) {
        if ($script:sectionCategories.ContainsKey($t.section)) {
          foreach ($c in $script:sectionCategories[$t.section]) { Add-Unique $app.categories $c }
        }
      }
      if ($t.section -eq '1.1') { Add-Unique $app.flags 'mentioned_win10_list' }
      if ($t.section -eq '2.1') { Add-Unique $app.flags 'mentioned_win11_list' }
    }
  }
}

# XLSX rows not found in MD tables
$script:unmatchedXlsx = New-Object System.Collections.ArrayList
foreach ($r in $xlsxRows) {
  if (-not $matchedXlsx.Contains($r.excel_row)) {
    [void]$script:unmatchedXlsx.Add([ordered]@{ excel_row = $r.excel_row; name = $r.name; url = $r.url; cells = $r.cells })
  }
}

# ---------------------------------------------------------------------------
# 4. Bullets 1.2, group lists 2.2, ecosystem 4.2, section 5 names
# ---------------------------------------------------------------------------
foreach ($b in $bullets12) {
  $app = Get-OrCreateApp $b.name
  [void]$app.occurrences.Add([ordered]@{ source = 'md'; kind = 'bullet'; section = '1.2'; section_title = 'Кандидаты, где Windows 10 требует отдельного теста'; line = $b.line; name_raw = $b.name; url = $b.url; description = $b.description })
  if ($b.url -ne '') { [void]$app.url_candidates.Add([ordered]@{ url = $b.url; section = '1.2'; malformed_link = $false }) }
  Add-Unique $app.catalog_sections '1.2'
  Add-Unique $app.catalog_groups '1.2 Кандидаты, где Windows 10 требует отдельного теста'
  if ([string]::IsNullOrWhiteSpace($app.summary)) { $app.summary = $b.description; $app.summary_section = '1.2' }
}

foreach ($e in $eco42) {
  $app = Get-OrCreateApp $e.name
  [void]$app.occurrences.Add([ordered]@{ source = 'md'; kind = 'ecosystem_bullet'; section = '4.2'; section_title = 'Инструменты и экосистема OpenCode — не обязательно Rust-программы'; line = $e.line; name_raw = $e.name; description = $e.description })
  Add-Unique $app.catalog_sections '4.2'
  Add-Unique $app.catalog_groups '4.2 Инструменты и экосистема OpenCode'
  $app.record_type = 'ecosystem_tool'
  Add-Unique $app.categories 'ai_tools'
  if ([string]::IsNullOrWhiteSpace($app.summary)) { $app.summary = $e.description; $app.summary_section = '4.2' }
}

$script:sec5TotalNames = 0
$script:sec5UniqueKeys = New-Object System.Collections.Generic.HashSet[string]
$script:sec5NewFromList = 0
foreach ($s in $sec5) {
  foreach ($n in $s.names) {
    $script:sec5TotalNames++
    $key = Resolve-NameKey $n
    [void]$script:sec5UniqueKeys.Add($key)
    $existed = $script:apps.Contains($key)
    $app = Get-OrCreateApp $n
    if (-not $existed) { $script:sec5NewFromList++ }
    [void]$app.occurrences.Add([ordered]@{ source = 'md'; kind = 'name_list'; section = '5'; section_title = 'Дополнительные кандидаты из широкого Windows Rust-каталога'; group = $s.group; line = $s.line; name_raw = $n })
    Add-Unique $app.catalog_sections '5'
    Add-Unique $app.catalog_groups ('5 / ' + $s.group)
    if ($script:section5Categories.ContainsKey($s.group)) {
      foreach ($c in $script:section5Categories[$s.group]) { Add-Unique $app.categories $c }
    }
  }
}

# 2.2 group mentions are resolved AFTER section 5, because some names exist only in the section 5 lists.
$script:group22Categories = @{
  'Системная среда' = @('desktop_shell')
  'Файлы/диски' = @('files')
  'Терминалы и shell' = @('terminals')
  'Сеть' = @('network')
  'Разработка' = @('development')
  'Документы/заметки' = @('documents')
  'Графика/видео/аудио' = @('graphics_media')
  'Удалённый доступ и устройства' = @('devices_remote')
}
$script:unmatched22 = New-Object System.Collections.ArrayList
foreach ($g in $groups22) {
  foreach ($n in $g.names) {
    $k = Resolve-NameKey $n
    $isNew = -not $script:apps.Contains($k)
    $app = Get-OrCreateApp $n
    if ($isNew) { [void]$script:unmatched22.Add([ordered]@{ name = $n; group = $g.group; line = $g.line; action = 'created_candidate_record' }) }
    [void]$app.occurrences.Add([ordered]@{ source = 'md'; kind = 'group_mention'; section = '2.2'; section_title = 'Приложения, полезные на Windows 11 и потенциально также на Windows 10'; line = $g.line; group = $g.group; name_raw = $n })
    Add-Unique $app.catalog_sections '2.2'
    Add-Unique $app.catalog_groups ('2.2 / ' + $g.group)
    if ($script:group22Categories.ContainsKey($g.group)) {
      foreach ($c in $script:group22Categories[$g.group]) { Add-Unique $app.categories $c }
    }
  }
}

$script:sec5MultiGroup = New-Object System.Collections.ArrayList
foreach ($k in $script:order) {
  $a = $script:apps[$k]
  $groups5 = @($a.occurrences | Where-Object { $_.kind -eq 'name_list' } | ForEach-Object { $_.group } | Sort-Object -Unique)
  if ($groups5.Count -gt 1) {
    [void]$script:sec5MultiGroup.Add([ordered]@{ name = $a.name; key = $k; groups = $groups5 })
    Add-Unique $a.flags 'appears_in_multiple_section5_groups'
  }
}

# ---------------------------------------------------------------------------
# 5. Finalize apps
# ---------------------------------------------------------------------------
$licenseRegex = '(?i)(?<![A-Za-z0-9-])(AGPL-3\.0(?:-only|-or-later)?|LGPL-[23]\.1(?:-only|-or-later)?|GPL-[23]\.0(?:-only|-or-later)?|Apache-2\.0|MIT(?:/Unlicense)?|MIT/Apache-2\.0|MIT OR Apache-2\.0|ISC|MPL-2\.0|BSD-[23]-Clause|Unlicense|0BSD|BSL-1\.0|Zlib|CC0-1\.0|EPL-2\.0)(?![A-Za-z0-9-])'
$archRegex = '(?i)(?<![A-Za-z0-9_])(x64|x86_64|amd64|arm64|aarch64|x86)(?![A-Za-z0-9_])'

function Normalize-LicenseToken([string]$tok) {
  $t = $tok.Trim()
  if ($t -match '^MIT/Unlicense$') { return @('MIT', 'Unlicense') }
  if ($t -match '^MIT/Apache-2\.0$' -or $t -match '^MIT OR Apache-2\.0$') { return @('MIT', 'Apache-2.0') }
  return @($t)
}
function Normalize-Arch([string]$a) {
  switch ($a.ToLowerInvariant()) {
    'x64' { return 'x64' }
    'x86_64' { return 'x64' }
    'amd64' { return 'x64' }
    'arm64' { return 'arm64' }
    'aarch64' { return 'arm64' }
    'x86' { return 'x86' }
  }
  return $a.ToLowerInvariant()
}

$appsOut = New-Object System.Collections.ArrayList
$usedIds = @{}
$flagPatterns = [ordered]@{
  'review_possible_shell_or_desktop_change' = '(?i)(shell[- ]?replacement|замен\w*\s+(окна|панел|оболочк|taskbar|explorer|проводник)|заменяет\s+(taskbar|explorer|панель|меню|окна)|оболочк|explorer|проводник|панел[ьи]\s+задач|taskbar|меню\s+«?Пуск|меню\s+Start|start\s+menu|tiling\s+window\s+manager|оконн\w+\s+менеджер|desktop\s+shell|рабоч\w+\s+сред|desktop\s+environment|моды\s+для\s+панели|клавиатурн\w+\s+launcher|window\s+switcher|переключател\w+\s+окон|живые\s+обои|shell[-\s]?компонент)'
  'review_possible_admin_or_service' = '(?i)(\buac\b|администратор|повышенн\w*\s+прав|требует\s+прав|служб|служба|system\s+service|daemon|драйвер|driver|привилег|privileg)'
  'review_possible_external_paid' = '(?i)(платн|подписк|тариф|оплачива|провайдер\w*\s+платн|hosted\s+provider|api[-\s]?ключ|по\s+api|платн\w*\s+api|облачн\w+\s+сервис|облачн\w+\s+предложен)'
}

foreach ($key in $script:order) {
  $a = $script:apps[$key]
  $occArr = @($a.occurrences)
  $tableMdOcc = @($occArr | Where-Object { $_.source -eq 'md' -and $_.kind -eq 'table_row' })
  $nameListOcc = @($occArr | Where-Object { $_.kind -eq 'name_list' })
  $groupMentionOcc = @($occArr | Where-Object { $_.kind -eq 'group_mention' })
  $ecoBulletOcc = @($occArr | Where-Object { $_.kind -eq 'ecosystem_bullet' })
  $bulletOcc = @($occArr | Where-Object { $_.kind -eq 'bullet' })
  $sourceOccCount = $tableMdOcc.Count + $bulletOcc.Count + $nameListOcc.Count

  # record_type
  if ($a.record_type -ne 'ecosystem_tool' -and ($tableMdOcc.Count + $bulletOcc.Count) -eq 0) {
    $a.record_type = 'candidate_name'
  }

  # summary fallback from edition2 findings
  if ([string]::IsNullOrWhiteSpace($a.summary)) {
    if ($null -ne $a.edition2) { $a.summary = '' }
  }

  # text corpus for heuristics
  $corpusParts = New-Object System.Collections.Generic.List[string]
  foreach ($o in $occArr) {
    if ($o.Contains('cells')) { foreach ($c in $o.cells) { if (-not [string]::IsNullOrWhiteSpace($c)) { $corpusParts.Add($c) } } }
    if ($o.Contains('description')) { $corpusParts.Add([string]$o.description) }
    if ($o.Contains('group')) { $corpusParts.Add([string]$o.group) }
  }
  if ($null -ne $a.edition2) {
    $corpusParts.Add([string]$a.edition2.windows); $corpusParts.Add([string]$a.edition2.stack_license)
    $corpusParts.Add([string]$a.edition2.findings); $corpusParts.Add([string]$a.edition2.recommendation)
  }
  $corpus = ($corpusParts -join "`n")

  # licenses from all table text (skip section 5 names)
  $licSet = New-Object System.Collections.Generic.List[string]
  foreach ($m in [regex]::Matches($corpus, $licenseRegex)) {
    foreach ($tok in (Normalize-LicenseToken $m.Value)) { Add-Unique $licSet $tok }
  }
  $a.license_tokens = @($licSet)
  if ($licSet.Count -gt 0) { $a.license = ($licSet -join ' OR ') }

  # architectures mentioned in catalog text
  $archList = New-Object System.Collections.Generic.List[string]
  foreach ($m in [regex]::Matches($corpus, $archRegex)) { Add-Unique $archList (Normalize-Arch $m.Value) }
  $a.architectures = @($archList | Sort-Object)

  # URL selection
  $best = $null; $bestRank = 99
  $distinctGoodUrls = New-Object System.Collections.Generic.List[string]
  foreach ($u in $a.url_candidates) {
    $info = Get-UrlInfo $u.url
    $rank = switch ($info.link_status) {
      'repository' { 0 } 'homepage' { 1 } 'generic_github_url' { 2 } 'catalog_aggregator_url' { 3 } 'search_url' { 4 } default { 5 }
    }
    if ($info.link_status -in @('repository', 'homepage') -and -not $distinctGoodUrls.Contains($u.url)) { $distinctGoodUrls.Add($u.url) }
    if ($rank -lt $bestRank) { $bestRank = $rank; $best = $info }
  }
  if ($null -eq $best) { $best = Get-UrlInfo '' }
  $a['link_status'] = $best.link_status
  $a['repository'] = $best.repository
  $a['official_homepage'] = $best.homepage
  $a['releases'] = $best.releases

  # flags
  if ($sourceOccCount -gt 1) { Add-Unique $a.flags 'duplicate_occurrences' }
  if ($best.link_status -eq 'search_url') { Add-Unique $a.flags 'search_url_not_upstream' }
  if ($best.link_status -eq 'generic_github_url') { Add-Unique $a.flags 'generic_github_url' }
  if ($best.link_status -eq 'catalog_aggregator_url') { Add-Unique $a.flags 'catalog_aggregator_url_not_upstream' }
  if ($best.link_status -eq 'missing_url') { Add-Unique $a.flags 'missing_url' }
  if (@($occArr | Where-Object { $_.Contains('malformed_link') -and $_.malformed_link }).Count -gt 0) { Add-Unique $a.flags 'malformed_md_link' }
  if ($distinctGoodUrls.Count -gt 1) { Add-Unique $a.flags 'multiple_distinct_urls' }
  if ([string]::IsNullOrWhiteSpace($a.summary)) { Add-Unique $a.flags 'summary_missing' }
  if ([string]::IsNullOrWhiteSpace($a.stack)) { Add-Unique $a.flags 'stack_missing' }
  if ($a.record_type -eq 'candidate_name') {
    Add-Unique $a.flags 'name_only'
    if ($nameListOcc.Count -gt 0) { Add-Unique $a.flags 'name_only_from_section_5' }
    if ($groupMentionOcc.Count -gt 0 -and $nameListOcc.Count -eq 0) { Add-Unique $a.flags 'name_only_from_2_2' }
  }
  if ($nameListOcc.Count -gt 0 -and ($tableMdOcc.Count + $bulletOcc.Count) -gt 0) { Add-Unique $a.flags 'also_in_section_5_names' }
  foreach ($fp in $flagPatterns.Keys) {
    if ($corpus -match $flagPatterns[$fp]) { Add-Unique $a.flags $fp }
  }

  # verification status
  $verification = 'catalog_only'
  if ($null -ne $a.edition2) { $verification = 'catalog_checked_edition_2' }
  elseif ($a.record_type -eq 'ecosystem_tool') { $verification = 'ecosystem_reference' }
  elseif ($a.record_type -eq 'candidate_name') { $verification = 'name_only' }

  # id
  $slug = ConvertTo-Slug $a.name
  $id = $slug
  if ($usedIds.ContainsKey($id)) {
    # try parenthetical disambiguation
    $id = $slug + '-' + ($key -replace '[^a-z0-9]+', '-').Trim('-')
    $n = 2
    while ($usedIds.ContainsKey($id)) { $id = $slug + '-' + $n; $n++ }
  }
  $usedIds[$id] = $true

  $secOrder = @{
    '1.1' = 1; '1.2' = 2; '2.1' = 3; '2.2' = 4
    '3.1' = 5; '3.2' = 6; '3.3' = 7; '3.4' = 8; '3.5' = 9; '3.6' = 10
    '3.7' = 11; '3.8' = 12; '3.9' = 13; '3.10' = 14; '3.11' = 15; '3.12' = 16
    '4.1' = 17; '4.2' = 18; '5' = 19; 'edition2' = 20
  }
  $sortedSections = @($a.catalog_sections | Sort-Object { if ($secOrder.ContainsKey($_)) { $secOrder[$_] } else { 99 } })
  $record = [ordered]@{
    id = $id
    name = $a.name
    record_type = $a.record_type
    summary = $a.summary
    summary_source = $(if ($a.summary_section -ne '') { 'catalog_section_' + $a.summary_section } else { 'none' })
    stack_raw = $a.stack
    license = $a.license
    license_tokens = @($a.license_tokens)
    license_status = $(if ($a.license -ne 'unknown') { 'mentioned_in_catalog_unverified' } else { 'unknown' })
    free_status = 'unknown'
    windows = [ordered]@{
      win10 = [ordered]@{ supported = $null; minimum = $null; confidence = 'unknown' }
      win11 = [ordered]@{ supported = $null; minimum = $null; confidence = 'unknown' }
    }
    architectures = @($a.architectures)
    architecture_source = $(if ($a.architectures.Count -gt 0) { 'mentioned_in_catalog_unverified' } else { 'none' })
    risk = 'unknown'
    maturity = $a.maturity
    maturity_status = $(if ($a.maturity -ne 'unknown') { 'editorial_grade_from_catalog' } else { 'unknown' })
    official_homepage = $a.official_homepage
    repository = $a.repository
    releases = $a.releases
    link_status = $a.link_status
    screenshots = @()
    packages = @()
    dependencies = @()
    install_notes = @()
    uninstall_notes = @()
    last_verified = $sourceDate
    verification_status = $verification
    catalog_sections = $sortedSections
    catalog_groups = @($a.catalog_groups)
    categories = @($a.categories)
    edition2_verification = $a.edition2
    review_flags = @($a.flags | Where-Object { $_ -like 'review_*' })
    audit_flags = @($a.flags | Where-Object { $_ -notlike 'review_*' })
    occurrences = $occArr
  }
  [void]$appsOut.Add($record)
}

# Similar-name report (informational only; real merges are only in $script:aliases).
$script:aliasCandidates = New-Object System.Collections.ArrayList
$keys = @($script:order)
for ($i = 0; $i -lt $keys.Count; $i++) {
  for ($j = $i + 1; $j -lt $keys.Count; $j++) {
    $ak = $keys[$i]; $bk = $keys[$j]
    if (-not ($ak -match '^[a-z0-9 ]+$' -and $bk -match '^[a-z0-9 ]+$')) { continue }
    $ac = ($ak -replace '[^a-z0-9]', '')
    $bc = ($bk -replace '[^a-z0-9]', '')
    if ($ac -eq $bc) {
      [void]$script:aliasCandidates.Add([ordered]@{ a = $script:apps[$ak].name; a_key = $ak; b = $script:apps[$bk].name; b_key = $bk; reason = 'same_alphanumeric_key' })
    } elseif ($ac.Length -ge 4 -and $bc.Length -ge 4 -and ($ac.StartsWith($bc) -or $bc.StartsWith($ac))) {
      [void]$script:aliasCandidates.Add([ordered]@{ a = $script:apps[$ak].name; a_key = $ak; b = $script:apps[$bk].name; b_key = $bk; reason = 'one_name_extends_other' })
    }
  }
}

# ---------------------------------------------------------------------------
# 6. Audit data & outputs
# ---------------------------------------------------------------------------
function Get-LinkStatusCounts($apps) {
  $h = [ordered]@{}
  foreach ($r in $apps) { if (-not $h.Contains($r.link_status)) { $h[$r.link_status] = 0 }; $h[$r.link_status]++ }
  return $h
}
function Get-RecordTypeCounts($apps) {
  $h = [ordered]@{}
  foreach ($r in $apps) { if (-not $h.Contains($r.record_type)) { $h[$r.record_type] = 0 }; $h[$r.record_type]++ }
  return $h
}
function Get-VerificationCounts($apps) {
  $h = [ordered]@{}
  foreach ($r in $apps) { if (-not $h.Contains($r.verification_status)) { $h[$r.verification_status] = 0 }; $h[$r.verification_status]++ }
  return $h
}

$dupApps = @($appsOut | Where-Object { $_.audit_flags -contains 'duplicate_occurrences' } | Sort-Object { -($_.occurrences | Where-Object { $_.source -eq 'md' -and $_.kind -in @('table_row','bullet') }).Count } )
$dupSummary = @()
foreach ($r in $dupApps) {
  $mdCount = @($r.occurrences | Where-Object { $_.source -eq 'md' -and $_.kind -in @('table_row','bullet') }).Count
  $dupSummary += [ordered]@{ id = $r.id; name = $r.name; md_occurrences = $mdCount; sections = @($r.catalog_sections) }
}

$tablesSummary = @()
foreach ($t in $mdTables) {
  $tablesSummary += [ordered]@{ section = $t.section; h1 = $t.h1; h2 = $t.h2; type = $t.type; md_line = $t.line; header = $t.header; row_count = $t.rows.Count }
}

# Duplicate rows inside the same section (same project listed twice in one table/bullet list)
$withinSectionDups = New-Object System.Collections.ArrayList
foreach ($r in $appsOut) {
  $rows = @($r.occurrences | Where-Object { $_.source -eq 'md' -and $_.kind -in @('table_row', 'bullet') })
  foreach ($g in ($rows | Group-Object { $_.section } | Where-Object { $_.Count -gt 1 })) {
    [void]$withinSectionDups.Add([ordered]@{ id = $r.id; name = $r.name; section = $g.Name; count = $g.Count; lines = @($g.Group | ForEach-Object { $_.line }) })
  }
}

# Apps that are literally repeated in the catalog tables/bullets (excluding section 5 name-list mentions)
$tableDupApps = @($appsOut | Where-Object { @($_.occurrences | Where-Object { $_.source -eq 'md' -and $_.kind -in @('table_row', 'bullet') }).Count -gt 1 } | ForEach-Object {
  $cnt = @($_.occurrences | Where-Object { $_.source -eq 'md' -and $_.kind -in @('table_row', 'bullet') }).Count
  $secRows = @($_.occurrences | Where-Object { $_.source -eq 'md' -and $_.kind -in @('table_row', 'bullet') } | ForEach-Object { $_.section })
  [ordered]@{ id = $_.id; name = $_.name; md_table_or_bullet_occurrences = $cnt; sections = @($secRows) }
})
$tableDupApps = @($tableDupApps | Sort-Object { -$_.md_table_or_bullet_occurrences }, { $_.name })
$tableDupSummary = [ordered]@{
  apps_with_repeated_table_or_bullet_occurrences = $tableDupApps.Count
  by_occurrence_count = @($tableDupApps | Group-Object { $_.md_table_or_bullet_occurrences } | Sort-Object { [int]$_.Name } | ForEach-Object { [ordered]@{ occurrences = [int]$_.Name; apps = $_.Count } })
  top = @($tableDupApps | Select-Object -First 15)
}

# XLSX column A formats
$xlsxCol0Formats = [ordered]@{}
foreach ($r in $xlsxRows) { $f = $r.xlsx_col0_format; if (-not $xlsxCol0Formats.Contains($f)) { $xlsxCol0Formats[$f] = 0 }; $xlsxCol0Formats[$f]++ }

$flagsCounts = [ordered]@{}
foreach ($r in $appsOut) { foreach ($f in $r.audit_flags) { if (-not $flagsCounts.Contains($f)) { $flagsCounts[$f] = 0 }; $flagsCounts[$f]++ } }
$reviewCounts = [ordered]@{}
foreach ($r in $appsOut) { foreach ($f in $r.review_flags) { if (-not $reviewCounts.Contains($f)) { $reviewCounts[$f] = 0 }; $reviewCounts[$f]++ } }

$audit = [ordered]@{
  generated_at = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
  source_date = $sourceDate
  inputs = [ordered]@{
    md = [ordered]@{ file = 'Rust_Windows_10_11_Catalog_Edition_2/Rust_Windows_10_11_Research_Catalog_Edition_2.md'; lines = $lines.Count; sha256 = (Get-Sha256 $mdPath) }
    xlsx = [ordered]@{ file = 'Rust_Windows_10_11_Catalog_Edition_2/Rust_Windows_10_11_Catalog.xlsx'; sheet = 'Каталог'; data_rows = $xlsxRows.Count; header = $xlsxHeader; sha256 = (Get-Sha256 $xlsxPath) }
  }
  md_tables = $tablesSummary
  md_table_data_rows = $script:mdTableRowCount
  md_table_rows_by_section = $script:mdTableRowsBySection
  xlsx_rows = $xlsxRows.Count
  xlsx_unmatched_rows = @($script:unmatchedXlsx)
  md_rows_without_xlsx = @($script:mdRowsWithoutXlsx)
  md_vs_xlsx_differences = @($script:xlsxMdDiffs)
  cell_count_mismatches = @($script:cellCountMismatches)
  malformed_md_links = @($script:malformedLinks)
  exceptions_rows = @($script:exceptionsRows)
  bullets_1_2_count = $bullets12.Count
  groups_2_2_count = $groups22.Count
  unmatched_2_2_names = @($script:unmatched22)
  ecosystem_4_2_count = $eco42.Count
  section5 = [ordered]@{
    total_names = $script:sec5TotalNames
    unique_keys = $script:sec5UniqueKeys.Count
    new_apps_from_section5 = $script:sec5NewFromList
    multi_group_names = @($script:sec5MultiGroup)
  }
  totals = [ordered]@{
    unique_records = $appsOut.Count
    record_types = (Get-RecordTypeCounts $appsOut)
    verification_status = (Get-VerificationCounts $appsOut)
    link_status = (Get-LinkStatusCounts $appsOut)
    audit_flags = $flagsCounts
    review_flags_heuristic = $reviewCounts
  }
  xlsx_col0_formats = $xlsxCol0Formats
  within_section_duplicates = @($withinSectionDups)
  repeated_table_or_bullet_occurrences = $tableDupSummary
  duplicates = $dupSummary
  alias_candidates = @($script:aliasCandidates | Sort-Object { $_.a }, { $_.b })
  applied_aliases = $script:aliases
}

New-Item -ItemType Directory -Force -Path $outDir | Out-Null

$catalogOut = [ordered]@{
  schema_version = '0.1.0-draft'
  catalog_version = 'edition-2-stage0-draft'
  generated_at = $audit.generated_at
  source_date = $sourceDate
  target = [ordered]@{ win10_minimum_planned = '22H2'; win11 = 'supported'; architecture_priority = @('x64') }
  notes = 'Stage 0 draft import of the Edition 2 catalog. All normalized classifications are unverified (see verification_status, audit_flags, review_flags). Raw source rows are preserved in occurrences.'
  stats = [ordered]@{
    records = $appsOut.Count
    record_types = $audit.totals.record_types
    verification_status = $audit.totals.verification_status
    link_status = $audit.totals.link_status
  }
  apps = @($appsOut)
}

Write-JsonFile (Join-Path $outDir 'audit-data.json') $audit
Write-JsonFile (Join-Path $outDir 'apps.json') $catalogOut

# sources.json: manifest of Stage 0 inputs (hashes for reproducibility / tamper check)
$inputFiles = @(
  @{ path = 'TECHNICAL_SPEC_RUST_WINDOWS_APP_HUB.md'; role = 'technical_specification'; format = 'markdown'; description = 'ТЗ App Hub v1.0 (основной документ)' },
  @{ path = 'Rust_Windows_10_11_Catalog_Edition_2/Rust_Windows_10_11_Research_Catalog_Edition_2.md'; role = 'catalog_primary_text'; format = 'markdown'; description = 'Полный текст каталога редакции 2 (основной источник импорта)' },
  @{ path = 'Rust_Windows_10_11_Catalog_Edition_2/Rust_Windows_10_11_Catalog.xlsx'; role = 'catalog_table'; format = 'xlsx'; description = 'Таблица каталога (лист «Каталог», 310 строк данных; лист «Легенда»)' },
  @{ path = 'Rust_Windows_10_11_Catalog_Edition_2/Rust_Windows_10_11_Catalog.docx'; role = 'catalog_rendered_copy'; format = 'docx'; description = 'Редактируемая копия каталога (не источник импорта; сверена с MD/XLSX в verify-copies.ps1)' },
  @{ path = 'Rust_Windows_10_11_Catalog_Edition_2/Rust_Windows_10_11_Catalog.pdf'; role = 'catalog_rendered_copy'; format = 'pdf'; description = 'PDF-копия каталога для чтения/печати (не источник импорта; проверка только на присутствие имён, автоматическая сверка не выполнялась)' },
  @{ path = 'Rust_Windows_10_11_Catalog_Edition_2/Rust_Windows_10_11_Catalog.html'; role = 'catalog_rendered_copy'; format = 'html'; description = 'Автономная HTML-таблица с поиском (не источник импорта; сверена с XLSX в verify-copies.ps1)' },
  @{ path = 'Rust_Windows_10_11_Catalog_Edition_2/README_Rust_Catalog_Package.txt'; role = 'catalog_readme'; format = 'text'; description = 'Описание комплекта редакции 2 и оговорка о характере проверки' }
)
$sourcesList = New-Object System.Collections.ArrayList
foreach ($f in $inputFiles) {
  $full = Join-Path $Root ($f.path -replace '/', '\')
  $fi = Get-Item -LiteralPath $full
  [void]$sourcesList.Add([ordered]@{
    path = $f.path
    role = $f.role
    format = $f.format
    description = $f.description
    bytes = $fi.Length
    sha256 = (Get-Sha256 $full)
  })
}
$sourcesOut = [ordered]@{
  schema_version = '0.1.0-draft'
  generated_at = $audit.generated_at
  catalog_edition = 'Rust Windows 10/11 Catalog — Edition 2'
  catalog_date = $sourceDate
  stage = 'stage0-audit'
  imports_from = @('Rust_Windows_10_11_Catalog_Edition_2/Rust_Windows_10_11_Research_Catalog_Edition_2.md', 'Rust_Windows_10_11_Catalog_Edition_2/Rust_Windows_10_11_Catalog.xlsx')
  network_sources = @()
  network_note = 'Этап 0 не использует сеть. Список разрешённых сетевых источников для загрузки метаданных/пакетов будет сформирован на этапе 3 после отдельного согласования.'
  inputs = @($sourcesList)
}
Write-JsonFile (Join-Path $outDir 'sources.json') $sourcesOut

Write-Host ('records: ' + $appsOut.Count)
Write-Host ('md table data rows: ' + $script:mdTableRowCount + ' (+ exceptions ' + $script:exceptionsRows.Count + '); xlsx rows: ' + $xlsxRows.Count + '; xlsx unmatched: ' + $script:unmatchedXlsx.Count + '; md without xlsx: ' + $script:mdRowsWithoutXlsx.Count + '; md/xlsx diffs: ' + $script:xlsxMdDiffs.Count)
Write-Host ('unmatched 2.2 names: ' + $script:unmatched22.Count + '; malformed links: ' + $script:malformedLinks.Count + '; cell mismatches: ' + $script:cellCountMismatches.Count)
Write-Host ('alias candidates: ' + $script:aliasCandidates.Count + '; section5 total/unique/new: ' + $script:sec5TotalNames + '/' + $script:sec5UniqueKeys.Count + '/' + $script:sec5NewFromList)
