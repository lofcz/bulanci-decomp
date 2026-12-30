param(
    [ValidateSet('debug', 'release')]
    [string]$Profile = 'release'
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$arguments = @((Join-Path $root 'web/build_wasm.py'))
if ($Profile -eq 'debug') {
    $arguments += '--debug'
}
& python @arguments
if ($LASTEXITCODE -ne 0) {
    throw "Web build failed (exit $LASTEXITCODE)"
}
