package net.kuyawa.apex

import android.content.Context
import org.json.JSONArray

/** One built-in gallery app, mirrored from the shared gallery/apps.json catalog. */
data class CatalogApp(
    val slug: String,
    val appId: String,
    val name: String,
    val version: String,
    val url: String,
    val icon: String,
)

fun parseAppCatalog(raw: String): List<CatalogApp> {
    val array = JSONArray(raw)
    return buildList {
        for (index in 0 until array.length()) {
            val item = array.optJSONObject(index) ?: continue
            val slug = item.optString("slug")
            val appId = item.optString("appId")
            val name = item.optString("name")
            val version = item.optString("version")
            val url = item.optString("url")
            val icon = item.optString("icon")
            if (slug.isBlank() || appId.isBlank() || name.isBlank() || url.isBlank() || icon.isBlank()) continue
            add(CatalogApp(slug, appId, name, version, url, icon))
        }
    }
}

fun loadAppCatalog(context: Context): List<CatalogApp> =
    try {
        val raw = context.assets.open("apps.json").bufferedReader(Charsets.UTF_8).use { it.readText() }
        parseAppCatalog(raw)
    } catch (_: Exception) {
        emptyList()
    }
