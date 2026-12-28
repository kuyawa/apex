package net.kuyawa.apex

import org.json.JSONArray
import org.json.JSONObject
import java.io.File

const val TODO2_APP_ID = "net.kuyawa.todo2"

/** Loads the same {"version":1,"tasks":[...]} document as the desktop host. */
fun loadTodo2Store(runtime: ScriptRuntime, file: File) {
    if (!file.exists()) return
    val doc = JSONObject(file.readText())
    if (doc.getInt("version") != 1) throw ApexError("Unsupported tasks.json version")
    val array = doc.getJSONArray("tasks")
    val todos = mutableListOf<Value>()
    val done = mutableListOf<Value>()
    val priorities = mutableListOf<Value>()
    var remaining = 0L
    for (i in 0 until array.length()) {
        val task = array.getJSONObject(i)
        val priority = task.getString("priority")
        if (priority !in setOf("High", "Normal", "Low")) {
            throw ApexError("Task ${i + 1} has invalid priority '$priority'")
        }
        todos += Value.TextValue(task.getString("text"))
        val isDone = task.getBoolean("done")
        done += Value.BoolValue(isDone)
        priorities += Value.TextValue(priority)
        if (!isDone) remaining++
    }
    runtime.state["todos"] = Value.ListValue(todos)
    runtime.state["done"] = Value.ListValue(done)
    runtime.state["priorities"] = Value.ListValue(priorities)
    runtime.state["remaining"] = Value.IntValue(remaining)
    runtime.state["selected"] = Value.IntValue(-1)
    runtime.state["selection_message"] = Value.TextValue("No task selected")
    runtime.state["draft"] = Value.TextValue("")
}

fun saveTodo2Store(runtime: ScriptRuntime, file: File) {
    fun list(name: String): List<Value> =
        (runtime.state[name] as? Value.ListValue)?.items
            ?: throw ApexError("ToDo state '$name' is not a list")
    val todos = list("todos")
    val done = list("done")
    val priorities = list("priorities")
    if (todos.size != done.size || todos.size != priorities.size) {
        throw ApexError("ToDo task lists are not aligned")
    }
    val tasks = JSONArray()
    for (i in todos.indices) {
        val text = (todos[i] as? Value.TextValue)?.value
            ?: throw ApexError("ToDo task $i is not text")
        val isDone = (done[i] as? Value.BoolValue)?.value
            ?: throw ApexError("ToDo done flag $i is not a bool")
        val priority = (priorities[i] as? Value.TextValue)?.value
            ?: throw ApexError("ToDo priority $i is not text")
        tasks.put(JSONObject().put("text", text).put("done", isDone).put("priority", priority))
    }
    val document = JSONObject().put("version", 1).put("tasks", tasks)
    file.parentFile?.mkdirs()
    val temp = File(file.parentFile, "${file.name}.tmp")
    temp.writeText(document.toString(2) + "\n")
    if (!temp.renameTo(file)) {
        file.writeText(temp.readText())
        temp.delete()
    }
}
