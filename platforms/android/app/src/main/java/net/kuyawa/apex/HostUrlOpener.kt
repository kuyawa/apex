package net.kuyawa.apex

import android.content.Context
import android.content.Intent
import android.net.Uri

/** Host bridge for opening only explicitly safe web URLs from an app action. */
object HostUrlOpener {
    @Volatile var context: Context? = null

    fun open(value: String): Boolean {
        val uri = try { Uri.parse(value.trim()) } catch (_: Exception) { return false }
        val scheme = uri.scheme?.lowercase() ?: return false
        if (scheme != "http" && scheme != "https") return false
        val active = context ?: return false
        return try {
            val intent = Intent(Intent.ACTION_VIEW, uri).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            active.startActivity(intent)
            true
        } catch (_: Exception) {
            false
        }
    }
}
