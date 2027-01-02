# Looks at the notifications that the closed app left with Windows, and lets one come by moving the clock.
param($folder)
$ErrorActionPreference = 'Stop'
$null = New-Item $folder -ItemType Directory -Force
$null = [Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime]
$id = 'io.github.rodesiusx.titracker'
$notifier = [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier($id)
"Windows lets the app show them: $(try { $notifier.Setting } catch { $_.Exception.Message })"
Get-StartApps | Where-Object { $_.Name -match 'tracker' -or $_.AppID -match 'titracker' } | Format-List | Out-String
foreach ($k in 'PushNotifications', 'Notifications\Settings', "Notifications\Settings\$id") {
  "$k : $(Get-ItemProperty "HKCU:\Software\Microsoft\Windows\CurrentVersion\$k" -ErrorAction SilentlyContinue | Select-Object * -ExcludeProperty PS* | ConvertTo-Json -Compress)"
}
Get-Service WpnService, 'WpnUserService*' | Format-Table Name, Status | Out-String
function Shown { @([Windows.UI.Notifications.ToastNotificationManager]::History.GetHistory($id)).Count }
$plan = @($notifier.GetScheduledToastNotifications() | Sort-Object DeliveryTime)
"planned: $($plan.Count)"
$plan | Select-Object -First 3 | ForEach-Object { "$($_.DeliveryTime)  $($_.Content.GetXml())" }
if ($plan.Count -lt 20) { throw 'the plan is not there' }
$first = $plan[0]
$toast = $first.Content.DocumentElement
if ($toast.InnerText -notmatch 'Internet.*249.*It is tomorrow') { throw 'the first one is not the reminder' }
$toast.GetAttribute('launch') | Set-Content "$env:RUNNER_TEMP/link.txt"
# One that shows at once, to know that this computer can show any.
$null = [Windows.Data.Xml.Dom.XmlDocument, Windows.Data.Xml.Dom, ContentType = WindowsRuntime]
$test = New-Object Windows.Data.Xml.Dom.XmlDocument
$test.LoadXml('<toast><visual><binding template="ToastGeneric"><text>test</text></binding></visual></toast>')
$direct = [Windows.UI.Notifications.ToastNotification]::new($test)
$notifier.Show($direct)
Start-Sleep 3
"shown at once: $(Shown)"
[Windows.UI.Notifications.ToastNotificationManager]::History.Clear($id)
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
function Save-Screen($name) {
  $b = [Windows.Forms.Screen]::PrimaryScreen.Bounds
  $i = New-Object Drawing.Bitmap $b.Width, $b.Height
  [Drawing.Graphics]::FromImage($i).CopyFromScreen(0, 0, 0, 0, $i.Size)
  $i.Save("$folder/$name.png")
}
# The same notification of the app, but due in some seconds, without moving the clock.
$notifier.AddToSchedule([Windows.UI.Notifications.ScheduledToastNotification]::new($first.Content, [DateTimeOffset]::Now.AddSeconds(8)))
foreach ($n in 1..40) { Start-Sleep 1; if (Shown) { break } }
"shown after its time: $(Shown), seconds: $n"
Save-Screen 'soon'
$soon = Shown
[Windows.UI.Notifications.ToastNotificationManager]::History.Clear($id)
$now = Get-Date
try {
  Set-Date $first.DeliveryTime.LocalDateTime.AddSeconds(-5) | Out-Null
  foreach ($n in 1..60) { Start-Sleep 1; if (Shown) { break } }
  Save-Screen 'reminder'
  "shown after the clock moved: $(Shown), seconds: $n, still planned: $(@($notifier.GetScheduledToastNotifications()).Count)"
} finally { Set-Date $now.AddSeconds($n + 5) | Out-Null }
if (-not $soon) { throw 'it did not show' }
