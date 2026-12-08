$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot
$utf8 = New-Object System.Text.UTF8Encoding($false)
function Put($name, $text) {
    [System.IO.File]::WriteAllText((Join-Path $PSScriptRoot $name), $text, $utf8)
}
function Expect($actual, $wanted, $name) {
    if ($actual -ne $wanted) { throw "$name expected '$wanted' got '$actual'" }
}
function Run($prefix, $config = "test_config.json", [switch]$Capture) {
    $out = & lfz run governance.lfz -- test_input.jsonl $config $prefix 2>&1
    if ($LASTEXITCODE -ne 0) { throw "lfz run failed ($LASTEXITCODE): $out" }
    if ($Capture) { return ($out -join "`n") }
}
function Audit($prefix) {
    @(Get-Content "$prefix.audit.jsonl" -Encoding UTF8 | ForEach-Object { $_ | ConvertFrom-Json })
}
Put "test_config.json" '{"labels":["positive","negative"],"ratios":{"train":0.5,"validation":0.25,"test":0.25}}'
Put "test_input.jsonl" @'
{"id":"bad","text":"   ","label":"positive","source":"web"}
{"id":"bad","text":"hello","label":"positive","source":"web"}
{"id":"bad","text":"other","label":"positive","source":"web"}
{"id":"wrong","text":"hello","label":"other","source":"web"}
{"id":"missing","text":"hello","label":"negative"}
not-json
'@
Run "test_validation"
$audit = Audit "test_validation"
Expect $audit.Count 6 "audit rows"
Expect $audit[0].reason "empty_text" "whitespace"
Expect $audit[1].status "kept" "valid id after invalid"
Expect $audit[2].reason "duplicate_id" "duplicate id"
Expect $audit[3].reason "invalid_label" "bad label"
Expect $audit[4].reason "invalid_source" "missing source"
Expect $audit[5].reason "invalid_json" "malformed json"
Put "test_bad_config.json" '{"labels":[],"ratios":{"train":0.5,"validation":0.25,"test":0.25}}'
$ErrorActionPreference = "Continue"
$null = & lfz run governance.lfz -- test_input.jsonl test_bad_config.json bad_config 2>&1
Expect $LASTEXITCODE 2 "invalid config exit"
$null = & lfz run governance.lfz -- ../outside.jsonl test_config.json unsafe 2>&1
Expect $LASTEXITCODE 2 "unsafe path exit"
$original = '{"id":"safe","text":"keep input","label":"positive","source":"web"}'
Put "test_existing.train.jsonl" $original
$null = & lfz run governance.lfz -- test_existing.train.jsonl test_config.json test_existing 2>&1
Expect $LASTEXITCODE 2 "input collision exit"
Expect ([System.IO.File]::ReadAllText((Join-Path $PSScriptRoot "test_existing.train.jsonl"), $utf8)) $original "input not overwritten"
$ErrorActionPreference = "Stop"
Write-Host "PASS validation"
Put "test_input.jsonl" @'
{"id":"a","text":" Hey  there ","label":"positive","source":"web","group_id":"G1"}
{"id":"b","text":"Hey there","label":"positive","source":"manual","group_id":"G2"}
{"id":"c","text":"Hey there","label":"negative","source":"other","group_id":"G3"}
{"id":"d","text":"different","label":"positive","source":"web","group_id":"G1"}
{"id":"e","text":"another","label":"negative","source":"web","group_id":"G2"}
'@
Run "test_drop"
$audit = Audit "test_drop"
Expect $audit[0].reason "label_conflict" "drop_all revokes first"
Expect $audit[1].reason "label_conflict" "drop_all revokes duplicate"
Expect $audit[2].reason "label_conflict" "drop_all removes conflicting label"
Expect $audit[3].status "kept" "unrelated group member"
Expect $audit[4].status "kept" "other group member"
Put "test_keep_config.json" '{"labels":["positive","negative"],"ratios":{"train":0.5,"validation":0.25,"test":0.25},"conflict_policy":"keep_first"}'
Run "test_keep" "test_keep_config.json"
$audit = Audit "test_keep"
Expect $audit[0].status "kept" "keep_first first"
Expect $audit[1].reason "duplicate_text" "exact text across groups"
Expect $audit[2].reason "label_conflict" "keep_first conflicting label"
Expect $audit[3].split $audit[0].split "same group split"
if ($audit[0].split -notin @("train","validation","test")) { throw "missing split assignment" }
Write-Host "PASS conflict and grouping"
Put "test_input.jsonl" @'
{"id":"a","text":" Hi  all ","label":"positive","source":"same-channel","group_id":"A"}
{"id":"b","text":"second","label":"negative","source":"same-channel","group_id":"A"}
{"id":"c","text":"third","label":"positive","source":"same-channel","group_id":"B"}
{"id":"d","text":"fourth","label":"negative","source":"same-channel"}
{"id":"e","text":"Hi all","label":"positive","source":"same-channel","group_id":"B"}
'@
$console = Run "test_output" "test_config.json" -Capture
foreach ($needle in @("stage input", "stage decision", "stage grouping", "stage output", "stage summary", "progress 5/5", "kept=4 removed=1", "quality duplicate_text=1", "missing_group_id=1", "output test_output.report.json")) {
    if (-not $console.Contains($needle)) { throw "missing console output: $needle" }
}
$report = Get-Content "test_output.report.json" -Encoding UTF8 -Raw | ConvertFrom-Json
Expect $report.input_rows 5 "input count"
Expect $report.retained 4 "retained count"
Expect $report.quality.duplicate_text 1 "duplicate count"
Expect $report.missing_group_id 1 "missing group count"
Expect $report.group_count 3 "retained groups"
Expect $report.source_counts.'same-channel' 4 "retained sources"
Expect $report.group_leakage_guarantee $false "missing group limits guarantee"
if ($report.warning -notmatch "group_id") { throw "missing leakage warning" }
Expect $report.splits.train.count 2 "train group size"
Expect $report.splits.train.group_count 1 "train group count"
Expect $report.splits.validation.count 1 "validation group size"
Expect $report.splits.test.count 1 "test group size"
Expect $report.splits.train.labels.positive 1 "train label distribution"
$audit = Audit "test_output"
if ($audit[0].split -eq $audit[2].split) { throw "different groups with same source were treated as one" }
$outputs = @("train","validation","test")
$all = @($outputs | ForEach-Object { Get-Content "test_output.$_.jsonl" -Encoding UTF8 | ForEach-Object { $_ | ConvertFrom-Json } })
Expect $all.Count 4 "dataset total"
Expect (@($all | Where-Object { $_.normalized_text -eq "Hi all" }).Count) 1 "normalized text dedup"
Expect (@($all | Where-Object { $_.group_id -eq "A" }).Count) 2 "whole group preserved"
$before = @{}
foreach ($name in @("train.jsonl","validation.jsonl","test.jsonl","report.json","audit.jsonl")) {
    $before[$name] = (Get-FileHash "test_output.$name" -Algorithm SHA256).Hash
}
Run "test_output"
foreach ($name in $before.Keys) {
    Expect (Get-FileHash "test_output.$name" -Algorithm SHA256).Hash $before[$name] "deterministic $name"
}
Write-Host "PASS output and reproducibility"
Put "test_input.jsonl" ""
$console = Run "test_empty" "test_config.json" -Capture
if (-not $console.Contains("progress 0/0") -or -not $console.Contains("kept=0 removed=0")) { throw "empty input progress/summary missing" }
$many = New-Object System.Text.StringBuilder
for ($i = 1; $i -le 1001; $i++) {
    [void]$many.AppendLine(('{"id":"p' + $i + '","text":"message ' + $i + '","label":"positive","source":"web"}'))
    if ($i -eq 1000) {
        Put "test_input.jsonl" $many.ToString()
        $console = Run "test_1000" "test_config.json" -Capture
        Expect ([regex]::Matches($console, "progress 1000/1000").Count) 1 "exact-thousand final progress once"
    }
}
Put "test_input.jsonl" $many.ToString()
$console = Run "test_1001" "test_config.json" -Capture
Expect ([regex]::Matches($console, "progress 1000/1001").Count) 1 "first thousand progress"
Expect ([regex]::Matches($console, "progress 1001/1001").Count) 1 "partial thousand final progress"
Write-Host "PASS console stages, summary and progress boundaries"
Get-ChildItem -File -Filter "test_*.json*" | Remove-Item
