Add-Type -AssemblyName System.Drawing
foreach ($file in Get-ChildItem shots -Filter *.png) {
  $picture = [Drawing.Image]::FromFile($file.FullName)
  $jpeg = "$($file.BaseName).jpg"
  $picture.Save("$PWD/$jpeg", [Drawing.Imaging.ImageFormat]::Jpeg)
  $text = [Convert]::ToBase64String([IO.File]::ReadAllBytes("$PWD/$jpeg"))
  for ($at = 0; $at -lt $text.Length; $at += 4000) {
    "SHOT $jpeg " + $text.Substring($at, [Math]::Min(4000, $text.Length - $at))
  }
}
