#requires -Version 5.1
<#
.SYNOPSIS
  Interactive helper: extract the Europe CUSA35792 v1.00 base PKG, merge the v1.05 update PKG,
  and save the ready-to-play dump for the Unicorn Overlord Europe launcher.

.DESCRIPTION
  Prompts for the base game PKG and update PKG if they are not passed as parameters.
  Uses the bundled Orbis CLI (third_party\orbis in the repository, tools\orbis in the release).
  The merged dump is validated against the supported Europe CUSA35792 v01.05 build.

.EXAMPLE
  .\scripts\prepare-game.ps1
  .\scripts\prepare-game.ps1 -BasePkg "D:\PKG\base.pkg" -UpdatePkg "D:\PKG\update.pkg" -OutputDir "D:\Games\CUSA35792-base"
#>
[CmdletBinding()]
param(
    [string]$BasePkg,
    [string]$UpdatePkg,
    [string]$OutputDir,
    [switch]$CheckOnly,
    [switch]$Help
)

$ErrorActionPreference = 'Stop'
if (Test-Path variable:PSNativeCommandUseErrorActionPreference) { $PSNativeCommandUseErrorActionPreference = $false }
$ExpectedSha = 'DDB096891AFA19A92F58B4CE4ACB63CDA7E6B7C71390A24EF214BB4CFBE2D02F'
$ExpectedTitle = 'CUSA35792'

if ($Help) {
    Write-Host @"
Unicorn Overlord Europe - prepare game dump from your own PS4 packages

Usage:
  Prepare-Game.cmd
  powershell -ExecutionPolicy Bypass -File scripts\prepare-game.ps1
      [-BasePkg <path-to-v1.00-base.pkg>] [-UpdatePkg <path-to-v1.05-update.pkg>]
      [-OutputDir <folder>] [-CheckOnly] [-Help]

With no parameters the script asks for the base game PKG, the update PKG and an output folder.
Default output: <this folder>\launcher\data\game\CUSA35792-base
Requires about 9 GB of free disk space. Existing non-empty output folders are refused.
"@
    exit 0
}

$scriptRoot = Split-Path -Parent $MyInvocation.MyCommand.Path
$root = (Resolve-Path -LiteralPath (Join-Path $scriptRoot '..')).Path

function Find-Orbis {
    $candidates = @(
        (Join-Path $root 'third_party\orbis\orbis.exe'),
        (Join-Path $root 'tools\orbis\orbis.exe'),
        (Join-Path $root 'tools\orbis\cli\orbis-cli-0.6.0-x86_64-pc-windows-msvc\orbis.exe'),
        (Join-Path $root 'runner\orbis.exe')
    )
    foreach ($c in $candidates) {
        if (Test-Path -LiteralPath $c -PathType Leaf) { return (Resolve-Path -LiteralPath $c).Path }
    }
    $cmd = Get-Command orbis.exe -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    return $null
}

function Test-PkgHeader([string]$Path) {
    try {
        $fs = [System.IO.File]::OpenRead($Path)
        try {
            $buf = New-Object byte[] 4
            $n = $fs.Read($buf, 0, 4)
        } finally { $fs.Close() }
        return ($n -eq 4 -and $buf[0] -eq 0x7f -and $buf[1] -eq 0x43 -and $buf[2] -eq 0x4e -and $buf[3] -eq 0x54)
    } catch { return $false }
}

function Read-PkgPath([string]$Prompt, [string]$Provided) {
    $interactive = [string]::IsNullOrWhiteSpace($Provided)
    $value = $Provided
    while ($true) {
        if ([string]::IsNullOrWhiteSpace($value)) {
            if (-not $interactive) { return $null }
            $value = Read-Host $Prompt
        }
        if (-not [string]::IsNullOrWhiteSpace($value)) {
            $value = $value.Trim().Trim('"').Trim()
        }
        if ([string]::IsNullOrWhiteSpace($value) -or -not (Test-Path -LiteralPath $value -PathType Leaf)) {
            Write-Host "  File not found: $value" -ForegroundColor Red
            if (-not $interactive) { return $null }
            $value = $null
            continue
        }
        $full = (Resolve-Path -LiteralPath $value).Path
        if (-not (Test-PkgHeader $full)) {
            Write-Host "  That is not a PS4 PKG file (unexpected header): $full" -ForegroundColor Red
            if (-not $interactive) { return $null }
            $value = $null
            continue
        }
        return $full
    }
}

function Copy-TextUtf8NoBom([string]$Path, [string]$Text) {
    $dir = Split-Path -Parent $Path
    if ($dir -and -not (Test-Path -LiteralPath $dir)) { New-Item -ItemType Directory -Force -Path $dir | Out-Null }
    [System.IO.File]::WriteAllText($Path, $Text, (New-Object System.Text.UTF8Encoding($false)))
}

$orbis = Find-Orbis
if (-not $orbis) {
    Write-Host 'Orbis CLI was not found. Expected third_party\orbis\orbis.exe (repo) or tools\orbis\orbis.exe (release).' -ForegroundColor Red
    exit 1
}

Write-Host ''
Write-Host '  Unicorn Overlord Europe - prepare dump from your PS4 packages' -ForegroundColor Yellow
Write-Host '  ---------------------------------------------------------------'
Write-Host '  You must own the Europe CUSA35792 base v1.00 PKG and v1.05 update PKG.'
Write-Host '  No game files are downloaded or included by this tool.'
Write-Host ''

$base = Read-PkgPath '  Base game PKG (Europe v1.00, .pkg): ' $BasePkg
if (-not $base) { Write-Host 'A valid base game PKG is required.' -ForegroundColor Red; exit 1 }
$update = Read-PkgPath '  Update PKG (Europe v1.05, .pkg): ' $UpdatePkg
if (-not $update) { Write-Host 'A valid update PKG is required.' -ForegroundColor Red; exit 1 }
if ($base.Equals($update, [System.StringComparison]::OrdinalIgnoreCase)) {
    Write-Host 'The base game PKG and update PKG must be two different files.' -ForegroundColor Red
    exit 1
}

$defaultOut = Join-Path $root 'launcher\data\game\CUSA35792-base'
$interactiveOut = [string]::IsNullOrWhiteSpace($OutputDir)
$outValue = $OutputDir
while ($true) {
    if ([string]::IsNullOrWhiteSpace($outValue)) {
        $answer = Read-Host "  Output folder [$defaultOut]"
        if ([string]::IsNullOrWhiteSpace($answer)) { $outValue = $defaultOut } else { $outValue = $answer.Trim().Trim('"') }
    }
    try {
        $out = [System.IO.Path]::GetFullPath($outValue)
    } catch {
        Write-Host "  Invalid output folder: $outValue" -ForegroundColor Red
        if (-not $interactiveOut) { exit 1 }
        $outValue = $null; continue
    }
    $leaf = [System.IO.Path]::GetFileName($out)
    if ([string]::IsNullOrWhiteSpace($leaf)) {
        Write-Host '  Output folder cannot be a drive root.' -ForegroundColor Red
        if (-not $interactiveOut) { exit 1 }
        $outValue = $null; continue
    }
    $parent = [System.IO.Path]::GetDirectoryName($out)
    $rollback = Join-Path $parent ('.' + $leaf + '.orbis-install')
    $problem = $null
    if (Test-Path -LiteralPath $out) {
        if (-not (Test-Path -LiteralPath $out -PathType Container)) { $problem = "Output path is a file: $out" }
        elseif (@(Get-ChildItem -LiteralPath $out -Force | Select-Object -First 1).Count -gt 0) { $problem = "Output folder already exists and is not empty: $out" }
    }
    if (-not $problem -and (Test-Path -LiteralPath $rollback)) { $problem = "A rollback folder from an earlier extraction exists: $rollback" }
    if ($problem) {
        Write-Host "  $problem" -ForegroundColor Red
        if (-not $interactiveOut) { exit 1 }
        $outValue = $null; continue
    }
    break
}

try {
    $driveRoot = [System.IO.Path]::GetPathRoot($out)
    $drive = New-Object System.IO.DriveInfo($driveRoot)
    $free = $drive.AvailableFreeSpace
    if ($free -lt 9000000000) {
        throw ("Not enough free disk space on {0}: {1:N1} GB free, about 9 GB needed." -f $driveRoot, ($free / 1GB))
    }
} catch [System.ArgumentException] {
    Write-Host '  Could not read free disk space for the output drive; continuing.' -ForegroundColor Yellow
} catch [System.IO.IOException] {
    Write-Host '  Could not read free disk space for the output drive; continuing.' -ForegroundColor Yellow
}

Write-Host ''
Write-Host "  Base PKG:   $base"
Write-Host "  Update PKG: $update"
Write-Host "  Output:     $out"
Write-Host "  Orbis CLI:  $orbis"
Write-Host ''
if ($CheckOnly) {
    Write-Host 'Check passed: inputs, output path and Orbis CLI look ready.' -ForegroundColor Green
    exit 0
}

$existedBefore = Test-Path -LiteralPath $out
$parent = [System.IO.Path]::GetDirectoryName($out)
$rollback = Join-Path $parent ('.' + [System.IO.Path]::GetFileName($out) + '.orbis-install')
$started = $false
try {
    if (-not (Test-Path -LiteralPath $parent)) { New-Item -ItemType Directory -Force -Path $parent | Out-Null }
    $started = $true

    Write-Host '[1/3] Extracting base game PKG (v1.00)...' -ForegroundColor Yellow
    $prevEap = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        & $orbis extract $base --output $out
        $code = $LASTEXITCODE
    } finally { $ErrorActionPreference = $prevEap }
    if ($code -ne 0 -and $code -ne 3) {
        throw "Base PKG extraction failed (Orbis exit code $code)."
    }
    if ($code -eq 3) {
        Write-Host '  Orbis skipped an optional entry (normal for sce_sys\license.info); continuing.' -ForegroundColor DarkYellow
    }
    $sfoPath = Join-Path $out 'sce_sys\param.sfo'
    if (-not (Test-Path -LiteralPath $sfoPath -PathType Leaf)) {
        throw 'The base PKG extracted, but sce_sys\param.sfo is missing. The package may be incomplete or not a PS4 game.'
    }
    $sfoText = [System.Text.Encoding]::ASCII.GetString([System.IO.File]::ReadAllBytes($sfoPath))
    if ($sfoText -notmatch 'CUSA35792') {
        throw 'The base PKG is not Unicorn Overlord Europe (CUSA35792).'
    }
    if ($sfoText -match 'Unicorn_CN\.CPK') {
        throw 'That looks like an Asia (CUSA36381) package, not the Europe CUSA35792 build.'
    }

    Write-Host ''
    Write-Host '[2/3] Installing and merging update PKG (v1.05)...' -ForegroundColor Yellow
    $prevEap = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        & $orbis install $update --base $out --merge
        $icode = $LASTEXITCODE
    } finally { $ErrorActionPreference = $prevEap }
    if ($icode -ne 0) {
        throw "Update PKG install/merge failed (Orbis exit code $icode). Make sure it is the matching Europe CUSA35792 v1.05 update."
    }

    Write-Host ''
    Write-Host '[3/3] Validating merged Europe v01.05 dump...' -ForegroundColor Yellow
    $eboot = Join-Path $out 'eboot.bin'
    if (-not (Test-Path -LiteralPath $eboot -PathType Leaf)) { throw 'Merged dump has no eboot.bin.' }
    $sha = (Get-FileHash -LiteralPath $eboot -Algorithm SHA256).Hash
    if ($sha -ne $ExpectedSha) {
        throw "Merged eboot.bin does not match the supported Europe CUSA35792 v01.05 build (got $sha). Check that the base is v1.00 and the update is the Europe v1.05 package."
    }

    # Select the new dump for the launcher's default state directory.
    $stateDir = Join-Path $root 'launcher\data'
    $stateJson = '{"game_dir":"' + $out.Replace('\', '\\').Replace('"', '\"') + '"}'
    Copy-TextUtf8NoBom (Join-Path $stateDir 'state.json') $stateJson

    Write-Host ''
    Write-Host 'Done - Europe CUSA35792 v01.05 dump is ready.' -ForegroundColor Green
    Write-Host "  Folder: $out"
    Write-Host '  eboot.bin SHA-256 matches the verified build.'
    Write-Host '  The default launcher state now points to this folder.'
    Write-Host ''
    Write-Host 'Open Launcher.cmd (or UO-EU-Launcher.exe) and click Launch game.' -ForegroundColor Cyan
    exit 0
} catch {
    Write-Host ''
    Write-Host ("ERROR: " + $_.Exception.Message) -ForegroundColor Red
    if ($started) {
        Write-Host 'Cleaning up the partial output folder...' -ForegroundColor DarkYellow
        if (Test-Path -LiteralPath $out) { Remove-Item -LiteralPath $out -Recurse -Force -ErrorAction SilentlyContinue }
        if (Test-Path -LiteralPath $rollback) { Remove-Item -LiteralPath $rollback -Recurse -Force -ErrorAction SilentlyContinue }
    }
    exit 1
}
