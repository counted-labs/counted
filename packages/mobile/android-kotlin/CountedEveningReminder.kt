// The evening reminder (C1, docs/plans/personal-tracker-next.md): one inexact daily alarm, and a ring
// that shows the one sentence only on the three days after the anchor, the last entry this phone
// knows. Copied next to MainActivity.kt by patch_evening_reminder in packages/mobile/android.mk.
package dev.dioxus.main

import android.Manifest
import android.app.AlarmManager
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import androidx.core.app.NotificationCompat
import java.util.Calendar
import java.util.TimeZone
import java.util.concurrent.TimeUnit

object EveningReminder {
    private const val PREFS = "evening_reminder"
    private const val CHANNEL = "evening_reminder"
    private const val NOTIFICATION = 2101
    private const val UNANSWERED = 3L

    private fun prefs(context: Context) = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    fun schedule(context: Context, hour: Int, minute: Int, anchor: Long, title: String, text: String) {
        prefs(context).edit().putInt("hour", hour).putInt("minute", minute).putLong("anchor", anchor)
            .putString("title", title).putString("text", text).apply()
        arm(context)
    }

    fun cancel(context: Context) {
        prefs(context).edit().clear().apply()
        context.getSystemService(AlarmManager::class.java)?.cancel(ring(context))
    }

    fun arm(context: Context) {
        val prefs = prefs(context)
        if (!prefs.contains("anchor")) return
        val next = Calendar.getInstance().apply {
            set(Calendar.HOUR_OF_DAY, prefs.getInt("hour", 21))
            set(Calendar.MINUTE, prefs.getInt("minute", 0))
            set(Calendar.SECOND, 0)
            set(Calendar.MILLISECOND, 0)
            if (timeInMillis <= System.currentTimeMillis()) add(Calendar.DAY_OF_YEAR, 1)
        }
        context.getSystemService(AlarmManager::class.java)
            ?.setInexactRepeating(AlarmManager.RTC_WAKEUP, next.timeInMillis, AlarmManager.INTERVAL_DAY, ring(context))
    }

    private fun today(): Long {
        val now = System.currentTimeMillis()
        return TimeUnit.MILLISECONDS.toDays(now + TimeZone.getDefault().getOffset(now))
    }

    fun rang(context: Context) {
        val prefs = prefs(context)
        if (!prefs.contains("anchor")) return
        val since = today() - prefs.getLong("anchor", 0)
        if (since > UNANSWERED) {
            cancel(context)
            return
        }
        if (since < 1) return
        if (Build.VERSION.SDK_INT >= 33 &&
            context.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
        ) {
            return
        }
        val manager = context.getSystemService(NotificationManager::class.java) ?: return
        val title = prefs.getString("title", null) ?: "Counted"
        if (Build.VERSION.SDK_INT >= 26) {
            manager.createNotificationChannel(
                NotificationChannel(CHANNEL, title, NotificationManager.IMPORTANCE_DEFAULT).apply { setShowBadge(false) }
            )
        }
        val open = PendingIntent.getActivity(
            context,
            NOTIFICATION,
            Intent(Intent.ACTION_VIEW, Uri.parse("counted://add")).setPackage(context.packageName)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        val notification = NotificationCompat.Builder(context, CHANNEL)
            .setSmallIcon(fr.counted.app.R.drawable.ic_notification)
            .setContentTitle("Counted")
            .setContentText(prefs.getString("text", null) ?: return)
            .setContentIntent(open)
            .setAutoCancel(true)
            .setNumber(0)
            .setBadgeIconType(NotificationCompat.BADGE_ICON_NONE)
            .build()
        manager.notify(NOTIFICATION, notification)
    }

    private fun ring(context: Context): PendingIntent = PendingIntent.getBroadcast(
        context,
        NOTIFICATION,
        Intent(context, CountedEveningReminder::class.java).setAction(ACTION_RING),
        PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
    )

    const val ACTION_RING = "dev.dioxus.main.EVENING_REMINDER"
}

class CountedEveningReminder : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        when (intent.action) {
            EveningReminder.ACTION_RING -> EveningReminder.rang(context)
            Intent.ACTION_BOOT_COMPLETED, Intent.ACTION_MY_PACKAGE_REPLACED, Intent.ACTION_TIME_CHANGED,
            Intent.ACTION_TIMEZONE_CHANGED -> EveningReminder.arm(context)
        }
    }
}
