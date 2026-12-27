$ErrorActionPreference = 'Stop'
$Version = '2.0.0-dev.3.10'
$Root = Split-Path -Parent $PSScriptRoot
$Target = Join-Path $Root 'gltf-validator'
New-Item -ItemType Directory -Force -Path $Target | Out-Null

foreach ($Asset in @('module.mjs', 'gltf_validator.dart.js', 'LICENSE', 'NOTICES')) {
  $Destination = Join-Path $Target $Asset
  $Downloaded = $false
  foreach ($Cdn in @('https://cdn.jsdelivr.net/npm', 'https://unpkg.com')) {
    try {
      $Uri = "$Cdn/gltf-validator@$Version/$Asset"
      Invoke-WebRequest -Uri $Uri -OutFile $Destination -UseBasicParsing -TimeoutSec 30
      if ((Get-Item -LiteralPath $Destination).Length -lt 80) { throw "Downloaded $Asset is unexpectedly small." }
      $Downloaded = $true
      break
    } catch {
      Remove-Item -LiteralPath $Destination -Force -ErrorAction SilentlyContinue
      Write-Warning ("Could not fetch {0}: {1}" -f $Cdn, $_.Exception.Message)
    }
  }
  if (-not $Downloaded) { throw "Unable to install Khronos Validator asset: $Asset" }
}
$Entry = Get-Content -LiteralPath (Join-Path $Target 'module.mjs') -Raw
if ($Entry -notmatch 'gltf_validator\.dart\.js') { throw 'Khronos module entry point failed validation.' }
if ((Get-Item -LiteralPath (Join-Path $Target 'gltf_validator.dart.js')).Length -lt 200000) { throw 'Khronos runtime failed its size check.' }
Set-Content -LiteralPath (Join-Path $Target 'package.json') -Value '{"type":"commonjs"}' -Encoding ASCII
Write-Host "Khronos glTF Validator $Version installed to $Target"
