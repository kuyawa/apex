package net.kuyawa.apex

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.io.InputStream
import java.net.HttpURLConnection
import java.net.URI
import java.net.URL
import java.nio.charset.StandardCharsets
import java.util.zip.ZipInputStream

const val MAX_DOWNLOAD_BYTES = 8 * 1024 * 1024
private const val MAX_TEXT_BYTES = 1024 * 1024
private const val MAX_MANIFEST_BYTES = 64 * 1024
private const val MAX_ICON_BYTES = 512 * 1024

data class ManifestInfo(
    val schema: String,
    val id: String,
    val name: String,
    val version: String,
    val windowTitle: String,
    val windowWidth: Int,
    val windowHeight: Int,
    val layoutPath: String,
    val formatPath: String,
    val scriptPath: String?,
    val permissions: List<String>,
    val iconPath: String?,
)

data class ApxApp(
    val manifest: ManifestInfo,
    val root: LayoutNode,
    val formats: Map<String, FormatDef>,
    val script: Script?,
    val iconPng: ByteArray?,
    val bytes: ByteArray,
)

data class Address(
    val input: String,
    val displayAddress: String,
    val fetchUrl: String,
    val aliased: Boolean,
)

fun parseAddress(raw: String): Address {
    val entered = raw.trim()
    if (entered.isEmpty()) throw ApexError("Enter an address like kuyawa.net/apex/todo")
    val withScheme = if ("://" in entered) entered else "app://$entered"
    val uri = try {
        URI(withScheme)
    } catch (_: Exception) {
        throw ApexError("Invalid app address: $entered")
    }
    val scheme = uri.scheme?.lowercase()
    if (scheme != "app" && scheme != "https") {
        throw ApexError("Unsupported address scheme '${uri.scheme ?: ""}'; use app:// or https://")
    }
    if (uri.host.isNullOrBlank()) throw ApexError("The address needs a host")
    if (uri.userInfo != null) throw ApexError("Addresses with embedded credentials are not supported")

    var path = uri.rawPath.orEmpty().trimEnd('/')
    if (path.isEmpty()) throw ApexError("The address needs a package path")
    if (!path.lowercase().endsWith(".apx")) path += ".apx"
    val authority = uri.rawAuthority
    val query = uri.rawQuery?.let { "?$it" } ?: ""
    val display = "$scheme://$authority$path$query"
    val fetch = if (scheme == "app") "https://$authority$path$query" else display
    return Address(entered, display, fetch, aliased = scheme == "app")
}

private fun readLimited(input: InputStream, limit: Int): ByteArray {
    val out = ByteArrayOutputStream()
    val buffer = ByteArray(8192)
    var total = 0
    while (true) {
        val n = input.read(buffer)
        if (n < 0) break
        total += n
        if (total > limit) throw ApexError("Downloaded APX is larger than the ${limit / (1024 * 1024)} MiB limit")
        out.write(buffer, 0, n)
    }
    return out.toByteArray()
}

suspend fun fetchApx(address: Address): ByteArray = withContext(Dispatchers.IO) {
    var current = URL(address.fetchUrl)
    var redirects = 0
    while (true) {
        if (current.protocol != "https") throw ApexError("Only HTTPS requests are allowed")
        val conn = current.openConnection() as HttpURLConnection
        try {
            conn.connectTimeout = 15_000
            conn.readTimeout = 15_000
            conn.instanceFollowRedirects = false
            conn.setRequestProperty("Accept", "application/apex, application/octet-stream;q=0.9, */*;q=0.1")
            conn.setRequestProperty("User-Agent", "APEX AppBrowser Android/0.1")
            val code = conn.responseCode
            if (code in 300..399) {
                if (redirects >= 5) throw ApexError("Too many redirects")
                val location = conn.getHeaderField("Location") ?: throw ApexError("HTTP $code without a Location")
                val next = URL(current, location)
                if (next.protocol != "https") throw ApexError("HTTPS response redirected to an insecure address")
                current = next
                redirects++
                continue
            }
            if (code !in 200..299) throw ApexError("HTTPS request failed (HTTP $code)")
            val declared = conn.contentLengthLong
            if (declared > MAX_DOWNLOAD_BYTES) throw ApexError("Downloaded APX is larger than the 8 MiB limit")
            return@withContext readLimited(conn.inputStream, MAX_DOWNLOAD_BYTES)
        } finally {
            conn.disconnect()
        }
    }
    @Suppress("UNREACHABLE_CODE")
    throw ApexError("Could not download the app")
}

private fun zipEntries(bytes: ByteArray): Map<String, ByteArray> {
    val entries = linkedMapOf<String, ByteArray>()
    var total = 0
    ZipInputStream(ByteArrayInputStream(bytes)).use { zip ->
        while (true) {
            val entry = zip.nextEntry ?: break
            if (entry.isDirectory) continue
            val name = entry.name
            if (!safeRelativePath(name)) throw ApexError("APX entry has an unsafe path: $name")
            val limit = when (name) {
                "manifest.json" -> MAX_MANIFEST_BYTES
                "icon.png" -> MAX_ICON_BYTES
                else -> MAX_TEXT_BYTES
            }
            val data = readLimited(zip, limit)
            total += data.size
            if (total > MAX_DOWNLOAD_BYTES) throw ApexError("APX expands beyond the 8 MiB limit")
            entries[name] = data
        }
    }
    return entries
}

private fun safeRelativePath(path: String): Boolean {
    if (path.isEmpty() || path.startsWith("/") || '\\' in path) return false
    return path.split('/').all { it.isNotEmpty() && it != "." && it != ".." }
}

private fun parseManifest(text: String): ManifestInfo {
    val obj = JSONObject(text)
    val schema = obj.getString("schema")
    if (schema != "apx-proto-0" && schema != "apx-proto-1") {
        throw ApexError("Unsupported manifest schema '$schema'")
    }
    val id = obj.getString("id")
    if (!Regex("[A-Za-z0-9._-]{1,128}").matches(id)) throw ApexError("Invalid app id '$id'")
    val name = obj.getString("name")
    if (name.isBlank()) throw ApexError("App name is empty")
    val version = obj.getString("version")
    val window = obj.getJSONObject("window")
    val entry = obj.getJSONObject("entry")
    val layout = entry.getString("layout")
    val format = entry.getString("format")
    val script = entry.optString("script", "").takeIf { it.isNotEmpty() }
    val permissions = mutableListOf<String>()
    val permissionArray = obj.optJSONArray("permissions") ?: JSONArray()
    for (i in 0 until permissionArray.length()) {
        val permission = permissionArray.getString(i)
        if (permission !in setOf("storage")) throw ApexError("Unknown permission '$permission'")
        if (permission in permissions) throw ApexError("Duplicate permission '$permission'")
        permissions += permission
    }
    val icon = obj.optString("icon", "").takeIf { it.isNotEmpty() }
    for (path in listOfNotNull(layout, format, script, icon)) {
        if (!safeRelativePath(path)) throw ApexError("Manifest entry has an unsafe path: $path")
    }
    return ManifestInfo(
        schema = schema,
        id = id,
        name = name,
        version = version,
        windowTitle = window.getString("title"),
        windowWidth = window.getInt("width"),
        windowHeight = window.getInt("height"),
        layoutPath = layout,
        formatPath = format,
        scriptPath = script,
        permissions = permissions,
        iconPath = icon,
    )
}

private fun validatePngIcon(bytes: ByteArray) {
    if (bytes.size > MAX_ICON_BYTES) throw ApexError("App icon is larger than 512 KiB")
    val signature = byteArrayOf(137.toByte(), 80, 78, 71, 13, 10, 26, 10)
    if (bytes.size < 24 || !bytes.copyOfRange(0, 8).contentEquals(signature)) {
        throw ApexError("App icon is not a PNG")
    }
    fun be32(offset: Int): Int =
        ((bytes[offset].toInt() and 0xff) shl 24) or
            ((bytes[offset + 1].toInt() and 0xff) shl 16) or
            ((bytes[offset + 2].toInt() and 0xff) shl 8) or
            (bytes[offset + 3].toInt() and 0xff)
    val width = be32(16)
    val height = be32(20)
    if (width < 32 || height < 32 || width > 1024 || height > 1024) {
        throw ApexError("App icon must be 32–1024 pixels per side")
    }
    if (width != height) throw ApexError("App icon must be square")
}

fun loadApx(bytes: ByteArray, label: String): ApxApp {
    try {
        val entries = zipEntries(bytes)
        val manifestBytes = entries["manifest.json"] ?: throw ApexError("manifest.json is missing from the APX")
        val manifest = parseManifest(String(manifestBytes, StandardCharsets.UTF_8))
        fun required(path: String): ByteArray =
            entries[path] ?: throw ApexError("'$path' is missing from the APX")
        val root = parseLayout(String(required(manifest.layoutPath), StandardCharsets.UTF_8))
        val formats = parseFormats(String(required(manifest.formatPath), StandardCharsets.UTF_8))
        val script = manifest.scriptPath?.let {
            parseScript(String(required(it), StandardCharsets.UTF_8))
        }
        val icon = manifest.iconPath?.let { path ->
            required(path).also(::validatePngIcon)
        }
        return ApxApp(manifest, root, formats, script, icon, bytes)
    } catch (e: ApexError) {
        throw e
    } catch (e: Exception) {
        throw ApexError("Could not read APX from $label: ${e.message ?: e.javaClass.simpleName}")
    }
}
