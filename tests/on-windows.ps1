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
$width = [Desk]::GetSystemMetrics(0)
$height = [Desk]::GetSystemMetrics(1)
$state = 0
[Desk]::SHQueryUserNotificationState([ref]$state) | Out-Null
"Screen ${width}x${height}, $env:NUMBER_OF_PROCESSORS cores, notification state $state before starting"
$failures = @()

foreach ($weather in "sunny", "rain", "storm", "snow") {
  $running = Start-Process $App -ArgumentList "--weather", $weather -PassThru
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
  $picture = New-Object Drawing.Bitmap $width, $height
  $painter = [Drawing.Graphics]::FromImage($picture)
  $painter.CopyFromScreen(0, 0, 0, 0, $picture.Size)
  $picture.Save("$Shots/$weather.png")
  [Desk]::SHQueryUserNotificationState([ref]$state) | Out-Null
  "{0}: hidden {1}/60, clicks caught {2}/60, {3:N1}% of one core, {4:N1} MB, window {5},{6} to {7},{8}, notification state {9}" -f `
    $weather, $hidden, $caught, $cpu, ($running.PrivateMemorySize64 / 1MB), $rect.Left, $rect.Top, $rect.Right, $rect.Bottom, $state
  if ($hidden -gt 0) { $failures += "$weather blinked or never showed" }
  if ($caught -gt 0) { $failures += "$weather caught clicks" }

  $second = Start-Process $App -PassThru
  if (-not $second.WaitForExit(3000)) { $failures += "a second copy kept running"; $second.Kill() }
  [Desk]::PostMessage([Desk]::Find("PcWeatherTray"), 0x0010, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null
  if (-not $running.WaitForExit(5000)) { $failures += "$weather did not quit"; $running.Kill() }
}
if ($failures) { $failures; exit 1 }
"All good"
