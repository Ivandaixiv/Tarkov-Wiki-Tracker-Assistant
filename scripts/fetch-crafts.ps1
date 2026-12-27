$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$result = @{}
foreach ($mode in @('regular','pve')) {
    $crafts = (Invoke-RestMethod "https://json.tarkov.dev/$mode/crafts" -TimeoutSec 25).data
    $items = (Invoke-RestMethod "https://json.tarkov.dev/$mode/items" -TimeoutSec 25).data.items
    $stations = (Invoke-RestMethod "https://json.tarkov.dev/$mode/hideout" -TimeoutSec 25).data
    $rows = @()
    foreach ($craft in $crafts) {
        $cost = 0.0; $valid = $craft.duration -gt 0 -and $craft.requiredQuestItems.Count -eq 0
        foreach ($inputItem in $craft.requiredItems) {
            if ($inputItem.attributes.tool -eq $true) { continue }
            $price = $items.($inputItem.item).lastLowPrice
            if ($null -eq $price -or $price -le 0 -or $inputItem.count -le 0) { $valid = $false; break }
            $cost += $price * $inputItem.count
        }
        $output = $items.($craft.productItem.item)
        $station = $stations.($craft.station)
        if (!$valid -or !$station -or !$output -or $output.lastLowPrice -le 0 -or $craft.productItem.count -le 0) { continue }
        $rows += @{ station=$station.normalizedName.Replace('-',' '); product=$output.normalizedName.Replace('-',' '); level=[int]$craft.level; duration=[double]$craft.duration; cost=$cost; revenue=([double]$output.lastLowPrice * $craft.productItem.count); count=[double]$craft.productItem.count; unlock=[string]$craft.taskUnlock }
    }
    $result[$mode] = @($rows)
}
$result | ConvertTo-Json -Depth 5 -Compress
