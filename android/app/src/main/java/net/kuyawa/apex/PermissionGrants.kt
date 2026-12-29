package net.kuyawa.apex

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject
import java.security.MessageDigest

internal const val PERMISSION_GRANTS_PREFS = "apex.permission-grants"

internal data class RememberedPermissionGrant(
    val version: String,
    val sha256: String,
    val granted: Set<String>,
)

internal fun sha256Hex(bytes: ByteArray): String =
    MessageDigest.getInstance("SHA-256").digest(bytes)
        .joinToString("") { "%02x".format(it) }

internal fun encodePermissionGrant(grant: RememberedPermissionGrant): String =
    JSONObject()
        .put("version", grant.version)
        .put("sha256", grant.sha256)
        .put("granted", JSONArray(grant.granted.sorted()))
        .toString()

internal fun decodePermissionGrant(raw: String?): RememberedPermissionGrant? {
    if (raw.isNullOrBlank()) return null
    return try {
        val json = JSONObject(raw)
        val version = json.optString("version")
        val sha256 = json.optString("sha256")
        if (version.isBlank() || sha256.length != 64) return null
        val granted = json.optJSONArray("granted") ?: return null
        val names = buildSet {
            for (index in 0 until granted.length()) {
                granted.optString(index).takeIf { it.isNotBlank() }?.let(::add)
            }
        }
        RememberedPermissionGrant(version, sha256, names)
    } catch (_: Exception) {
        null
    }
}

/** Returns the saved choices only when the full package fingerprint matches. */
internal fun RememberedPermissionGrant.choicesFor(
    version: String,
    sha256: String,
    permissions: List<String>,
): Map<String, Boolean>? {
    if (this.version != version || this.sha256 != sha256) return null
    return permissions.associateWith { it in granted }
}

internal fun rememberedPermissionChoices(context: Context, app: ApxApp): Map<String, Boolean>? {
    val raw = context.getSharedPreferences(PERMISSION_GRANTS_PREFS, Context.MODE_PRIVATE)
        .getString(app.manifest.id, null)
    return decodePermissionGrant(raw)?.choicesFor(
        app.manifest.version,
        sha256Hex(app.bytes),
        app.manifest.permissions,
    )
}

internal fun rememberPermissionChoices(
    context: Context,
    app: ApxApp,
    choices: Map<String, Boolean>,
) {
    val grant = RememberedPermissionGrant(
        version = app.manifest.version,
        sha256 = sha256Hex(app.bytes),
        granted = choices.filterValues { it }.keys,
    )
    context.getSharedPreferences(PERMISSION_GRANTS_PREFS, Context.MODE_PRIVATE)
        .edit().putString(app.manifest.id, encodePermissionGrant(grant)).apply()
}
