$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot
function Check($condition, $message) {
    if (-not $condition) { throw $message }
}
$inputCount = 0
Get-Content "ag_news_12000.jsonl" -Encoding UTF8 | ForEach-Object {
    $sample = $_ | ConvertFrom-Json
    Check ($sample.id -and $sample.text -and $sample.label -and $sample.source) "Invalid converted row"
    $inputCount++
}
Check ($inputCount -eq 12000) "Converted dataset is not 12000 rows"
$report = Get-Content "ag_news_12000_out.report.json" -Encoding UTF8 -Raw | ConvertFrom-Json
Check ($report.input_rows -eq $inputCount) "Input count mismatch"
Check (($report.retained + $report.removed) -eq $inputCount) "Quality count mismatch"
Check (-not $report.group_leakage_guarantee) "Missing-group warning absent"
Check ($report.missing_group_id -eq $report.retained) "Missing-group count mismatch"
$seen = New-Object 'System.Collections.Generic.HashSet[string]'
$splitCounts = @{}
foreach ($split in @("train", "validation", "test")) {
    $count = 0
    Get-Content "ag_news_12000_out.$split.jsonl" -Encoding UTF8 | ForEach-Object {
        $sample = $_ | ConvertFrom-Json
        Check ($seen.Add($sample.normalized_text)) "Same normalized text appears twice in output"
        Check (-not $sample.group_id) "Converter must not invent group_id"
        $count++
    }
    Check ($count -eq $report.splits.$split.count) "$split output count mismatch"
    $splitCounts[$split] = $count
}
Check ($seen.Count -eq $report.retained) "Output total mismatch"
$auditCount = 0
Get-Content "ag_news_12000_out.audit.jsonl" -Encoding UTF8 | ForEach-Object {
    $decision = $_ | ConvertFrom-Json
    Check ($decision.line -eq ($auditCount + 1)) "Audit order mismatch"
    $auditCount++
}
Check ($auditCount -eq $inputCount) "Audit row count mismatch"
$names = @("train.jsonl", "validation.jsonl", "test.jsonl", "report.json", "audit.jsonl")
$before = @{}
foreach ($name in $names) {
    $before[$name] = (Get-FileHash "ag_news_12000_out.$name" -Algorithm SHA256).Hash
}
$console = (& lfz run governance.lfz -- ag_news_12000.jsonl ag_news_config.json ag_news_12000_out) -join "`n"
Check ($LASTEXITCODE -eq 0) "Second LFZ run failed"
Check ($console.Contains("progress 12000/12000")) "Real-data progress missing"
Check ($console.Contains("kept=11948 removed=52")) "Real-data summary missing"
Check ($console.Contains("missing_group_id=11948")) "Real-data leakage warning missing"
foreach ($name in $names) {
    Check ($before[$name] -eq (Get-FileHash "ag_news_12000_out.$name" -Algorithm SHA256).Hash) "Nondeterministic output: $name"
}
Write-Host "PASS real dataset: input=$inputCount retained=$($report.retained) removed=$($report.removed) train=$($splitCounts.train) validation=$($splitCounts.validation) test=$($splitCounts.test)"
Write-Host "PASS $auditCount audit records, globally unique normalized texts, missing-group warning, and 5 byte-identical rerun outputs"
