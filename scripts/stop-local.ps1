# Stop only this project's Rust process. Shared XAMPP services are left alone.
$project = Split-Path $PSScriptRoot -Parent
$pidFile = Join-Path $project 'target\local\server.pid'
if (Test-Path -LiteralPath $pidFile) {
    $serverId = [int](Get-Content -LiteralPath $pidFile -Raw)
    $app = Get-Process -Id $serverId -ErrorAction SilentlyContinue
    if ($app -and $app.Path -eq (Join-Path $project 'target\local\portfolio.exe')) {
        Stop-Process -Id $app.Id -ErrorAction Stop
        Write-Output 'Portfolio server stopped.'
    }
}
