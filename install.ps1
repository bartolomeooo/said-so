$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
$downloads = "https://github.com/bartolomeooo/said-so/releases/latest/download"
$archive = "said-so-windows-x86_64.zip"
$folder = Join-Path $env:LOCALAPPDATA "Programs\Said So"
$work = Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid())
New-Item -ItemType Directory $work | Out-Null
try {
    Write-Host "Downloading Said So"
    $file = Join-Path $work $archive
    $sums = Join-Path $work "SHA256SUMS"
    Invoke-WebRequest -UseBasicParsing "$downloads/SHA256SUMS" -OutFile $sums
    $line = Get-Content $sums | Where-Object { $_.EndsWith(" $archive") }
    if (-not $line) {
        throw "The latest version is not ready for Windows yet. See the README to build it."
    }
    Invoke-WebRequest -UseBasicParsing "$downloads/$archive" -OutFile $file
    if ((Get-FileHash $file -Algorithm SHA256).Hash -ne $line.Split(" ")[0]) {
        throw "The downloaded file is damaged."
    }
    if (Get-Process "said-so" -ErrorAction SilentlyContinue) {
        throw "Close Said So and run this again."
    }
    New-Item -ItemType Directory -Force $folder | Out-Null
    Expand-Archive $file $folder -Force
    $shell = New-Object -ComObject WScript.Shell
    $shortcut = $shell.CreateShortcut((Join-Path ([Environment]::GetFolderPath("Programs")) "Said So.lnk"))
    $shortcut.TargetPath = Join-Path $folder "said-so.exe"
    $shortcut.Save()
    $webview = "Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
    $places = "HKLM:\SOFTWARE\WOW6432Node\$webview", "HKLM:\SOFTWARE\$webview", "HKCU:\SOFTWARE\$webview"
    if (-not ($places | Where-Object { Test-Path $_ })) {
        Write-Host "Also install the WebView2 Runtime: https://developer.microsoft.com/microsoft-edge/webview2/"
    }
    Write-Host "Installed in $folder. You can start it from the Start menu."
} finally {
    Remove-Item -Recurse -Force $work
}
