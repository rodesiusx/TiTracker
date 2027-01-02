# Looks at the notifications that the closed app left with Windows, and lets one come by moving the clock.
param($folder)
$ErrorActionPreference = 'Stop'
$null = New-Item $folder -ItemType Directory -Force
$null = [Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime]
$id = 'io.github.rodesiusx.titracker'
$notifier = [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier($id)
"Windows lets the app show them: $($notifier.Setting)"
$plan = @($notifier.GetScheduledToastNotifications() | Sort-Object DeliveryTime)
"planned: $($plan.Count)"
$plan | Select-Object -First 3 | ForEach-Object { "$($_.DeliveryTime)  $($_.Content.GetXml())" }
if ($plan.Count -lt 20) { throw 'the plan is not there' }
$first = $plan[0]
$toast = $first.Content.DocumentElement
if ($toast.InnerText -notmatch 'Internet.*249.*It is tomorrow') { throw 'the first one is not the reminder' }
$toast.GetAttribute('launch') | Set-Content "$env:RUNNER_TEMP/link.txt"
$now = Get-Date
try {
  Set-Date $first.DeliveryTime.LocalDateTime.AddSeconds(-5) | Out-Null
  Start-Sleep 9
  Add-Type -AssemblyName System.Windows.Forms, System.Drawing
  $b = [Windows.Forms.Screen]::PrimaryScreen.Bounds
  $i = New-Object Drawing.Bitmap $b.Width, $b.Height
  [Drawing.Graphics]::FromImage($i).CopyFromScreen(0, 0, 0, 0, $i.Size)
  $i.Save("$folder/reminder.png")
  $left = @($notifier.GetScheduledToastNotifications()).Count
  $shown = @([Windows.UI.Notifications.ToastNotificationManager]::History.GetHistory($id)).Count
  "still planned: $left, shown: $shown"
} finally { Set-Date $now.AddSeconds(15) | Out-Null }
if ($left -ne $plan.Count - 1) { throw 'it did not come' }
