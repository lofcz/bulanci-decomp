param(
    [ValidateRange(1, 65535)]
    [int]$Port = 8765,
    [ValidateSet('debug', 'release')]
    [string]$Profile = 'release'
)

$ErrorActionPreference = 'Stop'
& (Join-Path $PSScriptRoot 'build-web.ps1') -Profile $Profile

$root = Split-Path -Parent $PSScriptRoot
$site = Resolve-Path (Join-Path $root '../build/rust/wasm/site')
$url = "http://127.0.0.1:$Port"
$size = (Get-Item (Join-Path $site 'bulanci_client_bg.wasm')).Length

function Test-BulanciWebServer {
    try {
        $response = Invoke-WebRequest -UseBasicParsing -Method Head -Uri "$url/bulanci_client_bg.wasm" -TimeoutSec 2
        return [long]($response.Headers['Content-Length'] | Select-Object -First 1) -eq $size
    }
    catch {
        return $false
    }
}

if (Test-BulanciWebServer) {
    Write-Host "Serving the updated build at $url"
    return
}

$options = @{
    FilePath = 'python'
    ArgumentList = @('-m', 'http.server', "$Port", '--bind', '127.0.0.1')
    WorkingDirectory = $site.Path
    PassThru = $true
}
if ($env:OS -eq 'Windows_NT') {
    $options.WindowStyle = 'Hidden'
}
$server = Start-Process @options
for ($attempt = 0; $attempt -lt 50; $attempt++) {
    Start-Sleep -Milliseconds 200
    if ($server.HasExited) {
        throw "The web server exited before listening on $url"
    }
    if (Test-BulanciWebServer) {
        Write-Host "Serving $url (PID $($server.Id))"
        return
    }
}
Stop-Process -Id $server.Id -ErrorAction SilentlyContinue
throw "The web server did not start at $url"
