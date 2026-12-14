# Packs the Windows app as a zip. Run from the repo root after `cargo build --release --locked` in
# linux/, with GTK 4 from gvsbuild unpacked at C:\gtk-build\gtk\x64\release (see release.yml):
#   pwsh -File linux/windows/package.ps1 -Version 0.2.8 -Out dist
# Writes dist\OpenBoard-<version>-windows-x86_64.zip: the exe, GTK's DLLs and data, install.ps1.
param(
    [Parameter(Mandatory)][string]$Version,
    [string]$Out = 'dist'
)
$ErrorActionPreference = 'Stop'
$here = $PSScriptRoot
$linux = Split-Path $here
$root = Split-Path $linux
$gtk = 'C:\gtk-build\gtk\x64\release'
$stage = Join-Path $Out 'OpenBoard'

Remove-Item -Recurse -Force $stage -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $stage | Out-Null
Copy-Item "$linux\target\release\openboard.exe" $stage
Copy-Item "$here\install.ps1", "$root\LICENSE", "$linux\fonts\Inter-LICENSE.txt" $stage
Copy-Item "$root\site\shared\icons\columns-dark.png" (Join-Path $stage 'openboard.png')

# GTK's DLLs, beside the exe (the exe's folder is searched first).
Copy-Item "$gtk\bin\*.dll" $stage

# PNG/SVG loaders, fontconfig's config, GSettings schemas, the Adwaita icons.
$loaders = Join-Path $stage 'lib\gdk-pixbuf-2.0\2.10.0'
New-Item -ItemType Directory -Force $loaders, (Join-Path $stage 'share\glib-2.0'), (Join-Path $stage 'share\icons') | Out-Null
Copy-Item -Recurse "$gtk\lib\gdk-pixbuf-2.0\2.10.0\loaders" "$loaders\"
Copy-Item -Recurse "$gtk\etc" $stage
Copy-Item -Recurse "$gtk\share\glib-2.0\schemas" (Join-Path $stage 'share\glib-2.0')
Copy-Item -Recurse "$gtk\share\icons\Adwaita" (Join-Path $stage 'share\icons')

# The loader cache names each loader by path. Write it with a placeholder that install.ps1
# replaces with the install folder.
$cacheText = (& "$gtk\bin\gdk-pixbuf-query-loaders.exe" (Get-ChildItem "$loaders\loaders\*.dll" | ForEach-Object FullName)) -join "`n"
if ($LASTEXITCODE -ne 0) { throw 'gdk-pixbuf-query-loaders failed' }
$abs = (Resolve-Path $stage).Path
$text = $cacheText.Replace($abs.Replace('\', '/'), '@APPDIR@').Replace($abs, '@APPDIR@')
if ($text -notmatch '@APPDIR@') { throw 'loaders.cache names no loader in the package' }
[IO.File]::WriteAllText((Join-Path $loaders 'loaders.cache'), $text + "`n")

$zip = Join-Path $Out "OpenBoard-$Version-windows-x86_64.zip"
Remove-Item $zip -ErrorAction SilentlyContinue
Compress-Archive -Path $stage -DestinationPath $zip
Copy-Item $zip (Join-Path $Out 'OpenBoard-windows-x86_64.zip') -Force
Write-Host "packed $zip ($([math]::Round((Get-Item $zip).Length / 1MB)) MB)"
