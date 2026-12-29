# Started by setup.bat
$ErrorActionPreference = 'Stop'
try {
  $dir = Split-Path $PSScriptRoot
  $wasm = Join-Path $dir 'factorio_autosplitter.wasm'
  if (-not (Test-Path -LiteralPath $wasm)) { throw 'factorio_autosplitter.wasm is not here. Unpack the whole zip file first, and start setup.bat from the unpacked folder.' }
  if ($dir -notmatch '^([A-Za-z]):\\') { throw "The folder must be on a drive with a letter, but it is $dir" }
  if (Get-Process LiveSplit -ErrorAction SilentlyContinue) { throw 'LiveSplit is open. Close it, and start setup.bat again.' }

  # the splits and their triggers: only if there are none yet
  $splits = Join-Path $dir 'Factorio.lss'
  if (-not (Test-Path -LiteralPath $splits)) { Copy-Item -LiteralPath "$PSScriptRoot\splits.lss" $splits }
  $text = Join-Path $dir 'Factorio.txt'
  if (-not (Test-Path -LiteralPath $text)) { Copy-Item -LiteralPath "$PSScriptRoot\triggers.txt" $text }

  # the layout, with the places of the files. One that is there already is kept, and gets the new places if the folder was moved.
  $layout = Join-Path $dir 'Factorio.lsl'
  $from = if (Test-Path -LiteralPath $layout) { $layout } else { "$PSScriptRoot\layout.lsl" }
  $xml = New-Object Xml.XmlDocument
  $xml.PreserveWhitespace = $true
  $xml.Load($from)
  $settings = $xml.SelectSingleNode("//Component[Path='LiveSplit.AutoSplittingRuntime.dll']/Settings")
  $path = if ($settings) { $settings.SelectSingleNode('ScriptPath') }
  $setting = if ($settings) { $settings.SelectSingleNode("CustomSettings/Setting[@id='splits']") }
  if (-not $path -or -not $setting) { throw "The auto splitter is not in $layout any more. Rename or delete that file to get a new one." }
  $path.InnerText = $wasm
  $setting.SetAttribute('value', '/mnt/' + $splits.Substring(0, 1).ToLower() + $splits.Substring(2).Replace('\', '/'))
  $xml.Save($layout)

  Write-Host 'LiveSplit will open with the files Factorio.lss and Factorio.lsl in this folder. It opens them the next time too:'
  Write-Host 'to go back to your own, right click on it, Open Splits and Open Layout. Your own files are not changed.'
  Add-Type -AssemblyName System.Windows.Forms
  $ask = New-Object Windows.Forms.OpenFileDialog
  $ask.Title = 'Where is LiveSplit? Choose LiveSplit.exe'
  $ask.Filter = 'LiveSplit|LiveSplit.exe'
  $owner = New-Object Windows.Forms.Form -Property @{TopMost = $true}
  if ($ask.ShowDialog($owner) -eq 'OK') {
    Start-Process -FilePath $ask.FileName -ArgumentList "-s `"$splits`" -l `"$layout`"" -WorkingDirectory (Split-Path $ask.FileName)
  } else {
    Write-Host "Done. In LiveSplit: right click, Open Splits, From File: $splits"
    Write-Host "Then right click, Open Layout, From File: $layout"
    Read-Host 'Press Enter to close this window'
  }
} catch {
  Write-Host ''
  Write-Host "It did not work: $($_.Exception.Message)"
  exit 1
}
