package net.kuyawa.apex

import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.snapshots.SnapshotStateMap

class ApexError(message: String) : Exception(message)

sealed interface Value {
    data class IntValue(val value: Long) : Value
    data class TextValue(val value: String) : Value
    data class BoolValue(val value: Boolean) : Value
    data class ListValue(val items: List<Value>) : Value
}

fun Value.displayText(): String? = when (this) {
    is Value.IntValue -> value.toString()
    is Value.TextValue -> value
    is Value.BoolValue -> value.toString()
    is Value.ListValue -> null
}

enum class LayoutKind {
    SCENE, CENTER, SCREEN, HEADER, FOOTER, SIDES, LABEL, STACK, ROW,
    BUTTON, TEXTFIELD, LIST, CHECKLIST, TABLE
}

data class LayoutNode(
    val kind: LayoutKind,
    val text: String? = null,
    val format: String? = null,
    val bind: String? = null,
    val action: String? = null,
    val submit: String? = null,
    val placeholder: String? = null,
    val select: String? = null,
    val checked: String? = null,
    val toggle: String? = null,
    val delete: String? = null,
    val badge: String? = null,
    val cycle: String? = null,
    val onselect: String? = null,
    val empty: String? = null,
    val fill: Boolean = false,
    val enabled: String? = null,
    val nowrap: Boolean = false,
    val square: Boolean = false,
    val children: List<LayoutNode> = emptyList(),
)

data class FormatDef(
    val background: Long? = null,
    val color: Long? = null,
    val size: Float? = null,
)

private enum class TokKind {
    IDENT, STRING, LBRACE, RBRACE, LPAREN, RPAREN, LBRACKET, RBRACKET, COMMA,
    EQ, EQEQ, NE, LT, LE, GT, GE, PLUS, MINUS, STAR, SLASH, EOF
}

private data class Tok(val kind: TokKind, val text: String, val line: Int)

private fun lex(source: String): List<Tok> {
    val out = mutableListOf<Tok>()
    source.lines().forEachIndexed { index, line ->
        val lineNo = index + 1
        val trimmed = line.trimStart()
        if (trimmed.isEmpty() || trimmed.startsWith("#")) return@forEachIndexed
        var i = 0
        while (i < line.length) {
            val c = line[i]
            when {
                c.isWhitespace() -> i++
                c == '{' -> { out += Tok(TokKind.LBRACE, "{", lineNo); i++ }
                c == '}' -> { out += Tok(TokKind.RBRACE, "}", lineNo); i++ }
                c == '(' -> { out += Tok(TokKind.LPAREN, "(", lineNo); i++ }
                c == ')' -> { out += Tok(TokKind.RPAREN, ")", lineNo); i++ }
                c == '[' -> { out += Tok(TokKind.LBRACKET, "[", lineNo); i++ }
                c == ']' -> { out += Tok(TokKind.RBRACKET, "]", lineNo); i++ }
                c == ',' -> { out += Tok(TokKind.COMMA, ",", lineNo); i++ }
                c == '+' -> { out += Tok(TokKind.PLUS, "+", lineNo); i++ }
                c == '-' -> { out += Tok(TokKind.MINUS, "-", lineNo); i++ }
                c == '*' -> { out += Tok(TokKind.STAR, "*", lineNo); i++ }
                c == '/' -> { out += Tok(TokKind.SLASH, "/", lineNo); i++ }
                c == '=' -> {
                    if (i + 1 < line.length && line[i + 1] == '=') {
                        out += Tok(TokKind.EQEQ, "==", lineNo); i += 2
                    } else {
                        out += Tok(TokKind.EQ, "=", lineNo); i++
                    }
                }
                c == '!' -> {
                    if (i + 1 < line.length && line[i + 1] == '=') {
                        out += Tok(TokKind.NE, "!=", lineNo); i += 2
                    } else {
                        throw ApexError("line $lineNo: only != is supported")
                    }
                }
                c == '<' -> {
                    if (i + 1 < line.length && line[i + 1] == '=') {
                        out += Tok(TokKind.LE, "<=", lineNo); i += 2
                    } else {
                        out += Tok(TokKind.LT, "<", lineNo); i++
                    }
                }
                c == '>' -> {
                    if (i + 1 < line.length && line[i + 1] == '=') {
                        out += Tok(TokKind.GE, ">=", lineNo); i += 2
                    } else {
                        out += Tok(TokKind.GT, ">", lineNo); i++
                    }
                }
                c == '"' -> {
                    i++
                    val value = StringBuilder()
                    var closed = false
                    while (i < line.length) {
                        val ch = line[i++]
                        if (ch == '"') {
                            closed = true
                            break
                        }
                        if (ch == '\\') {
                            if (i >= line.length) throw ApexError("line $lineNo: unterminated escape")
                            when (val escaped = line[i++]) {
                                'n' -> value.append('\n')
                                'r' -> value.append('\r')
                                't' -> value.append('\t')
                                '"' -> value.append('"')
                                '\\' -> value.append('\\')
                                else -> throw ApexError("line $lineNo: unsupported escape \\$escaped")
                            }
                        } else {
                            value.append(ch)
                        }
                    }
                    if (!closed) throw ApexError("line $lineNo: unterminated string")
                    out += Tok(TokKind.STRING, value.toString(), lineNo)
                }
                else -> {
                    val start = i
                    while (i < line.length && !line[i].isWhitespace() &&
                        line[i] !in "{}()[],=!<>+-*/\""
                    ) i++
                    if (i == start) throw ApexError("line $lineNo: unexpected '${line[i]}'")
                    out += Tok(TokKind.IDENT, line.substring(start, i), lineNo)
                }
            }
        }
    }
    out += Tok(TokKind.EOF, "", source.lines().size)
    return out
}

private class Parser(private val tokens: List<Tok>) {
    var pos = 0

    fun peek(): Tok = tokens[pos]
    fun next(): Tok = tokens[pos++]
    fun at(kind: TokKind): Boolean = peek().kind == kind
    fun atIdent(word: String): Boolean = peek().kind == TokKind.IDENT && peek().text == word

    fun expect(kind: TokKind, what: String): Tok {
        val t = peek()
        if (t.kind != kind) throw ApexError("line ${t.line}: expected $what, found '${t.text}'")
        pos++
        return t
    }

    fun ident(): String = expect(TokKind.IDENT, "an identifier").text
    fun string(): String = expect(TokKind.STRING, "a string").text

    fun word(): String {
        val t = expect(TokKind.IDENT, "a value")
        return t.text
    }
}

private val layoutProperties = setOf(
    "format", "bind", "action", "submit", "placeholder", "select", "checked",
    "toggle", "delete", "badge", "cycle", "onselect", "empty", "fill",
    "enabled", "nowrap", "square"
)

fun parseLayout(source: String): LayoutNode {
    val p = Parser(lex(source))
    val root = parseLayoutNode(p)
    if (root.kind != LayoutKind.SCENE) throw ApexError("layout must start with scene")
    if (!p.at(TokKind.EOF)) throw ApexError("unexpected content after scene")
    return root
}

private fun parseLayoutNode(p: Parser): LayoutNode {
    val word = p.ident()
    val kind = try {
        LayoutKind.valueOf(word.uppercase())
    } catch (_: IllegalArgumentException) {
        throw ApexError("line ${p.peek().line}: unknown layout node '$word'")
    }
    val text = if (p.at(TokKind.STRING)) p.next().text else null
    p.expect(TokKind.LBRACE, "'{'")
    var format: String? = null
    var bind: String? = null
    var action: String? = null
    var submit: String? = null
    var placeholder: String? = null
    var select: String? = null
    var checked: String? = null
    var toggle: String? = null
    var delete: String? = null
    var badge: String? = null
    var cycle: String? = null
    var onselect: String? = null
    var empty: String? = null
    var fill = false
    var enabled: String? = null
    var nowrap = false
    var square = false
    val children = mutableListOf<LayoutNode>()
    while (!p.at(TokKind.RBRACE)) {
        if (!p.at(TokKind.IDENT)) throw ApexError("line ${p.peek().line}: expected a property or node")
        val name = p.peek().text
        if (name in layoutProperties) {
            p.next()
            val v = p.next().text
            when (name) {
                "format" -> format = v
                "bind" -> bind = v
                "action" -> action = v
                "submit" -> submit = v
                "placeholder" -> placeholder = v
                "select" -> select = v
                "checked" -> checked = v
                "toggle" -> toggle = v
                "delete" -> delete = v
                "badge" -> badge = v
                "cycle" -> cycle = v
                "onselect" -> onselect = v
                "empty" -> empty = v
                "fill" -> fill = v == "true"
                "enabled" -> enabled = v
                "nowrap" -> nowrap = v == "true"
                "square" -> square = v == "true"
            }
        } else {
            children += parseLayoutNode(p)
        }
    }
    p.expect(TokKind.RBRACE, "'}'")
    return LayoutNode(
        kind, text, format, bind, action, submit, placeholder, select, checked,
        toggle, delete, badge, cycle, onselect, empty, fill, enabled, nowrap,
        square, children
    )
}

fun parseFormats(source: String): Map<String, FormatDef> {
    val p = Parser(lex(source))
    val out = linkedMapOf<String, FormatDef>()
    while (!p.at(TokKind.EOF)) {
        if (!p.atIdent("format")) throw ApexError("line ${p.peek().line}: expected format")
        p.next()
        val name = p.string()
        p.expect(TokKind.LBRACE, "'{'")
        var background: Long? = null
        var color: Long? = null
        var size: Float? = null
        while (!p.at(TokKind.RBRACE)) {
            val property = p.ident()
            val value = p.next().text
            when (property) {
                "background" -> background = parseHex(value)
                "color" -> color = parseHex(value)
                "size" -> size = value.toFloatOrNull()
                    ?: throw ApexError("size must be a number")
                else -> throw ApexError("unknown format property '$property'")
            }
        }
        p.expect(TokKind.RBRACE, "'}'")
        if (out.put(name, FormatDef(background, color, size)) != null) {
            throw ApexError("duplicate format '$name'")
        }
    }
    if (out.isEmpty()) throw ApexError("format file contains no formats")
    return out
}

private fun parseHex(value: String): Long {
    if (!Regex("#[0-9a-fA-F]{6}").matches(value)) {
        throw ApexError("color '$value' must be six hex digits")
    }
    return 0xFF000000 or value.substring(1).toLong(16)
}

sealed interface Expr {
    data class IntLit(val value: Long) : Expr
    data class TextLit(val value: String) : Expr
    data class BoolLit(val value: Boolean) : Expr
    data class ListLit(val items: List<Expr>) : Expr
    data class Var(val name: String) : Expr
    data class Neg(val value: Expr) : Expr
    data class Binary(val op: String, val left: Expr, val right: Expr) : Expr
    data class Call(val name: String, val args: List<Expr>) : Expr
}

sealed interface Stmt {
    data class Assign(val name: String, val expr: Expr) : Stmt
    data class IfStmt(val condition: Expr, val thenBody: List<Stmt>, val elseBody: List<Stmt>) : Stmt
}

data class Script(val init: List<Pair<String, Expr>>, val actions: Map<String, List<Stmt>>)

fun parseScript(source: String): Script {
    val p = Parser(lex(source))
    if (!p.atIdent("state")) throw ApexError("script must begin with state")
    p.next()
    p.expect(TokKind.LBRACE, "'{'")
    val init = mutableListOf<Pair<String, Expr>>()
    while (!p.at(TokKind.RBRACE)) {
        val name = p.ident()
        p.expect(TokKind.EQ, "'='")
        init += name to parseExpr(p)
    }
    p.expect(TokKind.RBRACE, "'}'")
    val actions = linkedMapOf<String, List<Stmt>>()
    while (!p.at(TokKind.EOF)) {
        if (!p.atIdent("action")) throw ApexError("line ${p.peek().line}: expected action")
        p.next()
        val name = p.string()
        actions[name] = parseScriptBlock(p)
    }
    return Script(init, actions)
}

private fun parseScriptBlock(p: Parser): List<Stmt> {
    p.expect(TokKind.LBRACE, "'{'")
    val body = mutableListOf<Stmt>()
    while (!p.at(TokKind.RBRACE)) body += parseStatement(p)
    p.expect(TokKind.RBRACE, "'}'")
    return body
}

private fun parseStatement(p: Parser): Stmt {
    if (p.atIdent("if")) {
        p.next()
        val condition = parseExpr(p)
        val thenBody = parseScriptBlock(p)
        val elseBody = if (p.atIdent("else")) {
            p.next()
            parseScriptBlock(p)
        } else emptyList()
        return Stmt.IfStmt(condition, thenBody, elseBody)
    }
    val name = p.ident()
    p.expect(TokKind.EQ, "'='")
    return Stmt.Assign(name, parseExpr(p))
}

private fun parseExpr(p: Parser): Expr {
    var left = parseAdditive(p)
    while (p.peek().kind in setOf(TokKind.EQEQ, TokKind.NE, TokKind.LT, TokKind.LE, TokKind.GT, TokKind.GE)) {
        val op = p.next().text
        left = Expr.Binary(op, left, parseAdditive(p))
    }
    return left
}

private fun parseAdditive(p: Parser): Expr {
    var left = parseMultiplicative(p)
    while (p.peek().kind == TokKind.PLUS || p.peek().kind == TokKind.MINUS) {
        val op = p.next().text
        left = Expr.Binary(op, left, parseMultiplicative(p))
    }
    return left
}

private fun parseMultiplicative(p: Parser): Expr {
    var left = parseUnary(p)
    while (p.peek().kind == TokKind.STAR || p.peek().kind == TokKind.SLASH) {
        val op = p.next().text
        left = Expr.Binary(op, left, parseUnary(p))
    }
    return left
}

private fun parseUnary(p: Parser): Expr {
    if (p.peek().kind == TokKind.MINUS) {
        p.next()
        return Expr.Neg(parseUnary(p))
    }
    return parsePrimary(p)
}

private fun parsePrimary(p: Parser): Expr {
    val t = p.peek()
    return when (t.kind) {
        TokKind.STRING -> { p.next(); Expr.TextLit(t.text) }
        TokKind.LBRACKET -> {
            p.next()
            val items = mutableListOf<Expr>()
            if (!p.at(TokKind.RBRACKET)) {
                items += parseExpr(p)
                while (p.at(TokKind.COMMA)) { p.next(); items += parseExpr(p) }
            }
            p.expect(TokKind.RBRACKET, "']'")
            Expr.ListLit(items)
        }
        TokKind.LPAREN -> {
            p.next()
            val value = parseExpr(p)
            p.expect(TokKind.RPAREN, "')'")
            value
        }
        TokKind.IDENT -> {
            p.next()
            when {
                t.text == "true" -> Expr.BoolLit(true)
                t.text == "false" -> Expr.BoolLit(false)
                p.at(TokKind.LPAREN) -> {
                    p.next()
                    val args = mutableListOf<Expr>()
                    if (!p.at(TokKind.RPAREN)) {
                        args += parseExpr(p)
                        while (p.at(TokKind.COMMA)) { p.next(); args += parseExpr(p) }
                    }
                    p.expect(TokKind.RPAREN, "')'")
                    if (t.text !in setOf("len", "append", "remove", "get", "set", "count_true", "where")) {
                        throw ApexError("unknown function '${t.text}'")
                    }
                    Expr.Call(t.text, args)
                }
                else -> t.text.toLongOrNull()?.let { Expr.IntLit(it) } ?: Expr.Var(t.text)
            }
        }
        else -> throw ApexError("line ${t.line}: expected expression, found '${t.text}'")
    }
}

private fun expectInt(v: Value): Long = (v as? Value.IntValue)?.value
    ?: throw ApexError("expected integer")

private fun expectBool(v: Value): Boolean = (v as? Value.BoolValue)?.value
    ?: throw ApexError("expected boolean")

private fun expectList(v: Value): List<Value> = (v as? Value.ListValue)?.items
    ?: throw ApexError("expected list")

private fun eval(expr: Expr, state: Map<String, Value>): Value = when (expr) {
    is Expr.IntLit -> Value.IntValue(expr.value)
    is Expr.TextLit -> Value.TextValue(expr.value)
    is Expr.BoolLit -> Value.BoolValue(expr.value)
    is Expr.ListLit -> Value.ListValue(expr.items.map { eval(it, state) })
    is Expr.Var -> state[expr.name] ?: throw ApexError("unknown state variable '${expr.name}'")
    is Expr.Neg -> Value.IntValue(Math.negateExact(expectInt(eval(expr.value, state))))
    is Expr.Binary -> {
        val l = eval(expr.left, state)
        val r = eval(expr.right, state)
        when (expr.op) {
            "+" -> Value.IntValue(Math.addExact(expectInt(l), expectInt(r)))
            "-" -> Value.IntValue(Math.subtractExact(expectInt(l), expectInt(r)))
            "*" -> Value.IntValue(Math.multiplyExact(expectInt(l), expectInt(r)))
            "/" -> {
                val rn = expectInt(r)
                if (rn == 0L) throw ApexError("division by zero")
                Value.IntValue(expectInt(l) / rn)
            }
            "==" -> Value.BoolValue(l == r)
            "!=" -> Value.BoolValue(l != r)
            "<" -> Value.BoolValue(expectInt(l) < expectInt(r))
            "<=" -> Value.BoolValue(expectInt(l) <= expectInt(r))
            ">" -> Value.BoolValue(expectInt(l) > expectInt(r))
            ">=" -> Value.BoolValue(expectInt(l) >= expectInt(r))
            else -> throw ApexError("unknown operator '${expr.op}'")
        }
    }
    is Expr.Call -> evalCall(expr.name, expr.args.map { eval(it, state) })
}

private fun evalCall(name: String, args: List<Value>): Value {
    fun arity(n: Int) {
        if (args.size != n) throw ApexError("'$name' expects $n argument(s)")
    }
    return when (name) {
        "len" -> {
            arity(1)
            Value.IntValue(when (val a = args[0]) {
                is Value.ListValue -> a.items.size.toLong()
                is Value.TextValue -> a.value.codePointCount(0, a.value.length).toLong()
                else -> throw ApexError("len expects list or text")
            })
        }
        "append" -> {
            arity(2)
            Value.ListValue(expectList(args[0]) + args[1])
        }
        "remove" -> {
            arity(2)
            val items = expectList(args[0]).toMutableList()
            val index = expectInt(args[1]).toInt()
            if (index !in items.indices) throw ApexError("remove index out of range")
            items.removeAt(index)
            Value.ListValue(items)
        }
        "get" -> {
            arity(2)
            val items = expectList(args[0])
            val index = expectInt(args[1]).toInt()
            if (index !in items.indices) throw ApexError("get index out of range")
            items[index]
        }
        "set" -> {
            arity(3)
            val items = expectList(args[0]).toMutableList()
            val index = expectInt(args[1]).toInt()
            if (index !in items.indices) throw ApexError("set index out of range")
            items[index] = args[2]
            Value.ListValue(items)
        }
        "count_true" -> {
            arity(1)
            Value.IntValue(expectList(args[0]).count { expectBool(it) }.toLong())
        }
        "where" -> {
            arity(3)
            val items = expectList(args[0])
            val flags = expectList(args[1])
            val wanted = expectBool(args[2])
            if (items.size != flags.size) throw ApexError("where lists differ in length")
            Value.ListValue(items.filterIndexed { i, _ -> expectBool(flags[i]) == wanted })
        }
        else -> throw ApexError("unknown function '$name'")
    }
}

private fun execute(stmt: Stmt, state: MutableMap<String, Value>) {
    when (stmt) {
        is Stmt.Assign -> state[stmt.name] = eval(stmt.expr, state)
        is Stmt.IfStmt -> {
            val branch = if (expectBool(eval(stmt.condition, state))) stmt.thenBody else stmt.elseBody
            branch.forEach { execute(it, state) }
        }
    }
}

class ScriptRuntime private constructor(
    val state: SnapshotStateMap<String, Value>,
    private val actions: Map<String, List<Stmt>>,
) {
    fun text(name: String): String = (state[name] as? Value.TextValue)?.value ?: ""
    fun int(name: String): Long = (state[name] as? Value.IntValue)?.value ?: -1L
    fun bool(name: String): Boolean = (state[name] as? Value.BoolValue)?.value ?: false

    fun setText(name: String, value: String) { state[name] = Value.TextValue(value) }
    fun setInt(name: String, value: Long) { state[name] = Value.IntValue(value) }

    fun perform(name: String): Boolean {
        val body = actions[name] ?: return false
        val next = HashMap(state)
        body.forEach { execute(it, next) }
        state.clear()
        state.putAll(next)
        return true
    }

    companion object {
        fun fromScript(script: Script?): ScriptRuntime {
            val state = mutableStateMapOf<String, Value>()
            if (script != null) {
                for ((name, expr) in script.init) state[name] = eval(expr, state)
            }
            return ScriptRuntime(state, script?.actions ?: emptyMap())
        }
    }
}

/** Exposed for JVM tests of the script interpreter. */
fun evaluateExpressionForTest(source: String, state: Map<String, Value>): Value {
    val wrapper = "state { value = $source }\naction \"noop\" { }"
    val script = parseScript(wrapper)
    val runtime = ScriptRuntime.fromScript(script)
    @Suppress("UNUSED_VARIABLE")
    val unused = state
    return runtime.state["value"]!!
}
