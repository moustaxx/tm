$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"

$vsPath = & $vswhere -latest -products * -property installationPath

if (-not $vsPath) {
    throw "Visual Studio installation not found. Please ensure Visual Studio is installed."
}

$devShell = Join-Path $vsPath "Common7\Tools\Launch-VsDevShell.ps1"

& $devShell -Arch amd64 -HostArch amd64 -SkipAutomaticLocation