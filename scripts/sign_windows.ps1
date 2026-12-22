$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$certsDir = Join-Path $root "certs"
New-Item -ItemType Directory -Force $certsDir | Out-Null

$subject = "CN=Radiotochka 95 Fan Club"
$cert = Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert | Where-Object { $_.Subject -eq $subject } | Select-Object -First 1
if (-not $cert) {
    $cert = New-SelfSignedCertificate -Type CodeSigningCert -Subject $subject -FriendlyName "Radiotochka 95 Code Signing" -CertStoreLocation "Cert:\CurrentUser\My" -NotAfter (Get-Date).AddYears(5)
}

$cerPath = Join-Path $certsDir "Radiotochka95-CodeSign.cer"
$pfxPath = Join-Path $certsDir "Radiotochka95-CodeSign.pfx"
Export-Certificate -Cert $cert -FilePath $cerPath -Force | Out-Null
$pw = ConvertTo-SecureString -String "radiotochka95" -Force -AsPlainText
Export-PfxCertificate -Cert $cert -FilePath $pfxPath -Password $pw -Force | Out-Null

# Self-signed Authenticode signing attaches publisher identity & timestamp cleanly
function Sign-Binary($path) {
    if (-not (Test-Path $path)) { throw "Missing $path" }
    try {
        $sig = Set-AuthenticodeSignature -FilePath $path -Certificate $cert -HashAlgorithm SHA256 -TimestampServer "http://timestamp.digicert.com"
        if (-not $sig.SignerCertificate) {
            $sig = Set-AuthenticodeSignature -FilePath $path -Certificate $cert -HashAlgorithm SHA256
        }
    } catch {
        $sig = Set-AuthenticodeSignature -FilePath $path -Certificate $cert -HashAlgorithm SHA256
    }
    $check = Get-AuthenticodeSignature -FilePath $path
    Write-Output "Signed $path -> Status=$($check.Status), Signer=$($check.SignerCertificate.Subject), HasTimestamp=$([bool]$check.TimeStamperCertificate)"
}

$exePath = Join-Path $root "target\release\radiotochka-95.exe"
Sign-Binary $exePath

$iscc = "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
& $iscc (Join-Path $root "installer\radiotochka-95.iss")
if ($LASTEXITCODE -ne 0) { throw "ISCC failed with exit code $LASTEXITCODE" }

$setupPath = Join-Path $root "dist\Radiotochka95-Setup.exe"
Sign-Binary $setupPath

Copy-Item $setupPath (Join-Path $root "website\downloads\") -Force
Copy-Item $exePath (Join-Path $root "website\downloads\") -Force

Write-Output "--- PE VersionInfo ---"
(Get-Item (Join-Path $root "website\downloads\radiotochka-95.exe")).VersionInfo | Select-Object FileDescription, ProductName, FileVersion, CompanyName | Format-List
Get-Item (Join-Path $root "website\downloads\*") | Format-Table Name, Length, LastWriteTime -AutoSize
