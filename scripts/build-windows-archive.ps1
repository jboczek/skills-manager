param([Parameter(Mandatory)][string]$Tag)

$ErrorActionPreference = 'Stop'
if ($Tag -cnotmatch '^v\d+\.\d+\.\d+$') { throw "Invalid release tag: $Tag" }
$target = 'x86_64-pc-windows-msvc'
cargo build --locked --release --target $target
if ($LASTEXITCODE -ne 0) { throw 'Release build failed' }

$null = New-Item -ItemType Directory -Path dist -Force
$archive = "dist/skills-manager-$Tag-$target.zip"
# Use a fixed entry order and timestamps so a rebuild can match an existing draft.
Add-Type -AssemblyName System.IO.Compression.FileSystem
$zip = [IO.Compression.ZipFile]::Open($archive, [IO.Compression.ZipArchiveMode]::Update)
try {
    foreach ($path in @('LICENSE', 'README.md', "target/$target/release/skills-manager.exe")) {
        $entry = [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip, $path, (Split-Path -Leaf $path))
        $entry.LastWriteTime = [DateTimeOffset]::new(2000, 1, 1, 0, 0, 0, [TimeSpan]::Zero)
    }
} finally {
    $zip.Dispose()
}
& "$PSScriptRoot/verify-windows-archive.ps1" -Archive $archive -Version ($Tag.Substring(1))
