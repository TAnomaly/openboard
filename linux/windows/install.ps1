# Installs OpenBoard for this user: the app goes to %LOCALAPPDATA%\Programs\OpenBoard, the
# `openboard` command goes on your PATH, and a Start menu shortcut is added. No admin rights needed.
#   powershell -ExecutionPolicy Bypass -File .\install.ps1
$ErrorActionPreference = 'Stop'
$src = $PSScriptRoot
$dest = Join-Path $env:LOCALAPPDATA 'Programs\OpenBoard'

if ($src -ne $dest) {
    New-Item -ItemType Directory -Force $dest | Out-Null
    Copy-Item -Path (Join-Path $src '*') -Destination $dest -Recurse -Force
}

# GTK finds its PNG loaders through this file; it names them by the folder they're in.
$cache = Join-Path $dest 'lib\gdk-pixbuf-2.0\2.10.0\loaders.cache'
if (Test-Path $cache) {
    $text = [IO.File]::ReadAllText($cache).Replace('@APPDIR@', $dest.Replace('\', '/'))
    [IO.File]::WriteAllText($cache, $text)
}

$user = [Environment]::GetEnvironmentVariable('Path', 'User')
if (-not $user) { $user = '' }
if (($user -split ';') -notcontains $dest) {
    [Environment]::SetEnvironmentVariable('Path', (($user.TrimEnd(';') + ';' + $dest).TrimStart(';')), 'User')
}

$shell = New-Object -ComObject WScript.Shell
$link = $shell.CreateShortcut((Join-Path ([Environment]::GetFolderPath('Programs')) 'OpenBoard.lnk'))
$link.TargetPath = Join-Path $dest 'openboard.exe'
$link.WorkingDirectory = $dest
$link.IconLocation = Join-Path $dest 'openboard.exe'
$link.Save()

Write-Host "Installed OpenBoard to $dest"
Write-Host 'Open it from the Start menu. New terminals can run: openboard'
