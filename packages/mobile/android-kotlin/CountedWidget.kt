// Home screen widgets (backlog 50.1, note n-50-1). Copied next to MainActivity.kt by patch_widgets in
// packages/mobile/android.mk, which also declares the two receivers, the configure activity and
// their resources.
//
// The app writes what the widgets show into one sealed store (`ui::widgets`) after each sync; this
// process opens it with the store key, as CountedPushService does for a reminder, and lays out the
// strings Rust already wrote in the app's language. No network, no key of a project, no decryption
// of a row here.
package dev.dioxus.main

import android.app.Activity
import android.app.AlarmManager
import android.app.PendingIntent
import android.app.job.JobInfo
import android.app.job.JobParameters
import android.app.job.JobScheduler
import android.app.job.JobService
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.graphics.Typeface
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import android.text.SpannableString
import android.text.Spanned
import android.text.style.StyleSpan
import android.util.Log
import android.view.View
import android.widget.RemoteViews
import androidx.annotation.Keep
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.util.Calendar
import java.util.Locale
import java.util.TimeZone
import fr.counted.app.R

object WidgetCore {
    private const val FONT_JOB = 50_14
    @Keep
    @JvmStatic
    external fun views(dir: String, key: ByteArray, ids: IntArray, lang: String, now: Long, offset: Int): String?

    @Keep
    @JvmStatic
    external fun list(dir: String, key: ByteArray, lang: String, now: Long, offset: Int): String?

    private const val TAG = "counted"

    private const val STORE = "counted_widgets.json"

    // Null while the Keystore will not unwrap the key yet: the widget keeps what it shows, unless the
    // app has removed the store, when it must not keep amounts the user signed out of (backlog 50.9).
    // An empty key is a phone with no store key or no store, where every widget asks for its project.
    fun <T> withKey(context: Context, block: (ByteArray) -> T?): T? {
        if (!File(context.filesDir, STORE).exists()) return render(ByteArray(0), block)
        val answer = runCatching { StoreKey.open(context.filesDir, false) }.getOrNull() ?: return null
        val key = when {
            answer.size == 33 && answer[0] == StoreKey.READY -> answer.copyOfRange(1, 33)
            answer.isNotEmpty() && answer[0] == StoreKey.LOST -> ByteArray(0)
            else -> null
        }
        answer.fill(0)
        key ?: return null
        return render(key, block)
    }

    private fun <T> render(key: ByteArray, block: (ByteArray) -> T?): T? = try {
        System.loadLibrary("main")
        block(key)
    } catch (t: Throwable) {
        Log.w(TAG, "widget not rendered: $t")
        null
    } finally {
        key.fill(0)
    }

    fun lang(): String = when (val code = Locale.getDefault().language) {
        "nb", "nn" -> "no"
        else -> code
    }

    fun now(): Long = System.currentTimeMillis() / 1000

    fun offset(): Int = TimeZone.getDefault().getOffset(System.currentTimeMillis()) / 1000

    // Text that has grown sheds the time, the project tile, the chips, the foot line and the badge,
    // in that order, never the label or the amount (note n-50-1).
    fun large(context: Context): Boolean = context.resources.configuration.fontScale >= 1.3f

    // Told apart by their URI, so one request code serves every widget and row.
    fun link(context: Context, uri: String): PendingIntent {
        val intent = Intent(Intent.ACTION_VIEW, Uri.parse(uri)).setPackage(context.packageName)
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        return PendingIntent.getActivity(context, 0, intent, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
    }

    fun tint(context: Context, views: RemoteViews, id: Int, color: Int) {
        if (Build.VERSION.SDK_INT >= 31) {
            views.setColorStateList(id, "setTextColor", color)
        } else {
            views.setTextColor(id, context.getColor(color))
        }
    }

    fun toneColor(tone: String): Int = when (tone) {
        "pos", "settled" -> R.color.widget_pos
        "neg" -> R.color.widget_neg
        else -> R.color.widget_ink
    }

    fun shown(visible: Boolean) = if (visible) View.VISIBLE else View.GONE

    fun tile(views: RemoteViews, view: JSONObject, large: Boolean) {
        val personal = view.optBoolean("personal")
        val emoji = view.optString("emoji").takeIf { !view.isNull("emoji") && it.isNotEmpty() }
        val letter = view.optString("title").firstOrNull()?.uppercase() ?: ""
        views.setViewVisibility(R.id.widget_tile, shown(!large))
        views.setViewVisibility(R.id.widget_tile_icon, shown(personal))
        views.setViewVisibility(R.id.widget_tile_text, shown(!personal))
        views.setTextViewText(R.id.widget_tile_text, emoji ?: letter)
        views.setInt(R.id.widget_tile, "setBackgroundResource", if (personal) R.drawable.widget_tile_p_bg else R.drawable.widget_tile_bg)
    }

    // Once a day, after midnight, without waking the phone: the hour of the last sync becomes its
    // day, and the personal month turns to "Nouveau mois" on the 1st. Reads nothing, sends nothing.
    fun schedule(context: Context) {
        val alarms = context.getSystemService(AlarmManager::class.java) ?: return
        val midnight = Calendar.getInstance().apply {
            add(Calendar.DAY_OF_YEAR, 1)
            set(Calendar.HOUR_OF_DAY, 0)
            set(Calendar.MINUTE, 1)
            set(Calendar.SECOND, 0)
        }
        alarms.setInexactRepeating(AlarmManager.RTC, midnight.timeInMillis, AlarmManager.INTERVAL_DAY, tick(context))
    }

    // The last widget gone takes its store with it, without waiting for the app (backlog 50.9).
    fun unschedule(context: Context) {
        if (CountedWidget.ids(context).isEmpty() && CountedListWidget.ids(context).isEmpty()) {
            context.getSystemService(AlarmManager::class.java)?.cancel(tick(context))
            context.getSystemService(JobScheduler::class.java)?.cancel(FONT_JOB)
            File(context.filesDir, STORE).delete()
            File(context.filesDir, "$STORE.corrupt").delete()
            File(context.filesDir, "$STORE.corrupt2").delete()
        }
    }

    // The launcher re-inflates the last render at a new text size without calling a provider, so rows
    // and bars sized for the old one would stay (backlog 50.14). A content trigger is one-shot and never
    // persisted: each render arms it again, boot included.
    fun watchFont(context: Context, again: Boolean = false) {
        val jobs = context.getSystemService(JobScheduler::class.java) ?: return
        if (!again && jobs.getPendingJob(FONT_JOB) != null) return
        val uri = Settings.System.getUriFor(Settings.System.FONT_SCALE)
        jobs.schedule(
            JobInfo.Builder(FONT_JOB, ComponentName(context, CountedWidgetFontJob::class.java))
                .addTriggerContentUri(JobInfo.TriggerContentUri(uri, 0))
                .setTriggerContentUpdateDelay(500)
                .setTriggerContentMaxDelay(2000)
                .build(),
        )
    }

    fun time(context: Context, views: RemoteViews, view: JSONObject, large: Boolean) {
        val time = view.optString("time").takeIf { !view.isNull("time") && it.isNotEmpty() && !large }
        views.setViewVisibility(R.id.widget_time, shown(time != null))
        views.setTextViewText(R.id.widget_time, time ?: "")
        tint(context, views, R.id.widget_time, if (view.optBoolean("stale")) R.color.widget_stale else R.color.widget_ink2)
    }

    fun lock(views: RemoteViews, id: Int, view: JSONObject) =
        views.setTextViewCompoundDrawablesRelative(id, if (view.optBoolean("hidden")) R.drawable.ic_widget_lock else 0, 0, 0, 0)

    private fun tick(context: Context): PendingIntent = PendingIntent.getBroadcast(
        context,
        0,
        Intent(context, CountedWidget::class.java).setAction(CountedWidget.ACTION_TICK),
        PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
    )

    // MainActivity.reloadWidgets, after the app rewrote the store.
    fun reloadAll(context: Context) {
        val manager = AppWidgetManager.getInstance(context)
        CountedWidget.render(context, manager, CountedWidget.ids(context))
        CountedListWidget.render(context, manager, CountedListWidget.ids(context))
    }
}

class CountedWidget : AppWidgetProvider() {
    override fun onUpdate(context: Context, manager: AppWidgetManager, ids: IntArray) {
        render(context, manager, ids)
    }

    override fun onAppWidgetOptionsChanged(context: Context, manager: AppWidgetManager, id: Int, options: Bundle) {
        render(context, manager, intArrayOf(id))
    }

    override fun onEnabled(context: Context) = WidgetCore.schedule(context)

    override fun onDisabled(context: Context) = WidgetCore.unschedule(context)

    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action == ACTION_TICK) {
            WidgetCore.reloadAll(context)
            return
        }
        super.onReceive(context, intent)
    }

    companion object {
        const val ACTION_TICK = "fr.counted.app.WIDGET_TICK"
        private const val MEDIUM_DP = 250
        private const val LINE = 1.25f
        private const val BAR = 1000

        fun ids(context: Context): IntArray =
            AppWidgetManager.getInstance(context).getAppWidgetIds(ComponentName(context, CountedWidget::class.java))

        fun render(context: Context, manager: AppWidgetManager, ids: IntArray) {
            if (ids.isEmpty()) return
            WidgetCore.watchFont(context)
            val json = WidgetCore.withKey(context) { key ->
                WidgetCore.views(context.filesDir.path, key, ids, WidgetCore.lang(), WidgetCore.now(), WidgetCore.offset())
            } ?: return
            val views = runCatching { JSONObject(json) }.getOrNull() ?: return
            for (id in ids) {
                val view = views.optJSONObject(id.toString()) ?: continue
                val options = manager.getAppWidgetOptions(id)
                val medium = options.getInt(AppWidgetManager.OPTION_APPWIDGET_MIN_WIDTH) >= MEDIUM_DP
                manager.updateAppWidget(id, remote(context, view, medium, options.getInt(AppWidgetManager.OPTION_APPWIDGET_MAX_HEIGHT)))
            }
        }

        private fun remote(context: Context, view: JSONObject, medium: Boolean, height: Int): RemoteViews {
            val large = WidgetCore.large(context)
            val rows = view.optJSONArray("rows") ?: JSONArray()
            if (medium && rows.length() > 0) {
                val fit = fit(context, view, rows.length(), height)
                if (fit > 0) return rowed(context, view, rows, fit, large)
            }
            if (view.optBoolean("message")) return message(context, view, large)
            val views = RemoteViews(context.packageName, R.layout.widget_balance)
            WidgetCore.tile(views, view, large)
            views.setTextViewText(R.id.widget_title, view.optString("title"))
            val badge = view.optString("badge").takeIf { !view.isNull("badge") && it.isNotEmpty() && !large }
            views.setViewVisibility(R.id.widget_badge, WidgetCore.shown(badge != null))
            views.setTextViewText(R.id.widget_badge, badge ?: "")

            val tone = view.optString("tone")
            val amount = view.optString("amount")
            val settled = amount.isEmpty()
            val duo = view.optString("duo").takeIf { medium && !view.isNull("duo") && it.isNotEmpty() }
            val label = duo ?: view.optString("label")
            views.setViewVisibility(R.id.widget_label, WidgetCore.shown(!settled && label.isNotEmpty()))
            views.setTextViewText(R.id.widget_label, label)
            views.setViewVisibility(R.id.widget_amount, WidgetCore.shown(!settled))
            views.setTextViewText(R.id.widget_amount, amount)
            WidgetCore.lock(views, R.id.widget_amount, view)
            WidgetCore.tint(context, views, R.id.widget_amount, WidgetCore.toneColor(tone))
            views.setViewVisibility(R.id.widget_settled, WidgetCore.shown(settled))
            views.setTextViewText(R.id.widget_settled, view.optString("label"))

            val bar = if (view.isNull("bar")) null else view.optDouble("bar")
            val over = view.optBoolean("over")
            views.setViewVisibility(R.id.widget_bar, WidgetCore.shown(bar != null && !over))
            views.setViewVisibility(R.id.widget_bar_over, WidgetCore.shown(bar != null && over))
            val progress = ((bar ?: 0.0) * 100).toInt()
            views.setProgressBar(R.id.widget_bar, 100, progress, false)
            views.setProgressBar(R.id.widget_bar_over, 100, 100, false)
            val foot = view.optString("foot").takeIf { !view.isNull("foot") && it.isNotEmpty() && !large }
            views.setViewVisibility(R.id.widget_foot, WidgetCore.shown(foot != null))
            views.setTextViewText(R.id.widget_foot, foot ?: "")
            WidgetCore.tint(context, views, R.id.widget_foot, if (over) R.color.widget_neg else R.color.widget_ink2)
            WidgetCore.time(context, views, view, large)

            val chips = view.optJSONArray("chips") ?: JSONArray()
            val side = medium && (!large || !view.isNull("add"))
            views.setViewVisibility(R.id.widget_side, WidgetCore.shown(side))
            chip(context, views, chips.optJSONObject(0), R.id.widget_chip1, R.id.widget_chip1_name, R.id.widget_chip1_amount, !large)
            chip(context, views, chips.optJSONObject(1), R.id.widget_chip2, R.id.widget_chip2_name, R.id.widget_chip2_amount, !large)
            val add = view.optString("add").takeIf { !view.isNull("add") && it.isNotEmpty() }
            views.setViewVisibility(R.id.widget_add, WidgetCore.shown(add != null))
            if (add != null) {
                views.setOnClickPendingIntent(R.id.widget_add, WidgetCore.link(context, add))
                views.setContentDescription(R.id.widget_add, view.optString("add_label"))
            }
            views.setOnClickPendingIntent(R.id.widget_root, WidgetCore.link(context, view.optString("open")))
            views.setContentDescription(R.id.widget_root, describe(view, duo != null))
            return views
        }

        private fun describe(view: JSONObject, rowsDrawn: Boolean): String {
            val rows = view.optString("rows_description")
            return if (rowsDrawn && rows.isNotEmpty()) "${view.optString("description")}, $rows" else view.optString("description")
        }

        // The rows the widget's height keeps at the phone's text size, in dp as widget_medium.xml
        // adds them up: counted on the real height, never on a font threshold (board « Moyen C »).
        private fun fit(context: Context, view: JSONObject, count: Int, height: Int): Int {
            if (height <= 0) return minOf(count, 2)
            val scale = context.resources.configuration.fontScale.coerceAtLeast(1f)
            fun line(sp: Float) = sp * LINE * scale
            val bottom = if (view.optBoolean("message")) 36f else {
                val bar = if (view.isNull("bar")) 0f else 9f
                val foot = if (view.isNull("foot") || WidgetCore.large(context)) 0f else 3f + line(11f)
                17f * scale + 34f + bar + foot
            }
            val block = maxOf(bottom, if (view.isNull("add")) 0f else 44f)
            val room = height - 32f - maxOf(if (WidgetCore.large(context)) 0f else 26f, line(13f)) - block
            val row = 5f + maxOf(8f, line(12f))
            val moreLine = 4f + line(11f)
            val tail = if (more(view, count).isEmpty()) 0f else moreLine
            if (count * row + tail <= room) return count
            return ((room - moreLine) / row).toInt().coerceIn(0, count)
        }

        private fun more(view: JSONObject, shown: Int): String = view.optJSONArray("more")?.optString(shown).orEmpty()

        private fun rowed(context: Context, view: JSONObject, rows: JSONArray, fit: Int, large: Boolean): RemoteViews {
            val views = RemoteViews(context.packageName, R.layout.widget_medium)
            WidgetCore.tile(views, view, large)
            views.setTextViewText(R.id.widget_title, view.optString("title"))
            val badge = view.optString("badge").takeIf { !view.isNull("badge") && it.isNotEmpty() && !large }
            views.setViewVisibility(R.id.widget_badge, WidgetCore.shown(badge != null))
            views.setTextViewText(R.id.widget_badge, badge ?: "")
            WidgetCore.time(context, views, view, large)

            views.removeAllViews(R.id.widget_rows)
            val personal = view.optBoolean("personal")
            for (i in 0 until fit) {
                val row = rows.optJSONObject(i) ?: continue
                views.addView(R.id.widget_rows, row(context, row, personal, large))
            }
            val left = more(view, fit)
            views.setViewVisibility(R.id.widget_more, WidgetCore.shown(left.isNotEmpty()))
            views.setTextViewText(R.id.widget_more, left)

            val message = view.optBoolean("message")
            val label = view.optString("label")
            views.setViewVisibility(R.id.widget_label, WidgetCore.shown(!message && label.isNotEmpty()))
            views.setTextViewText(R.id.widget_label, label)
            views.setViewVisibility(R.id.widget_amount, WidgetCore.shown(!message))
            views.setTextViewText(R.id.widget_amount, view.optString("amount"))
            WidgetCore.tint(context, views, R.id.widget_amount, WidgetCore.toneColor(view.optString("tone")))
            views.setViewVisibility(R.id.widget_action, WidgetCore.shown(message))
            views.setTextViewText(R.id.widget_action, view.optString("action"))

            val bar = if (view.isNull("bar")) null else view.optDouble("bar")
            val over = view.optBoolean("over")
            views.setViewVisibility(R.id.widget_bar, WidgetCore.shown(bar != null && !over))
            views.setViewVisibility(R.id.widget_bar_over, WidgetCore.shown(bar != null && over))
            views.setProgressBar(R.id.widget_bar, 100, ((bar ?: 0.0) * 100).toInt(), false)
            val foot = view.optString("foot").takeIf { !view.isNull("foot") && it.isNotEmpty() && !large }
            views.setViewVisibility(R.id.widget_foot, WidgetCore.shown(foot != null))
            views.setTextViewText(R.id.widget_foot, foot ?: "")
            WidgetCore.tint(context, views, R.id.widget_foot, if (over) R.color.widget_neg else R.color.widget_ink2)

            val add = view.optString("add").takeIf { !view.isNull("add") && it.isNotEmpty() }
            views.setViewVisibility(R.id.widget_add, WidgetCore.shown(add != null))
            if (add != null) {
                views.setOnClickPendingIntent(R.id.widget_add, WidgetCore.link(context, add))
                views.setContentDescription(R.id.widget_add, view.optString("add_label"))
            }
            views.setOnClickPendingIntent(R.id.widget_root, WidgetCore.link(context, view.optString("open")))
            views.setContentDescription(R.id.widget_root, describe(view, true))
            return views
        }

        // A member's bar leaves the axis, left for who owes; a category's fills from the start. Grown
        // text drops the bars first.
        private fun row(context: Context, row: JSONObject, personal: Boolean, large: Boolean): RemoteViews {
            val r = RemoteViews(context.packageName, R.layout.widget_medium_row)
            val name = row.optString("name")
            r.setTextViewText(R.id.widget_row_name, if (row.optBoolean("me")) bold(name) else name)
            val next = row.optString("next").takeIf { !row.isNull("next") && it.isNotEmpty() }
            r.setViewVisibility(R.id.widget_row_next, WidgetCore.shown(next != null))
            r.setTextViewText(R.id.widget_row_next, next ?: "")
            r.setTextViewText(R.id.widget_row_amount, row.optString("amount"))
            r.setViewVisibility(R.id.widget_row_bars, WidgetCore.shown(!large))
            val bar = row.optDouble("bar", 0.0)
            r.setViewVisibility(R.id.widget_row_share, WidgetCore.shown(personal))
            for (id in intArrayOf(R.id.widget_row_neg, R.id.widget_row_axis, R.id.widget_row_pos)) {
                r.setViewVisibility(id, WidgetCore.shown(!personal))
            }
            r.setProgressBar(R.id.widget_row_share, BAR, (bar * BAR).toInt(), false)
            r.setProgressBar(R.id.widget_row_neg, BAR, (-bar * BAR).toInt().coerceAtLeast(0), false)
            r.setProgressBar(R.id.widget_row_pos, BAR, (bar * BAR).toInt().coerceAtLeast(0), false)
            return r
        }

        private fun bold(text: String): CharSequence =
            SpannableString(text).apply { setSpan(StyleSpan(Typeface.BOLD), 0, length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE) }

        private fun chip(context: Context, views: RemoteViews, chip: JSONObject?, root: Int, name: Int, amount: Int, room: Boolean) {
            views.setViewVisibility(root, WidgetCore.shown(chip != null && room))
            chip ?: return
            views.setTextViewText(name, chip.optString("name"))
            views.setTextViewText(amount, chip.optString("amount"))
            WidgetCore.tint(context, views, amount, WidgetCore.toneColor(chip.optString("tone")))
        }

        private fun message(context: Context, view: JSONObject, large: Boolean): RemoteViews {
            val views = RemoteViews(context.packageName, R.layout.widget_message)
            val counted = view.isNull("emoji") && !view.optBoolean("personal") && view.optString("title") == "Counted"
            if (counted) {
                views.setViewVisibility(R.id.widget_tile, View.GONE)
            } else {
                WidgetCore.tile(views, view, large)
            }
            views.setTextViewText(R.id.widget_title, view.optString("title"))
            WidgetCore.tint(context, views, R.id.widget_title, if (counted) R.color.widget_primary_ink else R.color.widget_ink)
            val text = view.optString("text")
            views.setViewVisibility(R.id.widget_text, WidgetCore.shown(text.isNotEmpty()))
            views.setTextViewText(R.id.widget_text, text)
            views.setViewVisibility(R.id.widget_action, View.VISIBLE)
            views.setTextViewText(R.id.widget_action, view.optString("action"))
            views.setOnClickPendingIntent(R.id.widget_root, WidgetCore.link(context, view.optString("open")))
            views.setContentDescription(R.id.widget_root, view.optString("description"))
            return views
        }
    }
}

class CountedListWidget : AppWidgetProvider() {
    override fun onUpdate(context: Context, manager: AppWidgetManager, ids: IntArray) {
        render(context, manager, ids)
    }

    override fun onAppWidgetOptionsChanged(context: Context, manager: AppWidgetManager, id: Int, options: Bundle) {
        render(context, manager, intArrayOf(id))
    }

    override fun onEnabled(context: Context) = WidgetCore.schedule(context)

    override fun onDisabled(context: Context) = WidgetCore.unschedule(context)

    companion object {
        private const val HEADER_DP = 44
        private const val ROW_DP = 48

        fun ids(context: Context): IntArray =
            AppWidgetManager.getInstance(context).getAppWidgetIds(ComponentName(context, CountedListWidget::class.java))

        fun render(context: Context, manager: AppWidgetManager, ids: IntArray) {
            if (ids.isEmpty()) return
            WidgetCore.watchFont(context)
            val json = WidgetCore.withKey(context) { key ->
                WidgetCore.list(context.filesDir.path, key, WidgetCore.lang(), WidgetCore.now(), WidgetCore.offset())
            } ?: return
            val list = runCatching { JSONObject(json) }.getOrNull() ?: return
            for (id in ids) {
                val height = manager.getAppWidgetOptions(id).getInt(AppWidgetManager.OPTION_APPWIDGET_MAX_HEIGHT)
                manager.updateAppWidget(id, remote(context, list, height))
            }
        }

        // The rows that fit the widget's height at the phone's text size; the rest wait in the app.
        private fun remote(context: Context, list: JSONObject, height: Int): RemoteViews {
            val large = WidgetCore.large(context)
            val views = RemoteViews(context.packageName, R.layout.widget_list)
            val time = list.optString("time").takeIf { !list.isNull("time") && it.isNotEmpty() && !large }
            views.setViewVisibility(R.id.widget_time, WidgetCore.shown(time != null))
            views.setTextViewText(R.id.widget_time, time ?: "")
            val empty = list.optString("empty").takeIf { !list.isNull("empty") && it.isNotEmpty() }
            views.setViewVisibility(R.id.widget_text, WidgetCore.shown(empty != null))
            views.setTextViewText(R.id.widget_text, empty ?: "")
            views.removeAllViews(R.id.widget_rows)
            val rows = list.optJSONArray("rows") ?: JSONArray()
            val scale = context.resources.configuration.fontScale.coerceAtLeast(1f)
            val fit = if (height <= 0) 3 else ((height - HEADER_DP) / (ROW_DP * scale)).toInt().coerceAtLeast(1)
            for (i in 0 until minOf(rows.length(), fit)) {
                val row = rows.optJSONObject(i) ?: continue
                views.addView(R.id.widget_rows, row(context, row, large))
            }
            views.setOnClickPendingIntent(R.id.widget_root, WidgetCore.link(context, "counted://projects"))
            return views
        }

        private fun row(context: Context, view: JSONObject, large: Boolean): RemoteViews {
            val row = RemoteViews(context.packageName, R.layout.widget_list_row)
            WidgetCore.tile(row, view, large)
            val name = view.optString("name").takeIf { !view.isNull("name") && it.isNotEmpty() }
            val (title, detail) = when {
                view.optBoolean("message") -> view.optString("title") to view.optString("text").ifEmpty { view.optString("action") }
                name != null && view.optBoolean("personal") ->
                    name to listOf(view.optString("title"), view.optString("badge")).filter { it.isNotEmpty() && it != "null" }.joinToString(" · ")
                else -> view.optString("title") to view.optString("label")
            }
            row.setTextViewText(R.id.widget_title, title)
            row.setTextViewText(R.id.widget_label, detail)
            row.setViewVisibility(R.id.widget_label, WidgetCore.shown(detail.isNotEmpty()))
            val amount = view.optString("amount")
            row.setViewVisibility(R.id.widget_amount, WidgetCore.shown(amount.isNotEmpty()))
            row.setTextViewText(R.id.widget_amount, amount)
            WidgetCore.lock(row, R.id.widget_amount, view)
            WidgetCore.tint(context, row, R.id.widget_amount, WidgetCore.toneColor(view.optString("tone")))
            row.setOnClickPendingIntent(R.id.widget_row, WidgetCore.link(context, view.optString("open")))
            row.setContentDescription(R.id.widget_row, view.optString("description"))
            return row
        }
    }
}

class CountedWidgetFontJob : JobService() {
    override fun onStartJob(params: JobParameters): Boolean {
        WidgetCore.reloadAll(this)
        WidgetCore.watchFont(this, again = true)
        return false
    }

    override fun onStopJob(params: JobParameters): Boolean = false
}

// Opened by the launcher when a widget is placed, or reconfigured from its long press: accepts at
// once and hands the widget's id to the app, whose picker sheet chooses its project
// (`counted://widget/<id>`, packages/ui/src/common/deep_link.rs). Shows nothing itself.
class CountedWidgetConfigure : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val id = intent?.extras?.getInt(AppWidgetManager.EXTRA_APPWIDGET_ID, AppWidgetManager.INVALID_APPWIDGET_ID)
            ?: AppWidgetManager.INVALID_APPWIDGET_ID
        if (id == AppWidgetManager.INVALID_APPWIDGET_ID) {
            setResult(RESULT_CANCELED)
            finish()
            return
        }
        setResult(RESULT_OK, Intent().putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, id))
        finish()
        // Below API 31 this runs at placement, where opening the app in front keeps the launcher from
        // ever getting the result, and it cancels the drop; there the placed widget asks for its project.
        if (Build.VERSION.SDK_INT < 31) return
        startActivity(
            Intent(Intent.ACTION_VIEW, Uri.parse("counted://widget/$id")).setPackage(packageName)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        )
    }
}
