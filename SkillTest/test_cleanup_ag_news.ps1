$ErrorActionPreference = "Stop"
$sandbox = Join-Path $PSScriptRoot ("cleanup-fixture-" + [Guid]::NewGuid().ToString("N"))
$targets = @(
    "ag_news_12000_out.train.jsonl",
    "ag_news_12000_out.validation.jsonl",
    "ag_news_12000_out.test.jsonl",
    "ag_news_12000_out.report.json",
    "ag_news_12000_out.audit.jsonl"
)
function Check($condition, $message) {
    if (-not $condition) { throw $message }
}
try {
    $null = New-Item -ItemType Directory -Path $sandbox
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot "cleanup_ag_news_outputs.ps1") -Destination $sandbox -ErrorAction Stop
    foreach ($name in $targets) {
        Set-Content -LiteralPath (Join-Path $sandbox $name) -Value "generated" -Encoding UTF8
    }
    $protected = @("ag_news_train.csv", "ag_news_12000.jsonl", "ag_news_config.json", "sample_output.train.jsonl", "ag_news_12000_out.extra.jsonl")
    foreach ($name in $protected) {
        Set-Content -LiteralPath (Join-Path $sandbox $name) -Value "keep" -Encoding UTF8
    }
    Push-Location $PSScriptRoot
    try {
        $output = (& (Join-Path $sandbox "cleanup_ag_news_outputs.ps1")) -join "`n"
        Check ($?) "First cleanup failed"
        Check ($output.Contains("deleted=5 skipped=0")) "First cleanup summary incorrect"
        foreach ($name in $targets) {
            Check (-not (Test-Path -LiteralPath (Join-Path $sandbox $name))) "Target remains: $name"
        }
        foreach ($name in $protected) {
            Check ((Get-Content -LiteralPath (Join-Path $sandbox $name) -Raw).Trim() -eq "keep") "Protected file changed: $name"
        }

        Set-Content -LiteralPath (Join-Path $sandbox $targets[1]) -Value "generated again" -Encoding UTF8
        $null = New-Item -ItemType Directory -Path (Join-Path $sandbox $targets[2])
        $output = (& (Join-Path $sandbox "cleanup_ag_news_outputs.ps1")) -join "`n"
        Check ($?) "Partial cleanup failed"
        Check ($output.Contains("deleted=1 skipped=4")) "Partial cleanup summary incorrect"
        Check (-not (Test-Path -LiteralPath (Join-Path $sandbox $targets[1]))) "Recreated output remains"
        Check (Test-Path -LiteralPath (Join-Path $sandbox $targets[2]) -PathType Container) "Same-name directory removed"

        $output = (& (Join-Path $sandbox "cleanup_ag_news_outputs.ps1")) -join "`n"
        Check ($?) "Repeated cleanup failed"
        Check ($output.Contains("deleted=0 skipped=5")) "Repeated cleanup did not skip all"
        Write-Host "PASS exact output cleanup, relative invocation, protected files, directory safety and idempotence"
    } finally {
        Pop-Location
    }
} finally {
    if (Test-Path -LiteralPath $sandbox) {
        Remove-Item -LiteralPath $sandbox -Recurse -Force
    }
}
