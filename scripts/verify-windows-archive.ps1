param(
    [Parameter(Mandatory)][string]$Archive,
    [Parameter(Mandatory)][string]$Version
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.IO.Compression.FileSystem
$zip = [IO.Compression.ZipFile]::OpenRead((Resolve-Path -LiteralPath $Archive).Path)
try {
    $entries = ($zip.Entries.FullName | Sort-Object) -join ','
    if ($entries -cne 'LICENSE,README.md,skills-manager.exe') {
        throw "Unexpected ZIP entries: $entries"
    }
    $directory = New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid()))
    [IO.Compression.ZipFileExtensions]::ExtractToDirectory($zip, $directory.FullName)
    $binary = Join-Path $directory.FullName 'skills-manager.exe'
    $reader = [IO.BinaryReader]::new([IO.File]::OpenRead($binary))
    try {
        if ($reader.ReadUInt16() -ne 0x5a4d) { throw 'Missing DOS signature' }
        $reader.BaseStream.Position = 0x3c
        $reader.BaseStream.Position = $reader.ReadUInt32()
        if ($reader.ReadUInt32() -ne 0x4550 -or $reader.ReadUInt16() -ne 0x8664) {
            throw 'Expected an x64 PE binary'
        }
    } finally {
        $reader.Dispose()
    }

    $output = & $binary --version
    if ($LASTEXITCODE -ne 0 -or $output -cne "skills-manager $Version") {
        throw "Unexpected executable version: $output"
    }
    $env:SKILLS_MANAGER_CONFIG = Join-Path $directory.FullName 'config.toml'
    $output = & $binary config path
    if ($LASTEXITCODE -ne 0 -or $output -cne $env:SKILLS_MANAGER_CONFIG) {
        throw "Unexpected config path: $output"
    }
} finally {
    $zip.Dispose()
    if ($directory) { Remove-Item -LiteralPath $directory.FullName -Recurse -Force }
}
