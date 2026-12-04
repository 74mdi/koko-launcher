# Koko Launcher installer for Windows (PowerShell 5.1 or newer).
#   irm https://74mdi.github.io/koko-launcher/install.ps1 | iex
#
# Downloads the Windows installer from the latest GitHub release, checks it against the release
# SHA256SUMS, and runs it silently (per-user install, no admin rights).
# Koko Launcher by 7amdi (https://7amdi.is-a.dev), inspired by Prism Launcher.
#
# Options: set these environment variables before piping, or call the script as a script block:
#   $env:KOKO_VERSION = '0.3.2'   install that release instead of the latest
#   $env:KOKO_DRYRUN  = '1'       print what would happen, change nothing
#   $env:KOKO_NOINSTALL = '1'     download and verify, but do not run the installer (used by tests)
#   & ([scriptblock]::Create((irm https://74mdi.github.io/koko-launcher/install.ps1))) -Version 0.3.2 -DryRun
# Test hook: $env:KOKO_BASE_URL (release download base, for a local mirror).

param(
  [string]$Version = $env:KOKO_VERSION,
  [switch]$DryRun,
  [switch]$NoInstall
)

$ErrorActionPreference = 'Stop'
$Repo = '74mdi/koko-launcher'
if ($env:KOKO_DRYRUN -eq '1') { $DryRun = $true }
if ($env:KOKO_NOINSTALL -eq '1') { $NoInstall = $true }
try { [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12 } catch {}

$esc = [char]27
$script:interactive = $true
try { if ([Console]::IsOutputRedirected) { $script:interactive = $false } } catch { $script:interactive = $false }

function Status([string]$text) {
  if ($script:interactive) { Write-Host -NoNewline ("`r" + $text.PadRight([Math]::Max($text.Length, 78))) } else { Write-Host $text }
}
function Fail([string]$msg, [string]$hint = '') {
  if ($script:interactive) { Write-Host -NoNewline ("`r" + (' ' * 78) + "`r") }
  Write-Host "koko-install: $msg" -ForegroundColor Red
  if ($hint) { Write-Host $hint }
  throw "koko-install: $msg"
}
function Bar([int]$pct) {
  $w = 24; $n = [int]($pct * $w / 100)
  return ('#' * $n) + ('-' * ($w - $n))
}
function MB([double]$b) { return ('{0:N1}' -f ($b / 1MB)) }

# ---------- detect ----------
$isWin = $true
if ($PSVersionTable.PSEdition -eq 'Core' -and (Get-Variable IsWindows -ErrorAction SilentlyContinue)) { $isWin = [bool]$IsWindows }
if ($env:KOKO_FAKE_OS) { $isWin = ($env:KOKO_FAKE_OS -eq 'windows') }
if (-not $isWin) {
  Fail 'this installer is for Windows' 'On Linux or macOS run: curl -fsSL https://74mdi.github.io/koko-launcher/install.sh | sh'
}
if (-not [Environment]::Is64BitOperatingSystem) { Fail '32-bit Windows is not supported' 'Koko Launcher is built for 64-bit Windows.' }
$arch = if ($env:PROCESSOR_ARCHITECTURE) { $env:PROCESSOR_ARCHITECTURE } else { 'AMD64' }

# ---------- resolve version ----------
$Base = if ($env:KOKO_BASE_URL) { $env:KOKO_BASE_URL } else { "https://github.com/$Repo/releases" }
if (-not $Version) {
  Status 'koko  finding the latest release...'
  try {
    if ($env:KOKO_BASE_URL) {
      $Version = ((New-Object Net.WebClient).DownloadString("$Base/LATEST")).Trim()
    } else {
      $req = [Net.WebRequest]::Create("https://github.com/$Repo/releases/latest")
      $req.UserAgent = 'koko-installer'
      $resp = $req.GetResponse(); $final = $resp.ResponseUri.AbsoluteUri; $resp.Close()
      $Version = $final.Substring($final.LastIndexOf('/v') + 2)
    }
  } catch { $Version = '' }
  if ($Version -notmatch '^\d') { Fail 'could not find the latest release' 'Check your network, or set $env:KOKO_VERSION.' }
}
$Version = $Version.TrimStart('v')
$Tag = "v$Version"
$Dl = if ($env:KOKO_BASE_URL) { "$Base/$Tag" } else { "$Base/download/$Tag" }
$File = "koko-launcher-$Version-setup.exe"

if ($DryRun) {
  Write-Host "system:   Windows ($arch)"
  Write-Host "method:   setup.exe (silent, per-user, no admin)"
  Write-Host "download: $Dl/$File"
  Write-Host "verify:   sha256 from $Dl/SHA256SUMS"
  Write-Host "install:  runs the installer with /S into %LOCALAPPDATA%\Programs\Koko Launcher"
  return
}

# ---------- download with one redrawing progress line ----------
$tmp = Join-Path ([IO.Path]::GetTempPath()) ("koko-" + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $tmp | Out-Null
try {
  $path = Join-Path $tmp $File
  try {
    $req = [Net.WebRequest]::Create("$Dl/$File"); $req.UserAgent = 'koko-installer'
    $resp = $req.GetResponse()
  } catch { Fail "download failed: $Dl/$File" $_.Exception.Message }
  $total = $resp.ContentLength
  $in = $resp.GetResponseStream(); $out = [IO.File]::Create($path)
  $buf = New-Object byte[] 65536; $got = 0L
  $sw = [Diagnostics.Stopwatch]::StartNew(); $last = -1000
  try {
    while (($n = $in.Read($buf, 0, $buf.Length)) -gt 0) {
      $out.Write($buf, 0, $n); $got += $n
      if ($sw.ElapsedMilliseconds - $last -ge 150) {
        $last = $sw.ElapsedMilliseconds
        $rate = $got / [Math]::Max($sw.Elapsed.TotalSeconds, 0.5) / 1MB
        if ($total -gt 0) {
          $pct = [int][Math]::Min(100, $got * 100 / $total)
          Status ("koko $Version  [{0}] {1,3}%  {2}/{3} MB  {4:N1} MB/s" -f (Bar $pct), $pct, (MB $got), (MB $total), $rate)
        } else { Status ("koko $Version  downloading {0} MB  {1:N1} MB/s" -f (MB $got), $rate) }
      }
    }
  } finally { $out.Close(); $in.Close(); $resp.Close() }
  Status ("koko $Version  [{0}] 100%  {1} MB" -f (Bar 100), (MB $got))

  # ---------- verify ----------
  Status "koko $Version  verifying sha256..."
  try { $sums = (New-Object Net.WebClient).DownloadString("$Dl/SHA256SUMS") } catch { Fail 'could not fetch SHA256SUMS' 'Refusing to install an unverified file.' }
  $want = $null
  foreach ($line in ($sums -split "`n")) {
    $p = ($line.Trim() -split '\s+', 2)
    if ($p.Count -eq 2 -and ($p[1].TrimStart('*') -eq $File)) { $want = $p[0].ToLower(); break }
  }
  if (-not $want) { Fail "$File is not listed in SHA256SUMS" 'Refusing to install an unverified file.' }
  $have = (Get-FileHash -Algorithm SHA256 -Path $path).Hash.ToLower()
  if ($have -ne $want) { Fail "checksum mismatch for $File" "expected $want`ngot      $have`nNothing was installed." }

  if ($NoInstall) {
    Write-Host ("`rok verified $File ($Version, sha256 $($have.Substring(0,12))...). Installer not run (-NoInstall).".PadRight(78))
    return
  }

  # ---------- install ----------
  Status "koko $Version  installing..."
  $p = Start-Process -FilePath $path -ArgumentList '/S' -Wait -PassThru
  if ($p.ExitCode -ne 0) { Fail "the installer exited with code $($p.ExitCode)" }
  $dir = Join-Path $env:LOCALAPPDATA 'Programs\Koko Launcher'
  if (-not (Test-Path $dir)) { Fail "installed, but $dir was not found" }
  Write-Host ("`rok Koko Launcher $Version installed (setup.exe, Windows $arch) in $dir".PadRight(78))
  Write-Host 'Run it from the Start menu. The build is not code-signed, so SmartScreen may warn.'
} finally {
  Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}
