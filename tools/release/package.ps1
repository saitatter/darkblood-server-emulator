# SPDX-License-Identifier: AGPL-3.0-only
# Builds the portable release package from target/release and client_hook/steam_api.dll.
#
# The package serves two updaters:
#   - the Rust launcher (emu-launcher-core): DarkBlood-Emulator-<version>-windows-x64-portable.zip,
#     every file under one top-level folder, digests in SHA256SUMS.txt;
#   - the Python launcher of v0.7.0-alpha and earlier: it takes the release's only .zip,
#     strips the top-level folder, reads <zip>.sha256 and restarts DarkBloodLauncher.exe.
#     Shipping the Rust launcher under that name moves those installs onto the Rust build.
param(
    [Parameter(Mandatory = $true)][string]$Tag,
    [string]$OutDir = 'dist'
)
$ErrorActionPreference = 'Stop'

if ($Tag -notmatch '^v\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$') { throw "Tag '$Tag' is not vMAJOR.MINOR.PATCH[-pre]." }
$version = $Tag.Substring(1)
$cargoVersion = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"$' | Select-Object -First 1).Matches[0].Groups[1].Value
if ($cargoVersion -ne $version) { throw "Tag $Tag does not match the workspace version $cargoVersion." }

$package = "DarkBlood-Emulator-$version-windows-x64-portable"
$folder = "DarkBlood-Emulator-$Tag"
$stage = Join-Path $OutDir 'stage'
$root = Join-Path $stage $folder
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
New-Item -ItemType Directory -Force -Path $root, "$root/client_hook", "$root/docs" | Out-Null

Copy-Item target/release/darkblood-launcher.exe "$root/DarkBloodLauncher.exe"
Copy-Item target/release/darkblood-server.exe, target/release/darkblood-tools.exe $root
Copy-Item client_hook/steam_api.dll "$root/client_hook/"
Copy-Item LICENSE, NOTICE.md $root
Copy-Item docs/GM_COMMANDS.md "$root/docs/"
# Only tracked files: a local checkout also holds ignored, extracted game data.
foreach ($file in @(git ls-files assets docs/gm_ids)) {
    $dest = Join-Path $root $file
    New-Item -ItemType Directory -Force -Path (Split-Path $dest) | Out-Null
    Copy-Item -LiteralPath $file $dest
}

# Same log format the launcher parses, with the release tag on the first line.
$previous = git describe --tags --match "v[0-9]*" --abbrev=0 "HEAD^" 2>$null
$range = if ($LASTEXITCODE -eq 0) { "$previous..HEAD" } else { "HEAD" }
$entries = @(git -c i18n.logOutputEncoding=UTF-8 log --no-merges -n 400 --date=short '--format=%h%x1f%ad%x1f%an%x1f%s' $range)
if ($LASTEXITCODE -ne 0) { throw "Could not generate the release changelog." }
$utf8 = New-Object System.Text.UTF8Encoding($false)
[IO.File]::WriteAllText((Join-Path (Resolve-Path $root) 'release_changelog.txt'), ((@($Tag) + $entries) -join "`n") + "`n", $utf8)

$zip = Join-Path $OutDir "$package.zip"
if (Test-Path $zip) { Remove-Item -Force $zip }
# ZipArchive directly: Windows PowerShell's Compress-Archive writes backslash entry names.
Add-Type -AssemblyName System.IO.Compression, System.IO.Compression.FileSystem
$rootFull = (Resolve-Path $root).Path
$archive = [IO.Compression.ZipFile]::Open((Join-Path (Resolve-Path $OutDir) "$package.zip"), 'Create')
try {
    foreach ($item in Get-ChildItem -LiteralPath $rootFull -Recurse -File) {
        $entry = "$folder/" + $item.FullName.Substring($rootFull.Length + 1).Replace('\', '/')
        [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($archive, $item.FullName, $entry, 'Optimal')
    }
} finally {
    $archive.Dispose()
}
$hash = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLowerInvariant()
$line = "$hash  $package.zip"
$line | Set-Content -LiteralPath "$zip.sha256" -Encoding ascii
$line | Set-Content -LiteralPath (Join-Path $OutDir 'SHA256SUMS.txt') -Encoding ascii
Remove-Item -Recurse -Force $stage
Write-Output "Packaged $zip ($hash)"
