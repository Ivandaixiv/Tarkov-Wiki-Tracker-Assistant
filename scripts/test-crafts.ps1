$ErrorActionPreference='Stop'
function Invoke-RestMethod {
 param($Uri,$TimeoutSec)
 if($Uri -like '*/crafts') {return @{data=@(
 @{requiredItems=@(@{item='input';count=2;attributes=@{}},@{item='tool';count=1;attributes=@{tool=$true}});requiredQuestItems=@();station='station';duration=1800;level=1;productItem=@{item='output';count=2}},
 @{requiredItems=@(@{item='missing';count=1;attributes=@{}});requiredQuestItems=@();station='station';duration=1800;level=1;productItem=@{item='output';count=1}}
 )}}
 if($Uri -like '*/items') {return @{data=@{items=@{input=@{lastLowPrice=100};output=@{lastLowPrice=250;normalizedName='test-output'}}}}}
 if($Uri -like '*/hideout') {return @{data=@{station=@{normalizedName='test-station'}}}}
 throw 'Unexpected endpoint'
}
$result= & (Join-Path $PSScriptRoot 'fetch-crafts.ps1') | ConvertFrom-Json
foreach($mode in @('regular','pve')) {
 $rows=$result.$mode
 if($rows.Count -ne 1 -or $rows[0].cost -ne 200 -or $rows[0].revenue -ne 500) {throw 'Craft pricing/tool/missing-price regression'}
}
Write-Output 'Craft helper fixture checks passed.'
