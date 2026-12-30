package net.kuyawa.apex

import com.google.zxing.BarcodeFormat
import com.google.zxing.BinaryBitmap
import com.google.zxing.DecodeHintType
import com.google.zxing.MultiFormatReader
import com.google.zxing.PlanarYUVLuminanceSource
import com.google.zxing.common.HybridBinarizer

/** Pure grayscale QR decoder (no Android types) so it is JVM-unit-testable. */
object QrDecoder {
    fun decode(data: ByteArray, width: Int, height: Int): String? {
        if (data.size < width * height || width <= 0 || height <= 0) return null
        val source = PlanarYUVLuminanceSource(data, width, height, 0, 0, width, height, false)
        val hints = mapOf(
            DecodeHintType.POSSIBLE_FORMATS to listOf(BarcodeFormat.QR_CODE),
            DecodeHintType.TRY_HARDER to true,
        )
        return try {
            val reader = MultiFormatReader().apply { setHints(hints) }
            reader.decode(BinaryBitmap(HybridBinarizer(source))).text
        } catch (_: Exception) {
            null
        }
    }

    fun rotateY(data: ByteArray, width: Int, height: Int, degrees: Int): Triple<ByteArray, Int, Int> {
        if (degrees % 360 == 0) return Triple(data, width, height)
        val out = ByteArray(width * height)
        when (degrees % 360) {
            90 -> for (y in 0 until height) for (x in 0 until width) out[x * height + (height - 1 - y)] = data[y * width + x]
            180 -> for (i in out.indices) out[out.lastIndex - i] = data[i]
            270 -> for (y in 0 until height) for (x in 0 until width) out[(width - 1 - x) * height + y] = data[y * width + x]
            else -> return Triple(data, width, height)
        }
        return Triple(out, height, width)
    }
}
