package net.kuyawa.apex

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue

/** Host-owned bridge between the synchronous script request and Android's async picker. */
object HostFilePicker {
    var request by mutableStateOf(0L)
    var pickedPath: String = ""
    var originalName: String = ""

    fun reset() {
        request = 0L
        pickedPath = ""
        originalName = ""
    }
}
