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
private const val MAX_SUPPORT_IMAGE_BYTES = 2 * 1024 * 1024
private const val MAX_SUPPORT_IMAGES = 16

data class ModuleInfo(
    val name: String,
    val version: String,
    val entry: String,
    val capabilities: List<String>,
    val exports: List<String>,
)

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
    val modules: List<ModuleInfo> = emptyList(),
    val themeHint: String? = null,
    val themeLibrary: String? = null,
)

data class ApxApp(
    val manifest: ManifestInfo,
    val root: LayoutNode,
    val formats: Formats,
    val script: Script?,
    val iconPng: ByteArray?,
    val bytes: ByteArray,
    val supportImages: Map<String, ByteArray> = emptyMap(),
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

private fun isSupportImage(name: String): Boolean {
    if (!name.startsWith("support/")) return false
    val ext = name.substringAfterLast('.', "").lowercase()
    return ext == "png" || ext == "jpg" || ext == "jpeg" || ext == "webp"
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
                else -> if (isSupportImage(name)) MAX_SUPPORT_IMAGE_BYTES else MAX_TEXT_BYTES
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
        if (permission !in setOf("storage", "files", "camera", "internet", "webview", "local_network")) throw ApexError("Unknown permission '$permission'")
        if (permission in permissions) throw ApexError("Duplicate permission '$permission'")
        permissions += permission
    }
    val icon = obj.optString("icon", "").takeIf { it.isNotEmpty() }
    val themeHint = if (obj.has("themeHint") && !obj.isNull("themeHint")) {
        obj.getString("themeHint")
    } else {
        null
    }
    if (themeHint != null && themeHint !in setOf("light", "dark")) {
        throw ApexError("Unknown themeHint '$themeHint'")
    }
    if (themeHint != null && schema == "apx-proto-0") {
        throw ApexError("themeHint requires manifest schema apx-proto-1")
    }
    val themeLibrary = if (obj.has("themeLibrary") && !obj.isNull("themeLibrary")) {
        obj.getString("themeLibrary")
    } else {
        null
    }
    if (themeLibrary != null && schema == "apx-proto-0") {
        throw ApexError("themeLibrary requires manifest schema apx-proto-1")
    }
    if (themeLibrary != null && sharedThemeLibrary(themeLibrary) == null) {
        throw ApexError("Unknown themeLibrary '$themeLibrary'")
    }
    for (path in listOfNotNull(layout, format, script, icon)) {
        if (!safeRelativePath(path)) throw ApexError("Manifest entry has an unsafe path: $path")
    }
    val modules = mutableListOf<ModuleInfo>()
    val moduleArray = obj.optJSONArray("modules") ?: JSONArray()
    for (i in 0 until moduleArray.length()) {
        val module = moduleArray.getJSONObject(i)
        val moduleName = module.getString("name")
        if (!Regex("[A-Za-z0-9._-]{1,64}").matches(moduleName)) throw ApexError("Invalid module name '$moduleName'")
        if (modules.any { it.name == moduleName }) throw ApexError("Duplicate module '$moduleName'")
        val moduleEntry = module.getString("entry")
        if (!safeRelativePath(moduleEntry)) throw ApexError("Module entry has an unsafe path: $moduleEntry")
        val moduleCaps = mutableListOf<String>()
        val capsArray = module.optJSONArray("capabilities") ?: JSONArray()
        for (k in 0 until capsArray.length()) {
            val cap = capsArray.getString(k)
            if (cap != "storage") throw ApexError("Unknown capability '$cap'")
            if (cap !in permissions) throw ApexError("Module '$moduleName' requests unpermitted capability '$cap'")
            if (cap !in moduleCaps) moduleCaps += cap
        }
        val exports = mutableListOf<String>()
        val exportArray = module.getJSONArray("exports")
        for (k in 0 until exportArray.length()) {
            val export = exportArray.getString(k)
            if (!Regex("[A-Za-z_][A-Za-z0-9_]{0,127}").matches(export)) throw ApexError("Invalid module export '$export'")
            if (export in exports) throw ApexError("Module '$moduleName' repeats export '$export'")
            exports += export
        }
        if (exports.isEmpty()) throw ApexError("Module '$moduleName' exports no functions")
        modules += ModuleInfo(moduleName, module.getString("version"), moduleEntry, moduleCaps, exports)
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
        modules = modules,
        themeHint = themeHint,
        themeLibrary = themeLibrary,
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
        val parsedFormats = parseFormats(String(required(manifest.formatPath), StandardCharsets.UTF_8))
        val formats = manifest.themeLibrary?.let { parsedFormats.withSharedTheme(it) } ?: parsedFormats
        var script = manifest.scriptPath?.let {
            parseScript(String(required(it), StandardCharsets.UTF_8))
        }
        if (script != null) {
            val mergedFunctions = LinkedHashMap(script.functions)
            for (import in script.imports) {
                val spec = manifest.modules.firstOrNull { it.name == import }
                    ?: throw ApexError("Imported module '$import' is not declared in the manifest")
                val moduleScript = parseScript(String(required(spec.entry), StandardCharsets.UTF_8))
                if (moduleScript.imports.isNotEmpty()) throw ApexError("Module '${spec.name}' imports another module; nested imports are not supported")
                if (moduleScript.init.isNotEmpty() || moduleScript.actions.isNotEmpty()) {
                    throw ApexError("Module '${spec.name}' must contain functions only (no state or actions)")
                }
                if (moduleScript.functions.size != spec.exports.size) throw ApexError("Module '${spec.name}' exports must list every function")
                for (export in spec.exports) {
                    val fn = moduleScript.functions[export]
                        ?: throw ApexError("Module '${spec.name}' exports missing function '$export'")
                    if (mergedFunctions.containsKey(export)) throw ApexError("Module export '$export' is defined more than once")
                    mergedFunctions[export] = fn
                }
            }
            script = script.copy(functions = mergedFunctions)
        }
        val icon = manifest.iconPath?.let { path ->
            required(path).also(::validatePngIcon)
        }
        val supportImages = entries.entries
            .filter { isSupportImage(it.key) }
            .sortedBy { it.key }
            .associate { it.key to it.value }
        if (supportImages.size > MAX_SUPPORT_IMAGES) {
            throw ApexError("APX bundles more than $MAX_SUPPORT_IMAGES support images")
        }
        return ApxApp(manifest, root, formats, script, icon, bytes, supportImages)
    } catch (e: ApexError) {
        throw e
    } catch (e: Exception) {
        throw ApexError("Could not read APX from $label: ${e.message ?: e.javaClass.simpleName}")
    }
}
