package io.github.rodesiusx.titracker

import android.app.AlarmManager
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.os.Build
import androidx.core.app.NotificationCompat
import java.util.Calendar
import org.json.JSONArray
import org.json.JSONObject

/**
 * Shows what the app has planned, also while it is closed. The app writes the whole plan, this only keeps it.
 * There is one alarm at a time, for the next day that has something to say. It is not exact, so it needs no permission.
 */
object Notices {
  private const val CHANNEL = "bills"
  private fun kept(c: Context) = c.getSharedPreferences("notices", Context.MODE_PRIVATE)
  private fun manager(c: Context) = c.getSystemService(NotificationManager::class.java)

  fun allowed(c: Context) = manager(c).areNotificationsEnabled()

  /** A new plan from the open app. What already shows goes away: the app itself shows it. */
  @Synchronized
  fun plan(c: Context, plan: String) {
    kept(c).edit().putString("plan", plan).apply()
    manager(c).cancelAll()
    next(c)
  }

  /** Shows what is due and sets the alarm for the next one. */
  @Synchronized
  fun next(c: Context) {
    val plan = JSONObject(kept(c).getString("plan", null) ?: return)
    val list = plan.getJSONArray("list")
    val now = System.currentTimeMillis()
    val left = JSONArray()
    var soonest = Long.MAX_VALUE
    for (i in 0 until list.length()) {
      val n = list.getJSONObject(i)
      val at = time(n.getString("day"), plan.getInt("hour"))
      if (at > now) {
        left.put(n)
        soonest = minOf(soonest, at)
      } else if (now < time(n.getString("last"), 24)) {
        show(c, plan.getString("name"), n)
      }
    }
    kept(c).edit().putString("plan", plan.put("list", left).toString()).apply()
    val alarm = PendingIntent.getBroadcast(c, 0, Intent(c, NoticeReceiver::class.java), PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
    c.getSystemService(AlarmManager::class.java).run {
      cancel(alarm)
      if (soonest < Long.MAX_VALUE) setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, soonest, alarm)
    }
  }

  /** The day is a plain day, so it follows the phone when it travels. */
  private fun time(day: String, hour: Int): Long {
    val (y, m, d) = day.split("-").map { it.toInt() }
    return Calendar.getInstance().apply { clear(); set(y, m - 1, d, hour, 0) }.timeInMillis
  }

  private fun show(c: Context, name: String, n: JSONObject) {
    if (Build.VERSION.SDK_INT >= 26) {
      manager(c).createNotificationChannel(NotificationChannel(CHANNEL, name, NotificationManager.IMPORTANCE_DEFAULT))
    }
    val item = n.getString("open")
    val open = Intent(c, MainActivity::class.java).setAction("open:$item").putExtra("open", item).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
    val notice = NotificationCompat.Builder(c, CHANNEL)
      .setSmallIcon(R.drawable.ic_notice)
      .setColor(0xFF6F35EA.toInt())
      .setContentTitle(n.getString("title"))
      .setContentText(n.getString("text"))
      .setAutoCancel(true)
      .setContentIntent(PendingIntent.getActivity(c, 0, open, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE))
      .build()
    // The question takes the place of the reminder of the same item.
    manager(c).notify(item, 0, notice)
  }
}

/** The alarm, and what makes Android forget alarms or move them: a restart, an update, a new time. */
class NoticeReceiver : BroadcastReceiver() {
  override fun onReceive(context: Context, intent: Intent) = Notices.next(context)
}
