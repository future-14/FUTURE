[CmdletBinding()]
param([string]$Xampp = 'C:\xampp', [switch]$Build)
$ErrorActionPreference = 'Stop'
$project = Split-Path $PSScriptRoot -Parent

function Test-FuturePort([int]$Port) {
    $tcp = [System.Net.NetworkInformation.IPGlobalProperties]::GetIPGlobalProperties()
    return $Port -in $tcp.GetActiveTcpListeners().Port
}

function Wait-FuturePort([int]$Port) {
    for ($i = 0; $i -lt 60; $i++) {
        if (Test-FuturePort $Port) { return }
        Start-Sleep -Milliseconds 250
    }
    throw "Port $Port did not become ready."
}

Push-Location -LiteralPath $project
try {
    if (-not (Test-FuturePort 3306)) {
        $ini = Join-Path $Xampp 'mysql\bin\my.ini'
        Start-Process -WindowStyle Hidden -WorkingDirectory $Xampp -FilePath (Join-Path $Xampp 'mysql\bin\mysqld.exe') -ArgumentList "--defaults-file=""$ini""", '--standalone', '--bind-address=127.0.0.1'
        Wait-FuturePort 3306
    }
    if (-not (Test-Path -LiteralPath '.env') -and -not $env:DATABASE_URL) {
        throw 'MySQL is running. Run scripts\setup-database.ps1 once, then start again.'
    }
    if (-not (Test-FuturePort 8091)) {
        $admin = Join-Path $Xampp 'phpMyAdmin'
        Start-Process -WindowStyle Hidden -FilePath (Join-Path $Xampp 'php\php.exe') -WorkingDirectory $admin -ArgumentList '-S','127.0.0.1:8091','-t',"""$admin"""
        Wait-FuturePort 8091
    }
    if (-not (Test-FuturePort 8787)) {
        if ($Build -or -not (Test-Path -LiteralPath 'target\release\portfolio.exe')) {
            cargo build --release --locked
            if ($LASTEXITCODE -ne 0) { throw 'Rust build failed.' }
        }
        $null = New-Item -ItemType Directory -Path 'target\local' -Force
        Copy-Item -LiteralPath 'target\release\portfolio.exe' -Destination 'target\local\portfolio.exe'
        $app = Start-Process -WindowStyle Hidden -WorkingDirectory $project -FilePath (Join-Path $project 'target\local\portfolio.exe') -PassThru
        Set-Content -LiteralPath 'target\local\server.pid' -Value $app.Id
        Wait-FuturePort 8787
    } elseif ($Build) {
        throw 'Stop this portfolio with scripts\stop-local.ps1 before rebuilding.'
    }
    $health = Invoke-RestMethod -Uri 'http://127.0.0.1:8787/api/health' -TimeoutSec 5
    if ($health.status -ne 'ok') { throw 'Unexpected response on port 8787.' }
    Write-Output 'Portfolio  http://127.0.0.1:8787/'
    Write-Output 'phpMyAdmin http://127.0.0.1:8091/'
} finally {
    Pop-Location
}
