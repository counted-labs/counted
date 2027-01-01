// Replaces the MainActivity.kt that `dx bundle` generates. Copied over the generated file by the
// patch_deep_links in packages/mobile/android.mk, in the same step that copies android-res/ - see docs/android.md.
//
// Why: dx's template is `class MainActivity : WryActivity()` with no body, and WryActivity never
// calls setIntent(). With launchMode=singleTask (patched into the manifest by the same step), a
// link tapped while the app is already running arrives through onNewIntent, but getIntent() would
// keep returning the original launch intent - so the Rust side would read a stale URL and the tap
// would only raise the app without navigating. Three lines fix warm-start deep links.
//
// requestPush is what the Rust side calls through JNI (`request_push` in packages/mobile/src/push.rs)
// after sign-in: the POST_NOTIFICATIONS prompt on 13+, then a UnifiedPush registration under our
// VAPID key; the subscription lands in the file CountedPushService.onNewEndpoint writes. The
// distributor is whatever the phone has (ntfy, Sunup, …), else the embedded FCM one in builds that
// include it, else none - and push is off, silently. `dx serve` builds have neither this file nor
// the connector, so the JNI call fails there and push is simply off.
//
// The typealias and package name mirror dx 0.7.9's MainActivity.kt.hbs; keep them in step when
// upgrading the Dioxus CLI.
package dev.dioxus.main

import android.Manifest
import android.content.ActivityNotFoundException
import android.content.ClipData
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Log
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.BackEventCompat
import androidx.activity.OnBackPressedCallback
import androidx.annotation.Keep
import androidx.core.content.FileProvider
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsAnimationCompat
import androidx.core.view.WindowInsetsCompat
import java.io.File
import java.io.FileOutputStream
import java.security.KeyStore
import java.security.SecureRandom
import java.util.Locale
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec
import org.unifiedpush.android.connector.UnifiedPush

typealias BuildConfig = fr.counted.app.BuildConfig

// The store key (docs/plans/security-3.3.0.md §4): 32 random bytes that seal every store file,
// wrapped by an AES-256-GCM key that never leaves the Android Keystore. `store_key.bin` is
// version + IV + ciphertext; it is written tmp, synced, renamed, then read back and unwrapped from
// disk before Rust seals anything with it. Answers a status byte, then the key: 0 ready,
// 1 created, 2 locked (try again later), 3 lost (the Keystore key or its file is gone for good).
// CountedPushService opens it too, never with mayCreate, to read a pushed reminder (backlog 14.8).
internal object StoreKey {
    private const val ALIAS = "counted.store.wrap"
    private const val FILE = "store_key.bin"
    private const val DEBUG_FILE = "store_key.debug"
    private const val VERSION: Byte = 1
    private const val IV = 12
    private val AAD = "counted/store-key/v1".toByteArray()
    const val READY: Byte = 0
    const val CREATED: Byte = 1
    const val LOCKED: Byte = 2
    const val LOST: Byte = 3
    const val NONE: Byte = 4

    private fun keystore() = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }

    fun open(dir: File, mayCreate: Boolean): ByteArray {
        val file = File(dir, FILE)
        val keystore = try {
            keystore()
        } catch (e: Exception) {
            if (file.exists() || !mayCreate) throw e
            Log.e("counted", "no Keystore on this phone", e)
            return byteArrayOf(NONE)
        }
        if (file.exists()) {
            if (!keystore.containsAlias(ALIAS)) return byteArrayOf(LOST)
            val blob = file.readBytes()
            if (blob.size != 1 + IV + 32 + 16 || blob[0] != VERSION) return byteArrayOf(LOST)
            val key = unwrap(keystore, blob) ?: return byteArrayOf(LOCKED)
            debugCopy(dir, key)
            return byteArrayOf(READY) + key
        }
        if (!mayCreate) return byteArrayOf(LOST)
        // An alias with no file under it wraps nothing: left by a launch killed between the two.
        if (keystore.containsAlias(ALIAS)) keystore.deleteEntry(ALIAS)
        // StrongBox can also fail after it made the key, when it is first used. Nothing is wrapped yet,
        // so what a failed try left is dropped and the phone's ordinary Keystore is tried.
        for (strongBox in listOf(true, false)) {
            try {
                make(dir, file, strongBox)?.let { return byteArrayOf(CREATED) + it }
            } catch (e: Exception) {
                Log.e("counted", "store key not made, strongBox=$strongBox", e)
            }
            reset(dir)
        }
        return byteArrayOf(NONE)
    }

    private fun make(dir: File, file: File, strongBox: Boolean): ByteArray? {
        val wrapping = generate(strongBox)
        val key = ByteArray(32).also { SecureRandom().nextBytes(it) }
        val cipher = Cipher.getInstance("AES/GCM/NoPadding").apply { init(Cipher.ENCRYPT_MODE, wrapping) }
        cipher.updateAAD(AAD)
        val blob = byteArrayOf(VERSION) + cipher.iv + cipher.doFinal(key)
        val tmp = File(dir, "$FILE.tmp")
        FileOutputStream(tmp).use { it.write(blob); it.fd.sync() }
        if (!tmp.renameTo(file)) return null
        val back = unwrap(keystore(), file.readBytes())
        if (back == null || !back.contentEquals(key)) return null
        debugCopy(dir, key)
        return key
    }

    fun reset(dir: File) {
        try {
            val keystore = keystore()
            if (keystore.containsAlias(ALIAS)) keystore.deleteEntry(ALIAS)
        } catch (e: Exception) {
            Log.e("counted", "store key alias not deleted", e)
        }
        File(dir, FILE).delete()
        File(dir, DEBUG_FILE).delete()
    }

    private fun unwrap(keystore: KeyStore, blob: ByteArray): ByteArray? = try {
        val wrapping = keystore.getKey(ALIAS, null) as SecretKey
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.DECRYPT_MODE, wrapping, GCMParameterSpec(128, blob, 1, IV))
        cipher.updateAAD(AAD)
        cipher.doFinal(blob, 1 + IV, blob.size - 1 - IV)
    } catch (e: Exception) {
        Log.e("counted", "store key unwrap failed", e)
        null
    }

    private fun generate(strongBox: Boolean): SecretKey {
        val spec = KeyGenParameterSpec.Builder(ALIAS, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setKeySize(256)
            .apply { if (strongBox && Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) setIsStrongBoxBacked(true) }
            .build()
        val generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore")
        generator.init(spec)
        return generator.generateKey()
    }

    // Debug builds only (the e2e APK): the harness reads the store through `run-as` and needs the key
    // to open it. A release build has BuildConfig.DEBUG false, and R8 drops this branch.
    private fun debugCopy(dir: File, key: ByteArray) {
        if (BuildConfig.DEBUG) File(dir, DEBUG_FILE).writeText(key.joinToString("") { "%02x".format(it) })
    }
}

// Rust reaches openUri, shareFile, setLightSystemBars and requestPush through JNI only, which R8
// cannot see: without @Keep the release build strips them and every call fails silently.
@Keep
class MainActivity : WryActivity() {
    // Not FLAG_SECURE: it would also block the user's own screenshots (security-audit-2026-10-14.md L12).
    override fun onCreate(savedInstanceState: Bundle?) {
        // Reopened from the recent apps or rebuilt by the system: the link it once came from is over.
        if (savedInstanceState != null || intent?.let { it.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY != 0 } == true) intent?.data = null
        // WryActivity.onCreate runs Rust's main() again, which panics on its process-wide statics and
        // leaves a blank window: a second activity in one process restarts the process instead.
        if (rustStarted) {
            startActivity(Intent.makeRestartActivityTask(componentName).setData(intent?.data))
            android.os.Process.killProcess(android.os.Process.myPid())
        }
        rustStarted = true
        super.onCreate(savedInstanceState)
        if (Build.VERSION.SDK_INT >= 33) setRecentsScreenshotEnabled(false)
    }

    override fun onStart() {
        super.onStart()
        onScreen = true
    }

    override fun onStop() {
        onScreen = false
        super.onStop()
    }

    companion object {
        private var rustStarted = false
        private var onScreen = false
        private const val PAGE_GONE = "page_gone"
        private const val PAGE_GONE_AGAIN_MS = 30_000L

        // The page's process died (memory, engine crash), called from RustWebViewClient (android.mk).
        // Rust holds the dead page, so the app starts again: at once on screen, at its next opening
        // otherwise. A second death within seconds is left to the system, or it would loop; the time
        // is on disk because this process ends too.
        fun pageProcessGone(context: Context): Boolean {
            if (onScreen) {
                val last = File(context.filesDir, PAGE_GONE)
                if (System.currentTimeMillis() - last.lastModified() in 0 until PAGE_GONE_AGAIN_MS) return false
                last.writeText("1")
                context.startActivity(Intent.makeRestartActivityTask(ComponentName(context, MainActivity::class.java)))
            }
            android.os.Process.killProcess(android.os.Process.myPid())
            return true
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
    }

    // `open_url` and `share_file` in packages/mobile/src/main.rs call these two through JNI. Here
    // rather than in Rust because FileProvider is an androidx class, which JNI's FindClass cannot
    // see from a native thread; a method on the activity runs with the app's class loader.

    // mailto: only today. wry hands links to webbrowser::open, which refuses anything but http(s).
    fun openUri(uri: String): Boolean =
        try {
            startActivity(Intent(Intent.ACTION_SENDTO, Uri.parse(uri)))
            true
        } catch (e: ActivityNotFoundException) {
            false
        }

    // The file must sit under a <cache-path> of res/xml/file_paths.xml, or getUriForFile throws.
    fun shareFile(path: String, mime: String) {
        val uri = FileProvider.getUriForFile(this, "fr.counted.app.fileprovider", File(path))
        val send = Intent(Intent.ACTION_SEND)
            .setType(mime)
            .putExtra(Intent.EXTRA_STREAM, uri)
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        send.clipData = ClipData.newRawUri(null, uri)
        startActivity(Intent.createChooser(send, null))
    }

    // apply_native_theme in packages/mobile/src/main.rs: the status and navigation bar icons follow
    // the chosen theme, not the system mode values-night/ picked them from.
    fun setLightSystemBars(light: Boolean) {
        runOnUiThread {
            val bars = WindowCompat.getInsetsController(window, window.decorView)
            bars.isAppearanceLightStatusBars = light
            bars.isAppearanceLightNavigationBars = light
        }
    }

    fun requestPush(vapid: String, prompt: Boolean) {
        runOnUiThread {
            if (prompt && Build.VERSION.SDK_INT >= 33 &&
                checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
            ) {
                requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), 0)
            }
            UnifiedPush.tryUseCurrentOrDefaultDistributor(this) { success ->
                if (success) {
                    UnifiedPush.register(this, vapid = vapid)
                }
            }
        }
    }

    // Back goes through the AndroidX dispatcher, not WryActivity.onKeyDown: at targetSdk 36 predictive
    // back is on and the system sends no KEYCODE_BACK at all. The callback is enabled while the page
    // has somewhere to go back to or a sheet to close (`_dioxusBackArmed`, NavigationSync in
    // packages/ui/src/common/navigation_sync.rs, reported through `CountedBack.setArmed`), so at the
    // root no callback is enabled and the system plays its back-to-home preview and finishes.
    override val handleBackNavigation: Boolean = false

    // The progress callbacks (API 34+, predictive back on) drive the page's in-app shape through
    // `_countedBackProgress` (PREDICTIVE_BACK_SCRIPT in packages/mobile/src/main.rs): 0..1 with the
    // swipe edge while the finger moves, -1 when cancelled, 2 on commit. Below API 34, and with
    // 3-button navigation, only handleOnBackPressed runs and the page plays its usual back.
    private val back = object : OnBackPressedCallback(false) {
        override fun handleOnBackStarted(backEvent: BackEventCompat) = backProgress(0f, backEvent.swipeEdge)

        override fun handleOnBackProgressed(backEvent: BackEventCompat) =
            backProgress(backEvent.progress, backEvent.swipeEdge)

        override fun handleOnBackCancelled() = backProgress(-1f, BackEventCompat.EDGE_LEFT)

        // The press is handed to the page itself, never to WebView.goBack(): WebView skips a history
        // entry pushed without a user gesture, so a second press with no touch in between had
        // nothing to go back to (navigation_sync.rs). Finishes only if the page has no back handling
        // at all, so a page that never loaded cannot hold the user in.
        override fun handleOnBackPressed() {
            val webView = backWebView ?: return finishBack()
            backProgress(2f, BackEventCompat.EDGE_LEFT)
            webView.evaluateJavascript("!!window._countedBack&&window._countedBack()") {
                if (it != "true") finishBack()
            }
        }

        private fun finishBack() {
            isEnabled = false
            onBackPressedDispatcher.onBackPressed()
        }
    }
    private var backWebView: WebView? = null

    private fun backProgress(progress: Float, edge: Int) {
        val p = "%.4f".format(Locale.ROOT, progress)
        backWebView?.evaluateJavascript("window._countedBackProgress&&window._countedBackProgress($p,$edge)", null)
    }

    // Called from Rust (src/store_key.rs) once per launch, before the first store read. Every
    // failure is "locked", never a plain store.
    fun storeKey(mayCreate: Boolean): ByteArray = try {
        StoreKey.open(filesDir, mayCreate)
    } catch (e: Exception) {
        Log.e("counted", "store key failed", e)
        byteArrayOf(StoreKey.LOCKED)
    }

    fun resetStoreKey(): ByteArray = try {
        StoreKey.reset(filesDir)
        byteArrayOf()
    } catch (e: Exception) {
        Log.e("counted", "store key reset failed", e)
        byteArrayOf()
    }

    // `ui::widgets` through packages/mobile/src/widgets.rs: the widgets placed, then a redraw once
    // the app rewrote their store (CountedWidget.kt), off the thread Rust renders on: it unwraps the
    // store key.
    fun widgetIds(): IntArray = CountedWidget.ids(this)

    fun hasListWidget(): Boolean = CountedListWidget.ids(this).isNotEmpty()

    fun scheduleReminder(hour: Int, minute: Int, anchor: Long, title: String, text: String, ask: Boolean) {
        EveningReminder.schedule(applicationContext, hour, minute, anchor, title, text)
        if (ask && Build.VERSION.SDK_INT >= 33) {
            runOnUiThread {
                if (checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED) {
                    requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), 0)
                }
            }
        }
    }

    fun cancelReminder() = EveningReminder.cancel(applicationContext)

    fun reloadWidgets() {
        val context = applicationContext
        Thread { WidgetCore.reloadAll(context) }.start()
    }

    inner class BackBridge {
        @JavascriptInterface
        fun setArmed(armed: Boolean) {
            runOnUiThread { back.isEnabled = armed }
        }
    }

    // The page learns the keyboard's height from one visualViewport resize at the start of the
    // keyboard's slide; this hands it the slide's duration and curve so the open sheet moves with it
    // (`motion` in packages/ui/src/common/keyboard.rs). On the decor view: the WebView has no parent
    // yet here. API 30+: below, the compat callback runs its own animator, not the keyboard's.
    // `durationMillis` ignores the animator scale; 0 ms (animations off) tells the page to snap.
    override fun onWebViewCreate(webView: WebView) {
        super.onWebViewCreate(webView)
        backWebView = webView
        // Before wry's first load, so the page's first document already sees it.
        webView.addJavascriptInterface(BackBridge(), "CountedBack")
        onBackPressedDispatcher.addCallback(this, back)
        if (Build.VERSION.SDK_INT < 30) return
        val ime = WindowInsetsCompat.Type.ime()
        ViewCompat.setWindowInsetsAnimationCallback(
            window.decorView,
            object : WindowInsetsAnimationCompat.Callback(DISPATCH_MODE_CONTINUE_ON_SUBTREE) {
                override fun onProgress(
                    insets: WindowInsetsCompat,
                    running: MutableList<WindowInsetsAnimationCompat>,
                ): WindowInsetsCompat = insets

                override fun onStart(
                    animation: WindowInsetsAnimationCompat,
                    bounds: WindowInsetsAnimationCompat.BoundsCompat,
                ): WindowInsetsAnimationCompat.BoundsCompat {
                    if (animation.typeMask and ime == 0) return bounds
                    val curve = animation.interpolator ?: return bounds
                    val scale = Settings.Global.getFloat(contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f)
                    val ms = (animation.durationMillis * scale).toLong().coerceAtLeast(0)
                    val points = (0..16).joinToString(",") { "%.4f".format(Locale.ROOT, curve.getInterpolation(it / 16f)) }
                    webView.evaluateJavascript("window._countedKeyboard&&window._countedKeyboard.motion($ms,[$points])", null)
                    return bounds
                }
            },
        )
    }
}
