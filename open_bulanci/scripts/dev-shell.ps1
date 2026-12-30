if ($env:OS -ne 'Windows_NT' -or ($env:VSCMD_VER -and $env:VSCMD_ARG_TGT_ARCH -eq 'x64')) {
    return
}

function Import-BulanciBuildEnvironment {
    $locator = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (-not (Test-Path -LiteralPath $locator)) {
        return
    }
    $install = & $locator -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath |
        Select-Object -First 1
    if (-not $install) {
        throw 'Install Visual Studio Build Tools with Desktop development with C++.'
    }
    $setup = Join-Path $install 'VC\Auxiliary\Build\vcvars64.bat'
    $variables = & $env:ComSpec /d /s /c "`"`"$setup`" >nul && set`""
    if ($LASTEXITCODE -ne 0) {
        throw "Cannot initialize the Visual C++ build environment from $setup."
    }
    foreach ($line in $variables) {
        if ($line -match '^([^=]+)=(.*)$') {
            Set-Item -LiteralPath ("env:" + $Matches[1]) -Value $Matches[2]
        }
    }
}

Import-BulanciBuildEnvironment
