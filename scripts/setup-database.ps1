# Run once with the local XAMPP MySQL service running.
[CmdletBinding()]
param([string]$Xampp = 'C:\xampp', [switch]$PromptForPassword)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$client = Join-Path $Xampp 'mysql\bin\mysql.exe'
$envPath = Join-Path $root '.env'
$mysqlArgs = @('--protocol=tcp','-h','127.0.0.1','-u','root','--default-character-set=utf8mb4')
if ($PromptForPassword) { $mysqlArgs += '-p' }
if (Test-Path -LiteralPath $envPath) { throw 'A local .env already exists. Setup did not change it.' }
$bytes = New-Object byte[] 32
$rng = [System.Security.Cryptography.RandomNumberGenerator]::Create()
try { $rng.GetBytes($bytes) } finally { $rng.Dispose() }
$secret = [BitConverter]::ToString($bytes).Replace('-', '')
$schema = Get-Content -LiteralPath (Join-Path $root 'database\schema.sql') -Raw
$sql = @"
$schema
CREATE USER 'future_form'@'127.0.0.1' IDENTIFIED BY '$secret';
GRANT EXECUTE ON PROCEDURE future_portfolio.submit_inquiry TO 'future_form'@'127.0.0.1';
"@
$sql | & $client @mysqlArgs 2>&1 | ForEach-Object { Write-Output ($_.ToString().Replace($secret,'[redacted]')) }
if ($LASTEXITCODE -ne 0) { throw 'MySQL setup failed. Existing accounts were not overwritten.' }
Set-Content -LiteralPath $envPath -Encoding ascii -Value "DATABASE_URL=mysql://future_form:$secret@127.0.0.1:3306/future_portfolio"
Write-Output 'Created future_portfolio and its restricted form account.'
