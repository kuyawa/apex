package net.kuyawa.apex

import android.content.Context
import java.io.File

/** Keeps an installed copy of an APX in app-private storage. */
object InstalledAppStore {
    private fun directory(context: Context, appId: String): File {
        val safeId = appId.map { if (it.isLetterOrDigit() || it == '.' || it == '-' || it == '_') it else '_' }.joinToString("")
        return File(context.filesDir, "installed-apps/$safeId")
    }

    fun installedFile(context: Context, appId: String): File? {
        val file = File(directory(context, appId), "app.apx")
        return file.takeIf { it.isFile }
    }

    fun install(context: Context, app: ApxApp): File {
        val directory = directory(context, app.manifest.id).apply { mkdirs() }
        val file = File(directory, "app.apx")
        val temporary = File(directory, "app.apx.tmp")
        temporary.writeBytes(app.bytes)
        if (!temporary.renameTo(file)) {
            temporary.delete()
            throw ApexError("Could not save the installed package")
        }
        return file
    }
}
