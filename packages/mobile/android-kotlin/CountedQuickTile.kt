// The Quick Settings tile (Q2, docs/plans/personal-tracker-next.md): a tap on a locked phone asks for
// the unlock first, so the form, its suggestions and the home card never show over the lock screen,
// then opens counted://add like the launcher shortcut. Copied next to MainActivity.kt by
// patch_quick_tile in packages/mobile/android.mk.
package dev.dioxus.main

import android.app.PendingIntent
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.service.quicksettings.Tile
import android.service.quicksettings.TileService

class CountedQuickTile : TileService() {
    override fun onStartListening() {
        val tile = qsTile ?: return
        tile.state = Tile.STATE_INACTIVE
        tile.updateTile()
    }

    override fun onClick() = unlockAndRun { open() }

    private fun open() {
        val intent = Intent(Intent.ACTION_VIEW, Uri.parse("counted://add")).setPackage(packageName)
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        if (Build.VERSION.SDK_INT >= 34) {
            startActivityAndCollapse(
                PendingIntent.getActivity(this, 0, intent, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
            )
        } else {
            @Suppress("DEPRECATION")
            startActivityAndCollapse(intent)
        }
    }
}
