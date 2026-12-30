param(
    [ValidateSet('debug', 'release')]
    [string]$Profile = 'debug'
)

$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'dev-shell.ps1')
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    $arguments = @('build', '--locked', '-p', 'bulanci_client')
    if ($Profile -eq 'release') {
        $arguments += '--release'
    }
    & cargo @arguments
    if ($LASTEXITCODE -ne 0) {
        throw "Native build failed (exit $LASTEXITCODE)"
    }
}
finally {
    Pop-Location
}
