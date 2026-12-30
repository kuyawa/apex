package net.kuyawa.apex

import android.content.Context
import android.database.Cursor
import android.database.sqlite.SQLiteDatabase

/** Host-owned app-private SQLite connection for the current Running app. */
object SqliteHost {
    private var database: SQLiteDatabase? = null

    fun isOpen(): Boolean = database?.isOpen == true

    fun close() {
        try {
            database?.close()
        } finally {
            database = null
        }
    }

    fun open(context: Context, appId: String) {
        close()
        val file = context.getDatabasePath("$appId.sqlite")
        if (appId == "net.kuyawa.expenses" && !file.exists()) {
            val legacy = context.getDatabasePath("net.kuyawa.expensesdb.sqlite")
            if (legacy.isFile) {
                file.parentFile?.mkdirs()
                legacy.copyTo(file, overwrite = false)
            }
        }
        file.parentFile?.mkdirs()
        database = SQLiteDatabase.openOrCreateDatabase(file, null)
    }

    private fun params(values: List<Value>): Array<Any?> = values.map { value ->
        when (value) {
            is Value.IntValue -> value.value
            is Value.TextValue -> value.value
            is Value.BoolValue -> if (value.value) 1L else 0L
            is Value.ListValue -> throw ApexError("SQLite parameters cannot be lists")
        }
    }.toTypedArray()

    fun execute(sql: String, values: List<Value>): Long {
        val db = database ?: throw ApexError("SQLite storage is not open")
        return try {
            db.execSQL(sql, params(values))
            db.rawQuery("SELECT changes()", null).use { cursor ->
                if (cursor.moveToFirst()) cursor.getLong(0) else 0L
            }
        } catch (e: Exception) {
            throw ApexError("SQLite exec failed: ${e.message ?: "unknown error"}")
        }
    }

    fun query(sql: String, values: List<Value>): List<List<Value>> {
        val db = database ?: throw ApexError("SQLite storage is not open")
        val rows = mutableListOf<List<Value>>()
        return try {
            db.rawQuery(sql, params(values).map { it?.toString() ?: "null" }.toTypedArray()).use { cursor ->
                while (cursor.moveToNext()) rows += readRow(cursor)
            }
            rows
        } catch (e: Exception) {
            throw ApexError("SQLite query failed: ${e.message ?: "unknown error"}")
        }
    }

    private fun readRow(cursor: Cursor): List<Value> {
        val row = mutableListOf<Value>()
        for (index in 0 until cursor.columnCount) {
            row += when (cursor.getType(index)) {
                Cursor.FIELD_TYPE_NULL -> Value.TextValue("")
                Cursor.FIELD_TYPE_INTEGER -> Value.IntValue(cursor.getLong(index))
                Cursor.FIELD_TYPE_FLOAT -> Value.TextValue(cursor.getDouble(index).toString())
                Cursor.FIELD_TYPE_STRING -> Value.TextValue(cursor.getString(index))
                Cursor.FIELD_TYPE_BLOB -> throw ApexError("SQLite BLOB values are not supported by AppScript")
                else -> throw ApexError("Unknown SQLite column type")
            }
        }
        return row
    }
}
