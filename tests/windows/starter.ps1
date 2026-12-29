# Runs in the VM, started by hand once (see NOTES.md): starts the agent of each test.
$host.UI.RawUI.WindowTitle = 'autosplitter test starter (Claude)'
while (-not (Test-Path '\\VBoxSvr\asplit\quit.txt')) {
  if (Test-Path '\\VBoxSvr\asplit\ping.txt') { [IO.File]::Delete('\\VBoxSvr\asplit\ping.txt') }   # test.sh waits for this
  if (Test-Path '\\VBoxSvr\asplit\start.txt') { $w = [IO.File]::ReadAllText('\\VBoxSvr\asplit\start.txt'); [IO.File]::Delete('\\VBoxSvr\asplit\start.txt')
    Start-Process powershell "-NoProfile -WindowStyle Minimized -ExecutionPolicy Bypass -File \\VBoxSvr\asplit\agent.ps1 $w" }
  Start-Sleep -Milliseconds 200 }
