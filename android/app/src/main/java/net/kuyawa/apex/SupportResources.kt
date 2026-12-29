package net.kuyawa.apex

import android.content.Context
import java.io.File

/** App-bundled support images, copied to an app-scoped cache path. */
object SupportResources {
    private var paths: Map<String, String> = emptyMap()

    fun install(context: Context, appId: String, images: Map<String, ByteArray>) {
        val safeId = appId.filter { it.isLetterOrDigit() || it == '.' || it == '-' || it == '_' }
        val root = File(context.cacheDir, "support-$safeId")
        val installed = linkedMapOf<String, String>()
        for ((name, bytes) in images.toSortedMap()) {
            val relative = name.removePrefix("support/")
            if (relative.isEmpty() || relative.startsWith("/") || ".." in relative.split('/')) continue
            val target = File(root, relative)
            target.parentFile?.mkdirs()
            target.writeBytes(bytes)
            installed[name] = target.absolutePath
        }
        paths = installed
    }

    fun clear() {
        paths = emptyMap()
    }

    fun names(): List<String> = paths.keys.sorted()

    fun paths(): List<String> = names().mapNotNull { paths[it] }

    fun labels(): List<String> = names().map { File(it).name }
}
