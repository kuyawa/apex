package net.kuyawa.apex

import org.json.JSONArray
import org.json.JSONObject

/** One app recently opened from a local APX URI on the Android host. */
data class RecentApp(
    val uri: String,
    val name: String,
    val appId: String,
    val version: String,
    val iconFile: String? = null,
    val lastOpenedAt: Long = 0L,
)

const val MAX_RECENT_APPS = 6

fun encodeRecentApps(apps: List<RecentApp>): String {
    val array = JSONArray()
    for (app in apps) {
        array.put(
            JSONObject()
                .put("uri", app.uri)
                .put("name", app.name)
                .put("appId", app.appId)
                .put("version", app.version)
                .put("iconFile", app.iconFile ?: JSONObject.NULL)
                .put("lastOpenedAt", app.lastOpenedAt)
        )
    }
    return array.toString()
}

fun decodeRecentApps(raw: String?): List<RecentApp> {
    if (raw.isNullOrBlank()) return emptyList()
    return try {
        val array = JSONArray(raw)
        buildList {
            for (index in 0 until array.length()) {
                val item = array.optJSONObject(index) ?: continue
                val uri = item.optString("uri")
                val name = item.optString("name")
                val localUri = uri.startsWith("content://") || uri.startsWith("file://")
                if (!localUri || name.isBlank()) continue
                add(
                    RecentApp(
                        uri = uri,
                        name = name,
                        appId = item.optString("appId"),
                        version = item.optString("version"),
                        iconFile = item.optString("iconFile").ifBlank { null },
                        lastOpenedAt = item.optLong("lastOpenedAt"),
                    )
                )
            }
        }.take(MAX_RECENT_APPS)
    } catch (_: Exception) {
        emptyList()
    }
}

fun addRecentApp(apps: List<RecentApp>, entry: RecentApp): List<RecentApp> =
    (listOf(entry) + apps.filterNot { it.appId == entry.appId }).take(MAX_RECENT_APPS)

fun removeRecentApp(apps: List<RecentApp>, uri: String): List<RecentApp> =
    apps.filterNot { it.uri == uri }
