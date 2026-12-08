$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot
$source = Join-Path $PSScriptRoot "ag_news_train.csv"
if (-not (Test-Path $source)) { throw "Download ag_news_train.csv before running this converter" }
$labels = @("World", "Sports", "Business", "Sci/Tech")
$counts = @(0, 0, 0, 0)
$utf8 = New-Object System.Text.UTF8Encoding($false)
$out = New-Object System.IO.StreamWriter((Join-Path $PSScriptRoot "ag_news_12000.jsonl"), $false, $utf8)
$index = 0
try {
    Import-Csv $source -Header @("label", "title", "description") -Encoding UTF8 | ForEach-Object {
        $index++
        $class = 0
        if (-not [int]::TryParse($_.label, [ref]$class) -or $class -lt 1 -or $class -gt 4) {
            throw "Invalid CSV class at row $index"
        }
        $slot = $class - 1
        if ($counts[$slot] -lt 3000) {
            $row = [ordered]@{
                id = "ag-train-$index"
                text = ($_.title + " " + $_.description)
                label = $labels[$slot]
                source = "AG News (CharCnn_Keras train.csv)"
            }
            $out.WriteLine(($row | ConvertTo-Json -Compress -Depth 4))
            $counts[$slot]++
        }
    }
} finally {
    $out.Dispose()
}
if ((($counts | Measure-Object -Sum).Sum) -ne 12000) { throw "Expected 3000 per class; got $counts" }
[System.IO.File]::WriteAllText(
    (Join-Path $PSScriptRoot "ag_news_config.json"),
    '{"labels":["World","Sports","Business","Sci/Tech"],"ratios":{"train":0.8,"validation":0.1,"test":0.1},"conflict_policy":"drop_all"}',
    $utf8
)
Write-Host "CSV rows $index; JSONL rows 12000; class counts $counts"
Write-Host "CSV SHA256 $((Get-FileHash $source -Algorithm SHA256).Hash)"
Write-Host "JSONL SHA256 $((Get-FileHash (Join-Path $PSScriptRoot 'ag_news_12000.jsonl') -Algorithm SHA256).Hash)"
