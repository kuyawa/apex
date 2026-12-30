package net.kuyawa.apex

import android.content.Intent
import android.graphics.Color
import android.net.Uri
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.mutableStateOf
import java.io.File

class MainActivity : ComponentActivity() {
    private val pendingViewUri = mutableStateOf<Uri?>(null)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        HostLan.attachContext(applicationContext)
        enableEdgeToEdge(
            statusBarStyle = SystemBarStyle.dark(Color.TRANSPARENT),
            navigationBarStyle = SystemBarStyle.dark(Color.TRANSPARENT),
        )
        val initialAddress = intent?.dataString?.takeIf { it.startsWith("app:") }
        pendingViewUri.value = apxUriFromIntent(intent, filesDir)
        setContent {
            ApexBrowserApp(initialAddress, pendingViewUri.value) {
                pendingViewUri.value = null
            }
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        apxUriFromIntent(intent, filesDir)?.let { pendingViewUri.value = it }
    }
}

private const val DEBUG_APX_PATH_EXTRA = "net.kuyawa.apex.DEBUG_APX_PATH"

/**
 * `VIEW` content URIs are the APX MIME entry point. The path extra is accepted
 * only in debug builds, and only below the app's `debug-open` folder, so
 * verification can open a pushed file without driving DocumentsUI.
 */
internal fun apxUriFromIntent(intent: Intent?, filesDir: File? = null): Uri? {
    if (intent == null) return null
    if (BuildConfig.DEBUG && filesDir != null) {
        val debugPath = intent.getStringExtra(DEBUG_APX_PATH_EXTRA)
        if (debugPath != null) {
            val root = File(filesDir, "debug-open").canonicalFile
            val file = File(debugPath).canonicalFile
            if (file.path.startsWith(root.path + File.separator) && file.isFile) {
                return Uri.fromFile(file)
            }
        }
    }
    if (intent.action != Intent.ACTION_VIEW) return null
    val data = intent.data ?: return null
    return data.takeIf { it.scheme == "content" }
}
