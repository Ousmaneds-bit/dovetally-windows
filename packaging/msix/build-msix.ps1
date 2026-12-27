<#
  Packs the built Dovetally.exe (src-tauri, one per architecture) into the
  MSIX bundle the Microsoft Store takes. Runs on Windows (GitHub Actions
  windows.yml): MakeAppx comes with the Windows SDK.

  Output in -OutDir:
    Dovetally_<version>.msixbundle   the bundle (x64 + arm64)
    Dovetally_<version>.msixupload   the same, as Partner Center / msstore expect
    msix\Dovetally_<version>_<arch>.msix  one package per architecture (the smoke test installs x64)

  The Store signs the packages; nothing here is signed.
#>
param(
  [Parameter(Mandatory)] [string] $Version,            # 1.2.3 (becomes 1.2.3.0: the Store needs revision 0)
  [Parameter(Mandatory)] [string] $IdentityName,       # Partner Center → Product identity → Package/Identity/Name
  [Parameter(Mandatory)] [string] $Publisher,          # ... → Package/Identity/Publisher (CN=...)
  [Parameter(Mandatory)] [string] $PublisherDisplayName,
  [string] $OutDir = "dist-msix"
)
$ErrorActionPreference = "Stop"
$root = Resolve-Path "$PSScriptRoot\..\.."

if ($Version -notmatch '^\d+\.\d+\.\d+$') { throw "Version must look like 1.2.3, not '$Version'." }
$packageVersion = "$Version.0"

$sdk = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\makeappx.exe" |
  Sort-Object FullName | Select-Object -Last 1
if (-not $sdk) { throw "MakeAppx.exe not found: install the Windows 10/11 SDK." }
$makeappx = $sdk.FullName
$makepri = Join-Path $sdk.DirectoryName "makepri.exe"

$out = New-Item -ItemType Directory -Force -Path $OutDir
$packages = New-Item -ItemType Directory -Force -Path (Join-Path $out "msix")
Get-ChildItem $packages -Filter *.msix | Remove-Item

$manifest = Get-Content -Raw "$PSScriptRoot\AppxManifest.xml.in"
$escape = { param($s) [System.Security.SecurityElement]::Escape($s) }

# How MakePri indexes the icon sizes. Without its "packaging" part, which would
# move the sizes into separate files that this bundle doesn't carry.
$priConfig = Join-Path $out "priconfig.xml"
& $makepri createconfig /cf $priConfig /dq en-US /o
if ($LASTEXITCODE -ne 0) { throw "MakePri createconfig failed." }
$xml = [xml](Get-Content -Raw $priConfig)
$split = $xml.resources.SelectSingleNode("packaging")
if ($split) { $xml.resources.RemoveChild($split) | Out-Null; $xml.Save((Resolve-Path $priConfig)) }

$targets = @{ x64 = "x86_64-pc-windows-msvc"; arm64 = "aarch64-pc-windows-msvc" }

$built = 0
foreach ($arch in "x64", "arm64") {
  $exe = Join-Path $root "src-tauri\target\$($targets[$arch])\release\dovetally.exe"
  if (-not (Test-Path $exe)) { Write-Host "No $arch build ($exe); skipping."; continue }

  $stage = Join-Path $out "stage-$arch"
  Remove-Item -Recurse -Force $stage -ErrorAction SilentlyContinue
  New-Item -ItemType Directory -Force -Path "$stage\Assets" | Out-Null
  Copy-Item (Join-Path $root "packaging\icons\msix\*.png") "$stage\Assets\"

  $manifest.
    Replace("@IDENTITY_NAME@", (& $escape $IdentityName)).
    Replace("@PUBLISHER@", (& $escape $Publisher)).
    Replace("@PUBLISHER_DISPLAY_NAME@", (& $escape $PublisherDisplayName)).
    Replace("@VERSION@", $packageVersion).
    Replace("@ARCH@", $arch) | Set-Content -Encoding UTF8 "$stage\AppxManifest.xml"

  # resources.pri tells Windows which icon file is for which size. Without it
  # the sizes are ignored and one picture is stretched: a blurry icon.
  & $makepri new /pr $stage /cf $priConfig /mn "$stage\AppxManifest.xml" /of "$stage\resources.pri" /o
  if ($LASTEXITCODE -ne 0) { throw "MakePri failed for $arch." }
  $dump = Join-Path $out "pri-$arch.xml"
  & $makepri dump /if "$stage\resources.pri" /of $dump /o
  $index = Get-Content -Raw $dump
  foreach ($file in "targetsize-16_altform-unplated", "targetsize-32_altform-lightunplated", "targetsize-256", "scale-200") {
    if ($index -notmatch [regex]::Escape("Square44x44Logo.$file.png")) { throw "resources.pri doesn't list the $file icon." }
  }
  Copy-Item $exe $stage

  & $makeappx pack /o /d $stage /p (Join-Path $packages "Dovetally_${packageVersion}_$arch.msix")
  if ($LASTEXITCODE -ne 0) { throw "MakeAppx pack failed for $arch." }
  $built++
}
if ($built -eq 0) { throw "No dovetally.exe was built." }

$bundle = Join-Path $out "Dovetally_$packageVersion.msixbundle"
& $makeappx bundle /o /d $packages /p $bundle /bv $packageVersion
if ($LASTEXITCODE -ne 0) { throw "MakeAppx bundle failed." }

# An .msixupload is a zip holding the bundle.
$zip = Join-Path $out "Dovetally_$packageVersion.zip"
Compress-Archive -Force -Path $bundle -DestinationPath $zip
Move-Item -Force $zip (Join-Path $out "Dovetally_$packageVersion.msixupload")

Write-Host "Built $built package(s), bundle and upload in $out"
