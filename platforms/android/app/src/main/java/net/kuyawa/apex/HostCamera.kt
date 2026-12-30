package net.kuyawa.apex

import android.content.Context
import android.os.Handler
import android.os.Looper
import android.util.Log
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.camera.core.ImageCapture
import androidx.camera.core.ImageCaptureException
import androidx.camera.core.ImageProxy
import java.io.File
import java.util.concurrent.Executors

/** Host-owned camera bridge between Compose camera previews and script calls. */
object HostCamera {
    @Volatile private var capture: ImageCapture? = null
    @Volatile private var appContext: Context? = null
    private val captureExecutor = Executors.newSingleThreadExecutor()

    fun install(context: Context, imageCapture: ImageCapture) {
        appContext = context.applicationContext
        capture = imageCapture
    }

    fun release(imageCapture: ImageCapture) {
        if (capture === imageCapture) capture = null
    }

    fun reset() {
        capture = null
        lastResult = ""
        pending = false
    }

    /** Token incremented on the main thread after a capture attempt completes. */
    var resultToken by mutableStateOf(0L)
        private set
    /** Absolute path of the last successful capture, or empty on failure. */
    var lastResult by mutableStateOf("")
        private set
    var pending by mutableStateOf(false)
        private set

    private val mainHandler = Handler(Looper.getMainLooper())

    /** Start one still capture into app cache. Returns false if it cannot start. */
    fun captureStill(): Boolean {
        if (pending) return false
        val active = capture ?: run {
            Log.w("ApexCamera", "capture requested without an active ImageCapture")
            return false
        }
        val context = appContext ?: return false
        val directory = File(context.cacheDir, "camera-captures").apply { mkdirs() }
        val file = File(directory, "capture-${System.currentTimeMillis()}.jpg")
        val options = ImageCapture.OutputFileOptions.Builder(file).build()
        pending = true
        lastResult = ""
        try {
            active.takePicture(
                options,
                captureExecutor,
                object : ImageCapture.OnImageSavedCallback {
                    override fun onImageSaved(outputFileResults: ImageCapture.OutputFileResults) {
                        Log.i("ApexCamera", "capture saved ${file.absolutePath}")
                        mainHandler.post {
                            lastResult = file.absolutePath
                            pending = false
                            resultToken += 1
                        }
                    }

                    override fun onError(exception: ImageCaptureException) {
                        Log.e("ApexCamera", "capture failed", exception)
                        file.delete()
                        mainHandler.post {
                            lastResult = ""
                            pending = false
                            resultToken += 1
                        }
                    }
                },
            )
        } catch (error: Exception) {
            Log.e("ApexCamera", "capture did not start", error)
            pending = false
            file.delete()
            return false
        }
        return true
    }

    fun decodeQr(image: ImageProxy): String? {
        val plane = image.planes.firstOrNull() ?: return null
        val width = image.width
        val height = image.height
        if (width <= 0 || height <= 0) return null
        // YUV_420_888's Y plane may contain row padding; pack just the pixels.
        val packed = ByteArray(width * height)
        val buffer = plane.buffer.duplicate()
        val base = buffer.position()
        val rowStride = plane.rowStride
        val pixelStride = plane.pixelStride
        for (row in 0 until height) {
            for (column in 0 until width) {
                packed[row * width + column] = buffer.get(base + row * rowStride + column * pixelStride)
            }
        }
        val (data, rotatedWidth, rotatedHeight) =
            QrDecoder.rotateY(packed, width, height, image.imageInfo.rotationDegrees)
        return QrDecoder.decode(data, rotatedWidth, rotatedHeight)
    }
}
