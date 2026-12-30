package net.kuyawa.apex

/** Transient Canvas event and geometry for AppScript's apex.canvas_event/apex.canvas_size builtins. */
object HostCanvas {
    var event: Value = Value.ListValue(emptyList())
        private set
    var width: Long = 0
        private set
    var height: Long = 0
        private set

    fun publish(event: List<Value>, width: Long, height: Long) {
        this.event = Value.ListValue(event)
        this.width = width
        this.height = height
    }

    fun eventValue(): Value = event
    fun sizeValue(): Value = Value.ListValue(listOf(Value.IntValue(width), Value.IntValue(height)))

    fun reset() {
        event = Value.ListValue(emptyList())
        width = 0
        height = 0
    }
}
