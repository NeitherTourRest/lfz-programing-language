$ErrorActionPreference = "Stop"

$outputs = @(
    "ag_news_12000_out.train.jsonl",
    "ag_news_12000_out.validation.jsonl",
    "ag_news_12000_out.test.jsonl",
    "ag_news_12000_out.report.json",
    "ag_news_12000_out.audit.jsonl"
)
$deleted = 0
$skipped = 0

foreach ($name in $outputs) {
    $path = Join-Path -Path $PSScriptRoot -ChildPath $name
    if (Test-Path -LiteralPath $path -PathType Leaf) {
        Remove-Item -LiteralPath $path -Force -ErrorAction Stop
        Write-Output "deleted: $name"
        $deleted++
    } else {
        Write-Output "skipped: $name (not a file)"
        $skipped++
    }
}

Write-Output "deleted=$deleted skipped=$skipped"
