param([string]$App, [string]$Shots = "shots")
$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force $Shots | Out-Null
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System;
using System.Text;
using System.Runtime.InteropServices;
public static class Desk {
  public delegate bool Each(IntPtr window, IntPtr extra);
  [StructLayout(LayoutKind.Sequential)] public struct Rect { public int Left, Top, Right, Bottom; }
  [StructLayout(LayoutKind.Sequential)] public struct Spot { public int X, Y; }
  [DllImport("user32.dll")] public static extern bool EnumWindows(Each each, IntPtr extra);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetClassName(IntPtr window, StringBuilder name, int size);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr window);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr window, out Rect rect);
  [DllImport("user32.dll")] public static extern IntPtr WindowFromPoint(Spot spot);
  [DllImport("user32.dll")] public static extern int GetSystemMetrics(int which);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr window, uint message, IntPtr a, IntPtr b);
  [DllImport("shell32.dll")] public static extern int SHQueryUserNotificationState(out int state);
  public static IntPtr Find(string wanted) {
    IntPtr found = IntPtr.Zero;
    EnumWindows((window, extra) => {
      var name = new StringBuilder(200);
      GetClassName(window, name, 200);
      if (name.ToString() == wanted) found = window;
      return true;
    }, IntPtr.Zero);
    return found;
  }
}
"@
[Desk]::SetProcessDPIAware() | Out-Null
if (Get-Command Set-DisplayResolution -ErrorAction SilentlyContinue) {
  try { Set-DisplayResolution -Width 1920 -Height 1080 -Force | Out-Null; Start-Sleep 3 } catch { "Kept the screen size: $_" }
}
function Get-Picture {
  $picture = New-Object Drawing.Bitmap $width, $height
  $painter = [Drawing.Graphics]::FromImage($picture)
  $painter.CopyFromScreen(0, 0, 0, 0, $picture.Size)
  $picture
}
function Measure-Change($one, $other) {
  $changed = 0
  for ($x = 3; $x -lt $width; $x += 9) {
    for ($y = 2; $y -lt $height - 60; $y += 9) {
      if ($one.GetPixel($x, $y) -ne $other.GetPixel($x, $y)) { $changed++ }
    }
  }
  $changed
}
$width = [Desk]::GetSystemMetrics(0)
$height = [Desk]::GetSystemMetrics(1)
$state = 0
[Desk]::SHQueryUserNotificationState([ref]$state) | Out-Null
$normal = $state
$empty = Get-Picture
"Screen ${width}x${height}, $env:NUMBER_OF_PROCESSORS cores, notification state $state before starting"
$failures = @()
$text = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes((Resolve-Path $App)))
if ($text -match "VCRUNTIME\d+\.dll") { $failures += "the program needs $($Matches[0]), which some PCs lack" }
(New-Object -ComObject Shell.Application).MinimizeAll()
Start-Process explorer.exe -ArgumentList $env:SystemRoot
Start-Process notepad.exe
Start-Sleep 5
$empty = Get-Picture

foreach ($weather in "sun", "wind", "fog", "rain", "storm", "snow") {
  $running = Start-Process $App -ArgumentList $weather -PassThru
  Start-Sleep 7
  $overlay = [Desk]::Find("PcWeatherSky")
  $rect = New-Object Desk+Rect
  [Desk]::GetWindowRect($overlay, [ref]$rect) | Out-Null
  $before = $running.TotalProcessorTime
  $watch = [Diagnostics.Stopwatch]::StartNew()
  $hidden = 0
  $caught = 0
  foreach ($look in 1..60) {
    if (-not [Desk]::IsWindowVisible($overlay)) { $hidden++ }
    $spot = New-Object Desk+Spot
    $spot.X = [int]($width * $look / 61)
    $spot.Y = [int]($height * (($look * 7) % 60) / 60)
    if ([Desk]::WindowFromPoint($spot) -eq $overlay) { $caught++ }
    Start-Sleep -Milliseconds 100
  }
  $running.Refresh()
  $cpu = 100 * ($running.TotalProcessorTime - $before).TotalSeconds / $watch.Elapsed.TotalSeconds
  $picture = Get-Picture
  $drawn = Measure-Change $empty $picture
  $picture.Save("$Shots/$weather.png")
  [Desk]::SHQueryUserNotificationState([ref]$state) | Out-Null
  "{0}: hidden {1}/60, clicks caught {2}/60, {3:N1}% of one core, {4:N1} MB, window {5},{6} to {7},{8}, notification state {9}, {10} spots drawn" -f `
    $weather, $hidden, $caught, $cpu, ($running.PrivateMemorySize64 / 1MB), $rect.Left, $rect.Top, $rect.Right, $rect.Bottom, $state, $drawn
  if ($hidden -gt 0) { $failures += "$weather blinked or never showed" }
  if ($state -ne $normal) { $failures += "$weather made Windows think a fullscreen app is open" }
  if ($drawn -lt 40) { $failures += "$weather drew nothing" }
  if ($caught -gt 0) { $failures += "$weather caught clicks" }

  $second = Start-Process $App -PassThru
  if (-not $second.WaitForExit(3000)) { $failures += "a second copy kept running"; $second.Kill() }
  [Desk]::PostMessage([Desk]::Find("PcWeatherTray"), 0x0010, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null
  if (-not $running.WaitForExit(5000)) { $failures += "$weather did not quit"; $running.Kill() }
}
$bare = Get-Picture
$running = Start-Process $App -ArgumentList "snow" -PassThru
Start-Sleep 60
$pile = Get-Picture
$pile.Save("$Shots/pile.png")
$rect = New-Object Desk+Rect
[Desk]::GetWindowRect([Desk]::Find("CabinetWClass"), [ref]$rect) | Out-Null
$columns = ($rect.Left + 30)..($rect.Right - 30) | Where-Object { $_ % 5 -eq 0 }
$snowy = $columns | Where-Object { $x = $_; 1..8 | Where-Object { $bare.GetPixel($x, $rect.Top - $_) -ne $pile.GetPixel($x, $rect.Top - $_) } }
"Snow covers {0}% of the top of File Explorer" -f [int](100 * @($snowy).Count / @($columns).Count)
if (@($snowy).Count -lt @($columns).Count * 0.6) { $failures += "snow did not settle on File Explorer" }
Start-Process $App -ArgumentList "quit" -Wait
$running.WaitForExit(5000) | Out-Null
$running = Start-Process $App -ArgumentList "pause" -PassThru
Start-Sleep 3
if ([Desk]::IsWindowVisible([Desk]::Find("PcWeatherSky"))) { $failures += "pause did not hide the weather" }
Start-Process $App -ArgumentList "fog" -Wait
Start-Sleep 3
if (-not [Desk]::IsWindowVisible([Desk]::Find("PcWeatherSky"))) { $failures += "a second copy did not pass its word on" }
$film = Start-Process pwsh -PassThru -WindowStyle Hidden -ArgumentList "-STA", "-Command", @"
Add-Type -AssemblyName System.Windows.Forms
`$form = New-Object Windows.Forms.Form -Property @{ FormBorderStyle = 'None'; StartPosition = 'Manual'; Location = '0,0'; Size = '$width,$height'; TopMost = `$true }
`$form.Add_Shown({ `$form.Activate() })
[Windows.Forms.Application]::Run(`$form)
"@
Start-Sleep 8
(Get-Picture).Save("$Shots/film.png")
if ([Desk]::IsWindowVisible([Desk]::Find("PcWeatherSky"))) { $failures += "weather stayed over a fullscreen app" }
$film.Kill()
Start-Sleep 4
if (-not [Desk]::IsWindowVisible([Desk]::Find("PcWeatherSky"))) { $failures += "weather did not come back after a fullscreen app" }
Stop-Process -Name explorer -Force
Start-Sleep 8
if (-not (Get-Process explorer -ErrorAction SilentlyContinue)) { Start-Process explorer.exe; Start-Sleep 5 }
if ($running.HasExited) { $failures += "it stopped when the taskbar restarted" }
Start-Process $App -ArgumentList "auto" -Wait
Start-Sleep 6
$stop = (Get-Date).AddSeconds(50)
$burners = 1..([int]$env:NUMBER_OF_PROCESSORS + 1) | ForEach-Object {
  Start-Process pwsh -PassThru -WindowStyle Hidden -ArgumentList "-Command", "while ((Get-Date) -lt [datetime]'$($stop.ToString("o"))') { }"
}
$darkest = 0
while ($darkest -lt 60 -and (Get-Date) -lt $stop) {
  Start-Sleep 3
  $picture = Get-Picture
  $dark = 0
  for ($x = 5; $x -lt $width; $x += 10) {
    $color = $picture.GetPixel($x, 12)
    if ($color.R -lt 115 -and $color.R -gt 35 -and $color.B - $color.R -gt 10 -and $color.B - $color.R -lt 90) { $dark++ }
  }
  $darkest = [int](1000 * $dark / $width)
}
$picture.Save("$Shots/real-storm.png")
"A busy processor turned $darkest% of the top edge into storm cloud"
if ($darkest -lt 60) { $failures += "a busy processor did not bring a storm" }
$burners | ForEach-Object { $_.Kill() }
Start-Process $App -ArgumentList "quit" -Wait
if (-not $running.WaitForExit(5000)) { $failures += "quit did not work"; $running.Kill() }
"Settings kept:"
Get-Content "$env:APPDATA/PC Weather/settings.txt"
if ($failures) { $failures; exit 1 }
"All good"
