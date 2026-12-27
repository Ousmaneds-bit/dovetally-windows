<#
  Installs the x64 package on a clean Windows runner and checks that
  Dovetally starts, shows the app, and keeps to one window when a
  dovetally:// link arrives, and that its title bar turns dark with the app.
  Screenshots go to -ShotDir for a person to look at.

  The Store signs real packages; here a throw-away certificate whose subject
  is the package's Publisher signs a copy so Windows will install it.
#>
param(
  [Parameter(Mandatory)] [string] $Package,       # Dovetally_<version>_x64.msix
  [Parameter(Mandatory)] [string] $IdentityName,
  [Parameter(Mandatory)] [string] $Publisher,
  [string] $ShotDir = "smoke"
)
$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force -Path $ShotDir | Out-Null

function Save-Screen([string] $name) {
  Add-Type -AssemblyName System.Windows.Forms, System.Drawing
  $bounds = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  $bitmap = New-Object System.Drawing.Bitmap $bounds.Width, $bounds.Height
  $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
  $graphics.CopyFromScreen($bounds.Location, [System.Drawing.Point]::Empty, $bounds.Size)
  $bitmap.Save((Join-Path $ShotDir "$name.png"), [System.Drawing.Imaging.ImageFormat]::Png)
  $graphics.Dispose(); $bitmap.Dispose()
}

function Running { @(Get-Process dovetally -ErrorAction SilentlyContinue) }

# 1. Sign a copy with a test certificate and trust it on this machine.
$cert = New-SelfSignedCertificate -Type Custom -Subject $Publisher -KeyUsage DigitalSignature `
  -FriendlyName "Dovetally CI test" -CertStoreLocation "Cert:\CurrentUser\My" `
  -TextExtension @("2.5.29.37={text}1.3.6.1.5.5.7.3.3", "2.5.29.19={text}")
$password = ConvertTo-SecureString -String ([guid]::NewGuid().ToString()) -Force -AsPlainText
$pfx = Join-Path $env:RUNNER_TEMP "dovetally-test.pfx"
Export-PfxCertificate -Cert $cert -FilePath $pfx -Password $password | Out-Null
Export-Certificate -Cert $cert -FilePath "$env:RUNNER_TEMP\dovetally-test.cer" | Out-Null
Import-Certificate -FilePath "$env:RUNNER_TEMP\dovetally-test.cer" -CertStoreLocation Cert:\LocalMachine\TrustedPeople | Out-Null

$signtool = (Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\signtool.exe" | Sort-Object FullName | Select-Object -Last 1).FullName
$signed = Join-Path $env:RUNNER_TEMP "Dovetally-signed.msix"
Copy-Item $Package $signed
$plain = [Runtime.InteropServices.Marshal]::PtrToStringAuto([Runtime.InteropServices.Marshal]::SecureStringToBSTR($password))
& $signtool sign /fd SHA256 /f $pfx /p $plain $signed
if ($LASTEXITCODE -ne 0) { throw "signtool failed." }
# Kept for a person to try on any Windows PC: trust the .cer (Local Machine →
# Trusted People), then open the .msix.
Copy-Item $signed (Join-Path $ShotDir "Dovetally-test-x64.msix")
Copy-Item "$env:RUNNER_TEMP\dovetally-test.cer" (Join-Path $ShotDir "Dovetally-test.cer")

# 2. Install it the way the Store would.
Add-AppxPackage -Path $signed
$installed = Get-AppxPackage -Name $IdentityName
if (-not $installed) { throw "The package didn't install." }
Write-Host "Installed $($installed.PackageFullName)"

# 3. Start it from the Start menu entry and give the page time to load.
Start-Process "shell:AppsFolder\$($installed.PackageFamilyName)!Dovetally"
Start-Sleep -Seconds 40
if ((Running).Count -lt 1) { throw "Dovetally isn't running 40 s after start: it crashed or never opened." }
Save-Screen "1-started"

# 4. A dovetally:// link (what Google sign-in comes back with) goes to the open
#    window: no second app stays running.
Start-Process "dovetally://auth/callback?code=ci-smoke-test"
Start-Sleep -Seconds 15
$count = (Running).Count
Save-Screen "2-after-link"
if ($count -ne 1) { throw "Expected one Dovetally after a dovetally:// link, found $count." }

# 5. The app turned dark, on a Windows set to light: the title bar follows it.
#    Then a notification: one Dovetally logo (Windows adds it) and an avatar.
Running | Stop-Process -Force
Start-Sleep -Seconds 3
$policy = "HKLM:\SOFTWARE\Policies\Microsoft\Edge\WebView2\AdditionalBrowserArguments"
New-Item -Path $policy -Force | Out-Null
Set-ItemProperty -Path $policy -Name "*" -Value "--remote-debugging-port=9222"
Start-Process "shell:AppsFolder\$($installed.PackageFamilyName)!Dovetally"
node "$PSScriptRoot\go-dark.mjs"
$dark = $LASTEXITCODE
Start-Sleep -Seconds 2
Save-Screen "3-dark"
# The test machine is on "Do not disturb", so the notification waits in the
# notification panel: open it (Windows + N) and take its picture.
Add-Type -Namespace Win -Name Keys -MemberDefinition '[DllImport("user32.dll")] public static extern void keybd_event(byte key, byte scan, uint flags, System.UIntPtr extra);'
foreach ($k in @(0x5B, 0), @(0x4E, 0), @(0x4E, 2), @(0x5B, 2)) { [Win.Keys]::keybd_event($k[0], 0, $k[1], [UIntPtr]::Zero) }
Start-Sleep -Seconds 4
Save-Screen "4-notification"

# 6. Receipts saved from the app arrive in Downloads and open. On a new machine
#    Edge, the PDF app here, would cover them with its welcome screens.
[Win.Keys]::keybd_event(0x1B, 0, 0, [UIntPtr]::Zero); [Win.Keys]::keybd_event(0x1B, 0, 2, [UIntPtr]::Zero) # Esc: closes the panel
$edge = "HKLM:\SOFTWARE\Policies\Microsoft\Edge"
if (-not (Test-Path $edge)) { New-Item -Path $edge -Force | Out-Null }
Set-ItemProperty -Path $edge -Name HideFirstRunExperience -Value 1 -Type DWord
node "$PSScriptRoot\save-receipt.mjs"
$saved = $LASTEXITCODE
Start-Sleep -Seconds 12
Save-Screen "5-receipt"
Add-Type -Namespace Win -Name Front -MemberDefinition '[DllImport("user32.dll")] public static extern System.IntPtr GetForegroundWindow(); [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(System.IntPtr window, System.Text.StringBuilder text, int size);'
$title = [System.Text.StringBuilder]::new(300)
[Win.Front]::GetWindowText([Win.Front]::GetForegroundWindow(), $title, 300) | Out-Null
Write-Host "In front: $title"
$windows = Get-Process | Where-Object MainWindowTitle | ForEach-Object { "$($_.ProcessName): $($_.MainWindowTitle)" }
$windows | ForEach-Object { Write-Host "Open window: $_" }
if ($saved -ne 0) { throw "A receipt saved from the app did not arrive in Downloads." }
if (-not ($windows -match "receipt-ci")) { throw "The saved receipt did not open." }
if ("$title" -notmatch "receipt-ci") { throw "The saved receipt opened behind Dovetally." }
Remove-Item -Path $policy -Recurse -Force
if ($dark -ne 0) { throw "The title bar did not turn dark with the app, or the notification was refused (see above)." }

Write-Host "Smoke test passed: installed, started, one window after a link. Screenshots in $ShotDir."
