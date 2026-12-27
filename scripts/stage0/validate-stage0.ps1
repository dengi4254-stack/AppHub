<#
.SYNOPSIS
  Stage 0 validator: checks catalog/apps.json against catalog/schema.json
  (a practical subset of JSON Schema draft 2020-12) plus semantic invariants.

  Run:
    powershell -NoProfile -ExecutionPolicy Bypass -File scripts\stage0\validate-stage0.ps1
#>
[CmdletBinding()]
param(
  [string]$Root = ''
)
$ErrorActionPreference = 'Stop'
if ([string]::IsNullOrWhiteSpace($Root)) { $Root = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path }

$schemaPath = Join-Path $Root 'catalog\schema.json'
$appsPath   = Join-Path $Root 'catalog\apps.json'
$auditPath  = Join-Path $Root 'catalog\audit-data.json'
$sourcesPath = Join-Path $Root 'catalog\sources.json'

$schema = Get-Content -LiteralPath $schemaPath -Raw -Encoding UTF8 | ConvertFrom-Json
$doc    = Get-Content -LiteralPath $appsPath -Raw -Encoding UTF8 | ConvertFrom-Json

$script:errors = New-Object System.Collections.ArrayList

function Add-Err([string]$Path, [string]$Message) {
  [void]$script:errors.Add(('{0}: {1}' -f $Path, $Message))
}

function Resolve-JsonPointer($RootObj, [string]$Ref) {
  $node = $RootObj
  $parts = ($Ref -replace '^#/', '') -split '/'
  foreach ($p in $parts) {
    $prop = $node.PSObject.Properties[$p]
    if ($null -eq $prop) { throw ('Cannot resolve $ref ' + $Ref + ' at segment ' + $p) }
    $node = $prop.Value
  }
  return $node
}

function Get-JsonType($Value) {
  if ($null -eq $Value) { return 'null' }
  if ($Value -is [bool]) { return 'boolean' }
  if ($Value -is [string]) { return 'string' }
  if ($Value -is [int] -or $Value -is [long] -or $Value -is [int16] -or $Value -is [byte]) { return 'integer' }
  if ($Value -is [double] -or $Value -is [decimal] -or $Value -is [single]) {
    if ([Math]::Floor($Value) -eq $Value) { return 'integer' } else { return 'number' }
  }
  if ($Value -is [System.Collections.IList]) { return 'array' }
  if ($Value -is [System.Management.Automation.PSCustomObject]) { return 'object' }
  if ($Value -is [System.Collections.IDictionary]) { return 'object' }
  return 'unknown'
}

function Test-Value($Value, $Node, [string]$Path) {
  if ($null -eq $Node) { return }
  if ($Node.PSObject.Properties['$ref']) {
    $resolved = Resolve-JsonPointer $schema $Node.'$ref'
    Test-Value $Value $resolved $Path
    return
  }
  $jt = Get-JsonType $Value

  if ($Node.PSObject.Properties['type']) {
    $allowed = @()
    if ($Node.type -is [string]) { $allowed = @($Node.type) } else { $allowed = @($Node.type) }
    $ok = $false
    foreach ($t in $allowed) {
      if ($t -eq $jt) { $ok = $true }
      if ($t -eq 'number' -and $jt -eq 'integer') { $ok = $true }
      if ($t -eq 'integer' -and $jt -eq 'integer') { $ok = $true }
    }
    if (-not $ok) {
      Add-Err $Path ("type mismatch: expected [" + ($allowed -join ', ') + "], got " + $jt)
      return
    }
  }

  if ($Node.PSObject.Properties['enum']) {
    $vals = @($Node.enum)
    $found = $false
    foreach ($e in $vals) { if ($e -eq $Value -and (($e -is [string]) -eq ($Value -is [string]))) { $found = $true; break } }
    if (-not $found) { Add-Err $Path ("value '" + [string]$Value + "' is not in enum") }
  }

  if ($jt -eq 'string') {
    if ($Node.PSObject.Properties['minLength']) {
      if ($Value.Length -lt [int]$Node.minLength) { Add-Err $Path ("string shorter than minLength " + $Node.minLength) }
    }
    if ($Node.PSObject.Properties['pattern']) {
      if (-not [regex]::IsMatch($Value, [string]$Node.pattern)) { Add-Err $Path ("string does not match pattern " + $Node.pattern + " : '" + $Value + "'") }
    }
    if ($Node.PSObject.Properties['format']) {
      switch ([string]$Node.format) {
        'date' { if ($Value -notmatch '^\d{4}-\d{2}-\d{2}$') { Add-Err $Path ("bad date format: " + $Value) } }
        'date-time' { if ($Value -notmatch '^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(\.\d+)?(Z|[+-]\d{2}:\d{2})$') { Add-Err $Path ("bad date-time format: " + $Value) } }
        'uri' { if ($Value -notmatch '^[a-zA-Z][a-zA-Z0-9+.-]*:') { Add-Err $Path ("bad uri: " + $Value) } }
      }
    }
  }

  if ($jt -eq 'integer' -or $jt -eq 'number') {
    if ($Node.PSObject.Properties['minimum']) {
      if ($Value -lt $Node.minimum) { Add-Err $Path ("value below minimum " + $Node.minimum) }
    }
  }

  if ($jt -eq 'array') {
    if ($Node.PSObject.Properties['minItems']) {
      if ($Value.Count -lt [int]$Node.minItems) { Add-Err $Path ("array has fewer than minItems " + $Node.minItems) }
    }
    if ($Node.PSObject.Properties['items']) {
      for ($i = 0; $i -lt $Value.Count; $i++) {
        Test-Value $Value[$i] $Node.items ("$Path[$i]")
      }
    }
  }

  if ($jt -eq 'object') {
    $present = @($Value.PSObject.Properties.Name)
    if ($Node.PSObject.Properties['required']) {
      foreach ($req in @($Node.required)) {
        if ($present -notcontains [string]$req) { Add-Err $Path ("missing required property '" + $req + "'") }
      }
    }
    $declared = @()
    if ($Node.PSObject.Properties['properties']) {
      foreach ($p in $Node.PSObject.Properties['properties'].Value.PSObject.Properties) {
        $declared += $p.Name
        if ($present -contains $p.Name) {
          Test-Value $Value.($p.Name) $p.Value ("$Path." + $p.Name)
        }
      }
    }
    if ($Node.PSObject.Properties['additionalProperties'] -and ($Node.additionalProperties -eq $false)) {
      foreach ($name in $present) {
        if ($declared -notcontains $name) { Add-Err $Path ("additional property not allowed: '" + $name + "'") }
      }
    }
  }
}

# --- 1. JSON Schema subset validation ---
Test-Value $doc $schema '$'

# --- 2. Semantic invariants ---
$ids = New-Object System.Collections.Generic.HashSet[string]
$apps = @($doc.apps)
for ($i = 0; $i -lt $apps.Count; $i++) {
  $a = $apps[$i]
  $p = "apps[$i]($($a.id))"
  if (-not $ids.Add([string]$a.id)) { Add-Err $p 'duplicate id' }
  if ($a.link_status -eq 'repository') {
    if ([string]::IsNullOrWhiteSpace([string]$a.repository)) { Add-Err $p 'link_status=repository but repository is null' }
    if ([string]$a.releases -ne ([string]$a.repository + '/releases')) { Add-Err $p 'releases must be repository + /releases' }
  } else {
    if ($null -ne $a.repository) { Add-Err $p ('repository must be null when link_status=' + $a.link_status) }
  }
  if (@($a.occurrences).Count -lt 1) { Add-Err $p 'no occurrences' }
  if ($a.record_type -eq 'candidate_name' -and $a.verification_status -ne 'name_only') { Add-Err $p 'candidate_name must have verification_status=name_only' }
  if ($a.record_type -ne 'candidate_name' -and $a.verification_status -eq 'name_only') { Add-Err $p 'name_only verification only for candidate_name' }
  if ($a.license -ne 'unknown' -and @($a.license_tokens).Count -eq 0) { Add-Err $p 'license set but license_tokens empty' }
  if ($a.license -eq 'unknown' -and @($a.license_tokens).Count -gt 0) { Add-Err $p 'license unknown but license_tokens not empty' }
}

# --- 3. Cross-file consistency (audit-data.json / sources.json) ---
if (Test-Path -LiteralPath $auditPath) {
  $audit = Get-Content -LiteralPath $auditPath -Raw -Encoding UTF8 | ConvertFrom-Json
  if ([int]$audit.totals.unique_records -ne $apps.Count) { Add-Err 'audit-data.json' ('unique_records mismatch: ' + $audit.totals.unique_records + ' vs ' + $apps.Count) }
}
if (Test-Path -LiteralPath $sourcesPath) {
  $src = Get-Content -LiteralPath $sourcesPath -Raw -Encoding UTF8 | ConvertFrom-Json
  foreach ($inp in @($src.inputs)) {
    $full = Join-Path $Root ($inp.path -replace '/', '\')
    if (-not (Test-Path -LiteralPath $full)) { Add-Err 'sources.json' ('input file missing: ' + $inp.path); continue }
    $sha = [System.Security.Cryptography.SHA256]::Create()
    $fs = [System.IO.File]::OpenRead($full)
    try { $hash = ([System.BitConverter]::ToString($sha.ComputeHash($fs)) -replace '-', '').ToLowerInvariant() } finally { $fs.Dispose(); $sha.Dispose() }
    if ($hash -ne $inp.sha256) { Add-Err 'sources.json' ('sha256 mismatch for ' + $inp.path) }
  }
}

if ($script:errors.Count -gt 0) {
  Write-Host ('VALIDATION FAILED: ' + $script:errors.Count + ' issue(s)')
  $script:errors | Select-Object -First 50 | ForEach-Object { Write-Host ('  - ' + $_) }
  exit 1
} else {
  Write-Host ('VALIDATION OK: ' + $apps.Count + ' records, schema subset + semantic checks + cross-file hashes')
  exit 0
}
