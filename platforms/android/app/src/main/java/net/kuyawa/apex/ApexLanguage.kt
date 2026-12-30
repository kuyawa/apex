package net.kuyawa.apex

import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.snapshots.SnapshotStateMap

class ApexError(message: String) : Exception(message)

val APEX_FUNCTIONS: Set<String> = setOf(
    "apex.canvas.event",
    "apex.canvas.size",
    "apex.camera.capture",
    "apex.image.decode_qr",
    "apex.feed.fetch",
    "apex.image.info",
    "apex.lan.profile_name",
    "apex.lan.profile_set",
    "apex.lan.send",
    "apex.browser.open_url",
    "apex.image.pick",
    "apex.image.picked_path",
    "apex.sqlite.exec",
    "apex.sqlite.query",
    "apex.support.image_labels",
    "apex.support.images",
)
val APEX_ACTIONS: Set<String> = setOf("apex.theme.toggle_contrast", "apex.theme.cycle")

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
    BUTTON, TEXTFIELD, LIST, CHECKLIST, TABLE, DATATABLE, IMAGE, THUMBNAILS, CAMERA, LAN, CHAT, CANVAS, WEBVIEW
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
    val invalid: String? = null,
    val helper: String? = null,
    val warning: String? = null,
    val disabled: String? = null,
    val nowrap: Boolean = false,
    val square: Boolean = false,
    val children: List<LayoutNode> = emptyList(),
    val showWhen: String? = null,
    val headers: String? = null,
    val bindings: String? = null,
    val facing: String? = null,
    val mode: String? = null,
    val tick: String? = null,
    val backWhen: String? = null,
    val align: String? = null,
    val icon: String? = null,
    val fit: Boolean = false,
)

sealed interface ColorSpec {
    data class Hex(val argb: Long) : ColorSpec
    data class Token(val name: String) : ColorSpec
}

enum class ThemeMode { LIGHT, DARK }

enum class ControlRole(val wireName: String) {
    PRIMARY("primary"),
    SECONDARY("secondary"),
    QUIET("quiet"),
    DESTRUCTIVE("destructive");

    companion object {
        fun parse(value: String): ControlRole = when (value) {
            "primary" -> PRIMARY
            "secondary" -> SECONDARY
            "quiet" -> QUIET
            "destructive", "danger" -> DESTRUCTIVE
            else -> throw ApexError(
                "unknown control role '$value'; expected primary, secondary, quiet, or destructive"
            )
        }
    }
}

enum class ControlDensity(val wireName: String) {
    REGULAR("regular"),
    COMPACT("compact");

    companion object {
        fun parse(value: String): ControlDensity = when (value) {
            "regular" -> REGULAR
            "compact" -> COMPACT
            else -> throw ApexError("unknown control density '$value'; expected regular or compact")
        }
    }
}

data class FormatDef(
    val background: ColorSpec? = null,
    val color: ColorSpec? = null,
    val size: Float? = null,
    val weight: Int? = null,
    val role: ControlRole? = null,
    val radius: Int? = null,
    val density: ControlDensity? = null,
)

val APEX_TOKEN_NAMES: Set<String> = setOf(
    "background", "surface", "surface-raised", "surface-muted", "text", "text-muted",
    "border", "border-strong", "accent", "accent-hover", "accent-pressed", "accent-subtle",
    "accent-text", "on-accent", "danger", "danger-solid", "danger-hover", "danger-pressed",
    "danger-subtle", "on-danger", "warning", "warning-subtle", "on-warning", "success",
    "success-subtle", "on-success", "focus-ring", "selection", "selection-text",
    "disabled-surface", "disabled-text",
)

// name -> (light ARGB, dark ARGB). Keep these values in step with src/apf.rs.
private val BUILTIN_THEME_TOKENS: Map<String, Pair<Long, Long>> = mapOf(
    "background" to (0xFFF4F6FAL to 0xFF0F1218L),
    "surface" to (0xFFFFFFFFL to 0xFF171C26L),
    "surface-raised" to (0xFFFFFFFFL to 0xFF1F2633L),
    "surface-muted" to (0xFFEEF1F7L to 0xFF202736L),
    "text" to (0xFF151922L to 0xFFEEF2F8L),
    "text-muted" to (0xFF5A6478L to 0xFF98A4BAL),
    "border" to (0xFFD5DCE8L to 0xFF2E374AL),
    "border-strong" to (0xFF7F8CA3L to 0xFF66758EL),
    "accent" to (0xFF2563EBL to 0xFF2563EBL),
    "accent-hover" to (0xFF1D4ED8L to 0xFF1D4ED8L),
    "accent-pressed" to (0xFF1E40AFL to 0xFF1E40AFL),
    "accent-subtle" to (0xFFE0EAFFL to 0xFF172B4DL),
    "accent-text" to (0xFF1D4ED8L to 0xFF60A5FAL),
    "on-accent" to (0xFFFFFFFFL to 0xFFFFFFFFL),
    "danger" to (0xFFB91C1CL to 0xFFFCA5A5L),
    "danger-solid" to (0xFFDC2626L to 0xFFB91C1CL),
    "danger-hover" to (0xFFB91C1CL to 0xFF991B1BL),
    "danger-pressed" to (0xFF991B1BL to 0xFF7F1D1DL),
    "danger-subtle" to (0xFFFDECECL to 0xFF3A1D24L),
    "on-danger" to (0xFFFFFFFFL to 0xFFFFFFFFL),
    "warning" to (0xFF92400EL to 0xFFFCD34DL),
    "warning-subtle" to (0xFFFEF3C7L to 0xFF35270EL),
    "on-warning" to (0xFF422006L to 0xFF2A1F0AL),
    "success" to (0xFF166534L to 0xFF86EFACL),
    "success-subtle" to (0xFFDCFCE7L to 0xFF12301FL),
    "on-success" to (0xFFFFFFFFL to 0xFF052E16L),
    "focus-ring" to (0xFF2563EBL to 0xFF93C5FDL),
    "selection" to (0xFFDBEAFEL to 0xFF1E3A5FL),
    "selection-text" to (0xFF1E3A8AL to 0xFFDBEAFEL),
    "disabled-surface" to (0xFFE8ECF3L to 0xFF242B38L),
    "disabled-text" to (0xFF5F687AL to 0xFF8A98ADL),
)

private val HIGH_CONTRAST_THEME_TOKENS: Map<String, Pair<Long, Long>> = mapOf(
    "background" to (0xFFFFFFFFL to 0xFF000000L),
    "surface" to (0xFFFFFFFFL to 0xFF0A0A0AL),
    "surface-raised" to (0xFFFFFFFFL to 0xFF141414L),
    "surface-muted" to (0xFFE9ECF2L to 0xFF232323L),
    "text" to (0xFF000000L to 0xFFFFFFFFL),
    "text-muted" to (0xFF3D4758L to 0xFFD1D5DBL),
    "border" to (0xFF505B6EL to 0xFF8A94A6L),
    "border-strong" to (0xFF000000L to 0xFFFFFFFFL),
    "focus-ring" to (0xFF1E40AFL to 0xFFFFFFFFL),
    "selection" to (0xFFBBD5FFL to 0xFF1E3A5FL),
    "selection-text" to (0xFF000000L to 0xFFFFFFFFL),
    "disabled-surface" to (0xFFE1E5ECL to 0xFF242424L),
    "disabled-text" to (0xFF404A5AL to 0xFFC7CDD8L),
)

data class ThemePalette(
    val mode: ThemeMode,
    val tokens: Map<String, Long>,
    val themed: Boolean,
) {
    fun argb(name: String): Long =
        tokens[name] ?: error("missing built-in theme token '$name'")

    fun resolve(spec: ColorSpec?): Long? = when (spec) {
        null -> null
        is ColorSpec.Hex -> spec.argb
        is ColorSpec.Token -> tokens[spec.name]
    }
}

data class Formats(
    val definitions: Map<String, FormatDef>,
    private val lightOverrides: Map<String, Long> = emptyMap(),
    private val darkOverrides: Map<String, Long> = emptyMap(),
    val themed: Boolean = false,
) {
    operator fun get(name: String): FormatDef? = definitions[name]

    fun contains(name: String): Boolean = definitions.containsKey(name)

    fun withSharedTheme(name: String): Formats {
        val library = sharedThemeLibrary(name)
            ?: throw ApexError("Unknown themeLibrary '$name'")
        return copy(
            lightOverrides = library.light + lightOverrides,
            darkOverrides = library.dark + darkOverrides,
            themed = true,
        )
    }

    fun palette(mode: ThemeMode, highContrast: Boolean = false): ThemePalette {
        val tokens = linkedMapOf<String, Long>()
        for ((name, pair) in BUILTIN_THEME_TOKENS) {
            tokens[name] = if (mode == ThemeMode.LIGHT) pair.first else pair.second
        }
        tokens.putAll(if (mode == ThemeMode.LIGHT) lightOverrides else darkOverrides)
        if (highContrast) {
            for ((name, pair) in HIGH_CONTRAST_THEME_TOKENS) {
                tokens[name] = if (mode == ThemeMode.LIGHT) pair.first else pair.second
            }
        }
        return ThemePalette(mode, tokens, themed)
    }
}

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
    "enabled", "invalid", "helper", "warning", "disabled", "nowrap", "square", "when", "headers",
    "bindings", "align", "facing", "mode", "tick", "back_when", "icon", "fit"
)

fun parseLayout(source: String): LayoutNode {
    val p = Parser(lex(source))
    val root = parseLayoutNode(p)
    if (root.kind != LayoutKind.SCENE) throw ApexError("layout must start with scene")
    if (!p.at(TokKind.EOF)) throw ApexError("unexpected content after scene")
    validateDataTableNodes(root)
    validateWebViewNodes(root)
    validateIconNodes(root)
    validateFitNodes(root)
    validateCameraNodes(root)
    validateLanNodes(root)
    validateChatNodes(root)
    validateCanvasNodes(root)
    return root
}

private fun validateFitNodes(node: LayoutNode) {
    if (node.fit && node.kind != LayoutKind.ROW) throw ApexError("`fit` is only valid on `row` nodes")
    if (node.fit && node.fill) throw ApexError("a `row` cannot be both `fill` and `fit`")
    for (child in node.children) validateFitNodes(child)
}

private fun validateIconNodes(node: LayoutNode) {
    if (node.icon != null) {
        if (node.kind != LayoutKind.BUTTON) throw ApexError("`icon` is only valid on `button` nodes")
        if (node.icon !in setOf("theme", "contrast")) {
            throw ApexError("`icon` must be `theme` or `contrast`")
        }
    }
    for (child in node.children) validateIconNodes(child)
}

private fun validateWebViewNodes(node: LayoutNode) {
    if (node.kind == LayoutKind.WEBVIEW) {
        if (node.bind == null) throw ApexError("`webview` needs a `bind` URL state variable")
        if (node.children.isNotEmpty()) throw ApexError("`webview` cannot contain child nodes")
        if (node.text != null || node.action != null || node.select != null ||
            node.checked != null || node.toggle != null || node.delete != null ||
            node.badge != null || node.cycle != null || node.onselect != null ||
            node.empty != null || node.enabled != null || node.invalid != null ||
            node.helper != null || node.warning != null || node.disabled != null ||
            node.nowrap || node.square || node.headers != null || node.align != null ||
            node.facing != null || node.mode != null || node.tick != null || node.backWhen != null
        ) throw ApexError("`webview` accepts only `bind`, `fill`, `format`, and `when`")
    }
    for (child in node.children) validateWebViewNodes(child)
}

private fun validateDataTableNodes(node: LayoutNode) {
    if (node.align != null) {
        if (node.kind != LayoutKind.DATATABLE) {
            throw ApexError("`align` is only valid on `datatable` nodes")
        }
        val headers = node.headers.orEmpty().split('|').map { it.trim() }.filter { it.isNotEmpty() }
        val values = node.align.split('|').map { it.trim() }
        if (values.size != headers.size) throw ApexError("`datatable` align needs one value per column")
        if (values.any { it != "left" && it != "right" }) {
            throw ApexError("`datatable` align must use `left` or `right`")
        }
    }
    for (child in node.children) validateDataTableNodes(child)
}

private fun validateCameraNodes(node: LayoutNode) {
    if (node.facing != null && node.kind != LayoutKind.CAMERA) {
        throw ApexError("`facing` is only valid on `camera` nodes")
    }
    if (node.mode != null && node.kind != LayoutKind.CAMERA) {
        throw ApexError("`mode` is only valid on `camera` nodes")
    }
    if (node.kind == LayoutKind.CAMERA) {
        if (node.facing != null && node.facing !in setOf("front", "back")) {
            throw ApexError("`facing` must be `front` or `back`")
        }
        val mode = node.mode ?: "photo"
        if (mode !in setOf("photo", "qr")) throw ApexError("`mode` must be `photo` or `qr`")
        if (mode == "qr" && node.bind == null) {
            throw ApexError("a `camera` in `qr` mode needs a `bind` text state variable")
        }
    }
    for (child in node.children) validateCameraNodes(child)
}

private fun validateLanNodes(node: LayoutNode) {
    if (node.kind == LayoutKind.LAN) {
        if (node.text.isNullOrBlank()) throw ApexError("`lan` requires a room name")
        val bindings = node.bindings.orEmpty().split('|').map { it.trim() }.filter { it.isNotEmpty() }
        if (bindings.size != 2) throw ApexError("`lan` needs exactly two list bindings in `bindings`: messages|peers")
        if (node.action == null) throw ApexError("`lan` needs an `action`")
        if (node.checked.isNullOrBlank()) throw ApexError("`lan` needs a `checked` mine-flags state variable")
        if (node.children.isNotEmpty()) throw ApexError("`lan` cannot contain child nodes")
    }
    for (child in node.children) validateLanNodes(child)
}

private fun validateCanvasNodes(node: LayoutNode) {
    if (node.kind == LayoutKind.CANVAS) {
        if (node.bind.isNullOrBlank()) throw ApexError("`canvas` needs a `bind` frame command-list state variable")
        if (node.action.isNullOrBlank()) throw ApexError("`canvas` needs an `action` event handler")
        if (node.children.isNotEmpty()) throw ApexError("`canvas` cannot contain child nodes")
    }
    for (child in node.children) validateCanvasNodes(child)
}

private fun validateChatNodes(node: LayoutNode) {
    if (node.kind == LayoutKind.CHAT) {
        if (node.bind.isNullOrBlank()) throw ApexError("`chat` needs a `bind` text-list state variable")
        if (node.children.isNotEmpty()) throw ApexError("`chat` cannot contain child nodes")
        if (node.action != null || node.submit != null || node.select != null || node.toggle != null) {
            throw ApexError("`chat` accepts only `bind`, `checked`, `empty` and `format`")
        }
    }
    for (child in node.children) validateChatNodes(child)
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
    var invalid: String? = null
    var helper: String? = null
    var warning: String? = null
    var disabled: String? = null
    var nowrap = false
    var square = false
    var showWhen: String? = null
    var headers: String? = null
    var bindings: String? = null
    var facing: String? = null
    var mode: String? = null
    var tick: String? = null
    var backWhen: String? = null
    var align: String? = null
    var icon: String? = null
    var fit = false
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
                "invalid" -> invalid = v
                "helper" -> helper = v
                "warning" -> warning = v
                "disabled" -> disabled = v
                "nowrap" -> nowrap = v == "true"
                "square" -> square = v == "true"
                "when" -> showWhen = v
                "headers" -> headers = v
                "bindings" -> bindings = v
                "facing" -> facing = v
                "mode" -> mode = v
                "tick" -> tick = v
                "back_when" -> backWhen = v
                "align" -> align = v
                "icon" -> icon = v
                "fit" -> fit = v == "true"
            }
        } else {
            children += parseLayoutNode(p)
        }
    }
    p.expect(TokKind.RBRACE, "'}'")
    return LayoutNode(
        kind, text, format, bind, action, submit, placeholder, select, checked,
        toggle, delete, badge, cycle, onselect, empty, fill, enabled, invalid, helper, warning,
        disabled, nowrap, square, children, showWhen, headers, bindings, facing, mode, tick, backWhen,
        align, icon, fit
    )
}

fun parseFormats(source: String): Formats {
    val p = Parser(lex(source))
    val out = linkedMapOf<String, FormatDef>()
    val lightOverrides = linkedMapOf<String, Long>()
    val darkOverrides = linkedMapOf<String, Long>()
    val declaredThemes = mutableSetOf<ThemeMode>()
    var themed = false

    while (!p.at(TokKind.EOF)) {
        val line = p.peek().line
        val block = p.ident()
        when (block) {
            "theme" -> {
                val name = p.string()
                val mode = when (name) {
                    "light" -> ThemeMode.LIGHT
                    "dark" -> ThemeMode.DARK
                    else -> throw ApexError(
                        "line $line: unknown theme '$name'; built-in themes are light and dark"
                    )
                }
                if (!declaredThemes.add(mode)) throw ApexError("line $line: duplicate theme '$name'")
                p.expect(TokKind.LBRACE, "'{'")
                val overrides = if (mode == ThemeMode.LIGHT) lightOverrides else darkOverrides
                while (!p.at(TokKind.RBRACE)) {
                    val propertyLine = p.peek().line
                    val property = p.ident()
                    if (property != "token") {
                        throw ApexError(
                            "line $propertyLine: expected `token` in theme '$name', found '$property'"
                        )
                    }
                    val token = p.string()
                    if (token !in APEX_TOKEN_NAMES && !customTokenNameIsValid(token)) {
                        throw ApexError(
                            "line $propertyLine: invalid color token name '$token'; use lowercase words, digits, '-', or component-scoped '.' segments"
                        )
                    }
                    val value = parseHex(p.string())
                    if (overrides.put(token, value) != null) {
                        throw ApexError("line $propertyLine: duplicate token '$token' in theme '$name'")
                    }
                }
                p.expect(TokKind.RBRACE, "'}'")
                themed = true
            }
            "format" -> {
                val name = p.string()
                p.expect(TokKind.LBRACE, "'{'")
                var background: ColorSpec? = null
                var color: ColorSpec? = null
                var size: Float? = null
                var weight: Int? = null
                var role: ControlRole? = null
                var radius: Int? = null
                var density: ControlDensity? = null
                while (!p.at(TokKind.RBRACE)) {
                    val propertyLine = p.peek().line
                    val property = p.ident()
                    val value = p.next().text
                    when (property) {
                        "background" -> {
                            if (background != null) throw ApexError("line $propertyLine: duplicate `background` in format '$name'")
                            background = parseColorSpec(value)
                            if (background is ColorSpec.Token) themed = true
                        }
                        "color" -> {
                            if (color != null) throw ApexError("line $propertyLine: duplicate `color` in format '$name'")
                            color = parseColorSpec(value)
                            if (color is ColorSpec.Token) themed = true
                        }
                        "size" -> {
                            if (size != null) throw ApexError("line $propertyLine: duplicate `size` in format '$name'")
                            size = value.toFloatOrNull() ?: throw ApexError("size must be a number")
                        }
                        "weight" -> {
                            if (weight != null) throw ApexError("line $propertyLine: duplicate `weight` in format '$name'")
                            weight = value.toIntOrNull()
                                ?: throw ApexError("line $propertyLine: weight must be an integer")
                            if (weight != 400 && weight != 600) {
                                throw ApexError("line $propertyLine: `weight` must be 400 or 600")
                            }
                        }
                        "role" -> {
                            if (role != null) throw ApexError("line $propertyLine: duplicate `role` in format '$name'")
                            role = try {
                                ControlRole.parse(value)
                            } catch (e: ApexError) {
                                throw ApexError("line $propertyLine: ${e.message}")
                            }
                        }
                        "radius" -> {
                            if (radius != null) throw ApexError("line $propertyLine: duplicate `radius` in format '$name'")
                            val parsed = value.toIntOrNull()
                                ?: throw ApexError("line $propertyLine: radius must be an integer")
                            if (parsed !in 0..24) {
                                throw ApexError("line $propertyLine: radius must be between 0 and 24")
                            }
                            radius = parsed
                        }
                        "density" -> {
                            if (density != null) throw ApexError("line $propertyLine: duplicate `density` in format '$name'")
                            density = try {
                                ControlDensity.parse(value)
                            } catch (e: ApexError) {
                                throw ApexError("line $propertyLine: ${e.message}")
                            }
                        }
                        else -> throw ApexError("unknown format property '$property'")
                    }
                }
                p.expect(TokKind.RBRACE, "'}'")
                if (out.put(name, FormatDef(background, color, size, weight, role, radius, density)) != null) {
                    throw ApexError("duplicate format '$name'")
                }
            }
            else -> throw ApexError("line $line: expected `format` or `theme`, found '$block'")
        }
    }
    if (out.isEmpty()) throw ApexError("format file contains no formats")
    for (definition in out.values) {
        for (spec in listOf(definition.background, definition.color)) {
            if (spec !is ColorSpec.Token) continue
            val token = spec.name
            if (token in APEX_TOKEN_NAMES) continue
            if (token !in lightOverrides || token !in darkOverrides) {
                throw ApexError(
                    "semantic token '$token' is not built in and must be defined in both light and dark theme blocks"
                )
            }
        }
    }
    return Formats(out, lightOverrides, darkOverrides, themed)
}

private fun customTokenNameIsValid(name: String): Boolean =
    name.isNotEmpty() &&
        name.first() in 'a'..'z' &&
        !name.endsWith('.') &&
        !name.endsWith('-') &&
        ".." !in name &&
        name.all { it in 'a'..'z' || it in '0'..'9' || it == '-' || it == '.' }

private fun parseColorSpec(value: String): ColorSpec =
    if (value.startsWith("#")) {
        ColorSpec.Hex(parseHex(value))
    } else if (value in APEX_TOKEN_NAMES || customTokenNameIsValid(value)) {
        ColorSpec.Token(value)
    } else {
        throw ApexError(
            "color '$value' must be a six-digit hex color or a semantic token from docs/DesignSystem.md"
        )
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
    data class WhileStmt(val condition: Expr, val body: List<Stmt>) : Stmt
}

data class FunctionDef(val params: List<String>, val body: List<Stmt>)

data class Script(
    val init: List<Pair<String, Expr>>,
    val actions: Map<String, List<Stmt>>,
    val functions: Map<String, FunctionDef> = emptyMap(),
    val imports: List<String> = emptyList(),
)

fun parseScript(source: String): Script {
    val p = Parser(lex(source))
    val imports = mutableListOf<String>()
    while (p.atIdent("import")) {
        p.next()
        val name = p.string()
        if (name.isBlank()) throw ApexError("import name cannot be empty")
        if (name in imports) throw ApexError("duplicate import '$name'")
        imports += name
    }
    if (!p.atIdent("state")) throw ApexError("script must begin with state after imports")
    p.next()
    p.expect(TokKind.LBRACE, "'{'")
    val init = mutableListOf<Pair<String, Expr>>()
    while (!p.at(TokKind.RBRACE)) {
        val name = p.ident()
        if (name.startsWith("apex.")) {
            throw ApexError("state variable '$name' uses the reserved `apex.` namespace")
        }
        p.expect(TokKind.EQ, "'='")
        init += name to parseExpr(p)
    }
    p.expect(TokKind.RBRACE, "'}'")
    val actions = linkedMapOf<String, List<Stmt>>()
    val functions = linkedMapOf<String, FunctionDef>()
    while (!p.at(TokKind.EOF)) {
        if (p.atIdent("function")) {
            p.next()
            val name = p.string()
            if (name.isBlank()) throw ApexError("function name cannot be empty")
            if (name.startsWith("apex.")) {
                throw ApexError("function '$name' uses the reserved `apex.` namespace")
            }
            if (functions.containsKey(name) || actions.containsKey(name)) {
                throw ApexError("duplicate function '$name'")
            }
            p.expect(TokKind.LPAREN, "'('")
            val params = mutableListOf<String>()
            while (!p.at(TokKind.RPAREN)) {
                val param = p.ident()
                if (param == "result" || param in params) throw ApexError("duplicate or reserved parameter '$param'")
                params += param
                if (p.at(TokKind.COMMA)) p.next()
                else if (!p.at(TokKind.RPAREN)) throw ApexError("expected ',' or ')'")
            }
            p.expect(TokKind.RPAREN, "')'")
            val body = parseScriptBlock(p)
            if (body.isEmpty()) throw ApexError("function '$name' has no statements")
            functions[name] = FunctionDef(params, body)
            continue
        }
        if (!p.atIdent("action")) throw ApexError("line ${p.peek().line}: expected action or function")
        p.next()
        val name = p.string()
        if (name.startsWith("apex.")) {
            throw ApexError("action '$name' uses the reserved `apex.` namespace")
        }
        actions[name] = parseScriptBlock(p)
    }
    return Script(init, actions, functions, imports)
}

private fun parseScriptBlock(p: Parser): List<Stmt> {
    p.expect(TokKind.LBRACE, "'{'")
    val body = mutableListOf<Stmt>()
    while (!p.at(TokKind.RBRACE)) body += parseStatement(p)
    p.expect(TokKind.RBRACE, "'}'")
    return body
}

private fun parseStatement(p: Parser): Stmt {
    if (p.atIdent("while")) {
        p.next()
        val condition = parseExpr(p)
        return Stmt.WhileStmt(condition, parseScriptBlock(p))
    }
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

private fun eval(expr: Expr, state: Map<String, Value>, functions: Map<String, FunctionDef>): Value = when (expr) {
    is Expr.IntLit -> Value.IntValue(expr.value)
    is Expr.TextLit -> Value.TextValue(expr.value)
    is Expr.BoolLit -> Value.BoolValue(expr.value)
    is Expr.ListLit -> Value.ListValue(expr.items.map { eval(it, state, functions) })
    is Expr.Var -> state[expr.name] ?: throw ApexError("unknown state variable '${expr.name}'")
    is Expr.Neg -> Value.IntValue(Math.negateExact(expectInt(eval(expr.value, state, functions))))
    is Expr.Binary -> {
        val l = eval(expr.left, state, functions)
        val r = eval(expr.right, state, functions)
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
    is Expr.Call -> {
        val args = expr.args.map { eval(it, state, functions) }
        val fn = functions[expr.name]
        if (fn != null) callFunction(fn, args, state, functions) else evalCall(expr.name, args)
    }
}

private fun callFunction(
    fn: FunctionDef,
    args: List<Value>,
    state: Map<String, Value>,
    functions: Map<String, FunctionDef>,
): Value {
    if (args.size != fn.params.size) {
        throw ApexError("function expects ${fn.params.size} argument(s), got ${args.size}")
    }
    val locals = HashMap(state)
    for ((i, name) in fn.params.withIndex()) locals[name] = args[i]
    for (stmt in fn.body) execute(stmt, locals, functions)
    return locals["result"] ?: throw ApexError("function did not assign 'result'")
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
        "sum" -> {
            arity(1)
            Value.IntValue(expectList(args[0]).fold(0L) { total, item ->
                try {
                    Math.addExact(total, expectInt(item))
                } catch (_: ArithmeticException) {
                    throw ApexError("integer overflow in sum")
                }
            })
        }
        "matches" -> {
            arity(2)
            val needle = expectText(args[1]).lowercase()
            Value.ListValue(expectList(args[0]).map { item ->
                Value.BoolValue(expectText(item).lowercase().contains(needle))
            })
        }
        "flags_and" -> {
            arity(2)
            val first = expectList(args[0])
            val second = expectList(args[1])
            if (first.size != second.size) throw ApexError("flags_and lists differ in length")
            Value.ListValue(first.indices.map { i ->
                Value.BoolValue(expectBool(first[i]) && expectBool(second[i]))
            })
        }
        "join" -> {
            arity(2)
            val separator = expectText(args[1])
            Value.TextValue(expectList(args[0]).mapIndexed { index, item ->
                item.displayText() ?: throw ApexError("join item $index is not displayable")
            }.joinToString(separator))
        }
        "pick" -> {
            arity(2)
            val items = expectList(args[0])
            Value.ListValue(expectList(args[1]).map { item ->
                val index = expectInt(item).toInt()
                if (index !in items.indices) throw ApexError("pick index out of range")
                items[index]
            })
        }
        "sort_indices" -> {
            arity(2)
            val keys = expectList(args[0])
            val descending = expectBool(args[1])
            val allInts = keys.all { it is Value.IntValue }
            val allTexts = keys.all { it is Value.TextValue }
            if (keys.isNotEmpty() && !allInts && !allTexts) {
                throw ApexError("sort_indices keys must be all integers or all text")
            }
            val order = keys.indices.toMutableList()
            order.sortWith(Comparator { a, b ->
                val comparison = if (allTexts) {
                    (keys[a] as Value.TextValue).value.lowercase()
                        .compareTo((keys[b] as Value.TextValue).value.lowercase())
                } else {
                    (keys[a] as Value.IntValue).value.compareTo((keys[b] as Value.IntValue).value)
                }
                if (descending) -comparison else comparison
            })
            Value.ListValue(order.map { Value.IntValue(it.toLong()) })
        }
        "is_cents" -> {
            arity(1)
            Value.BoolValue(parseCentsText(expectText(args[0])) != null)
        }
        "parse_cents" -> {
            arity(1)
            Value.IntValue(parseCentsText(expectText(args[0])) ?: throw ApexError("parse_cents could not read money text"))
        }
        "format_cents" -> {
            arity(1)
            Value.TextValue(formatCents(expectInt(args[0])))
        }
        "is_date" -> {
            arity(1)
            Value.BoolValue(isIsoDate(expectText(args[0])))
        }
        "column" -> {
            arity(2)
            val rows = expectList(args[0])
            val index = expectInt(args[1]).toInt()
            if (index < 0) throw ApexError("column index cannot be negative")
            Value.ListValue(rows.map { row ->
                val cells = expectList(row)
                if (index !in cells.indices) throw ApexError("column index out of range")
                cells[index]
            })
        }
        "apex.canvas.event" -> {
            arity(0)
            HostCanvas.eventValue()
        }
        "apex.canvas.size" -> {
            arity(0)
            HostCanvas.sizeValue()
        }
        "apex.support.images" -> {
            arity(0)
            Value.ListValue(SupportResources.paths().map { Value.TextValue(it) })
        }
        "apex.support.image_labels" -> {
            arity(0)
            Value.ListValue(SupportResources.labels().map { Value.TextValue(it) })
        }
        "apex.image.pick" -> {
            arity(0)
            HostFilePicker.request += 1
            Value.TextValue("")
        }
        "apex.image.picked_path" -> {
            arity(0)
            Value.TextValue(HostFilePicker.pickedPath)
        }
        "apex.camera.capture" -> {
            arity(0)
            Value.BoolValue(HostCamera.captureStill())
        }
        "apex.image.decode_qr" -> {
            arity(1)
            val path = expectText(args[0])
            if (path.isEmpty()) throw ApexError("apex.image.decode_qr needs a non-empty image path")
            val bitmap = android.graphics.BitmapFactory.decodeFile(path)
                ?: throw ApexError("Could not read image: $path")
            val width = bitmap.width
            val height = bitmap.height
            val pixels = IntArray(width * height)
            bitmap.getPixels(pixels, 0, width, 0, 0, width, height)
            val source = com.google.zxing.RGBLuminanceSource(width, height, pixels)
            val binary = com.google.zxing.BinaryBitmap(com.google.zxing.common.HybridBinarizer(source))
            val text = try {
                com.google.zxing.MultiFormatReader().decode(binary).text
            } catch (_: Exception) {
                ""
            }
            Value.TextValue(text)
        }
        "apex.lan.send" -> {
            arity(1)
            Value.BoolValue(HostLan.send(expectText(args[0])))
        }
        "apex.lan.profile_name" -> {
            arity(0)
            Value.TextValue(HostLan.profileName())
        }
        "apex.lan.profile_set" -> {
            arity(1)
            Value.BoolValue(HostLan.saveProfileName(expectText(args[0])))
        }
        "apex.browser.open_url" -> {
            arity(1)
            Value.BoolValue(HostUrlOpener.open(expectText(args[0])))
        }
        "apex.feed.fetch" -> {
            arity(1)
            FeedHost.fetchValue(expectText(args[0]))
        }
        "apex.image.info" -> {
            arity(1)
            val path = expectText(args[0])
            val options = android.graphics.BitmapFactory.Options().apply { inJustDecodeBounds = true }
            android.graphics.BitmapFactory.decodeFile(path, options)
            if (options.outWidth <= 0 || options.outHeight <= 0) throw ApexError("Could not read image dimensions")
            val name = if (path == HostFilePicker.pickedPath && HostFilePicker.originalName.isNotEmpty())
                HostFilePicker.originalName else java.io.File(path).name
            val bytes = java.io.File(path).length()
            Value.ListValue(listOf(
                Value.TextValue(name),
                Value.IntValue(options.outWidth.toLong()),
                Value.IntValue(options.outHeight.toLong()),
                Value.IntValue(bytes),
            ))
        }
        "apex.sqlite.query" -> {
            arity(2)
            Value.ListValue(SqliteHost.query(expectText(args[0]), expectList(args[1])).map { Value.ListValue(it) })
        }
        "apex.sqlite.exec" -> {
            arity(2)
            Value.IntValue(SqliteHost.execute(expectText(args[0]), expectList(args[1])))
        }
        else -> {
            val hint = apexSuggestion(name)?.let { "; did you mean '$it'?" } ?: ""
            throw ApexError("unknown function '$name'$hint")
        }
    }
}

private fun expectText(v: Value): String = (v as? Value.TextValue)?.value
    ?: throw ApexError("expected text")

private fun parseCentsText(input: String): Long? {
    var text = input.trim()
    var negative = false
    if (text.startsWith("-")) {
        negative = true
        text = text.substring(1)
    } else if (text.startsWith("+")) {
        text = text.substring(1)
    }
    text = text.trimStart()
    if (text.startsWith("$")) text = text.substring(1).trim()
    val parts = text.split(".")
    if (parts.size > 2) return null
    val dollarText = parts[0].replace(",", "")
    if (dollarText.isEmpty() || dollarText.any { it !in '0'..'9' }) return null
    val dollars = dollarText.toLongOrNull() ?: return null
    val fractionText = if (parts.size == 2) parts[1] else ""
    if (fractionText.length > 2 || fractionText.any { it !in '0'..'9' }) return null
    val fraction = when (fractionText.length) {
        0 -> 0L
        1 -> (fractionText[0] - '0') * 10L
        else -> fractionText.toLong()
    }
    val total = try {
        Math.addExact(Math.multiplyExact(dollars, 100L), fraction)
    } catch (_: ArithmeticException) {
        return null
    }
    return if (negative) -total else total
}

private fun formatCents(cents: Long): String {
    val negative = cents < 0
    val absolute = if (negative) -cents else cents
    return (if (negative) "-$" else "$") + (absolute / 100) +
        "." + (absolute % 100).toString().padStart(2, '0')
}

private fun isIsoDate(text: String): Boolean {
    if (text.length != 10 || text[4] != '-' || text[7] != '-') return false
    if (text.indices.any { it != 4 && it != 7 && text[it] !in '0'..'9' }) return false
    val year = text.substring(0, 4).toIntOrNull() ?: return false
    val month = text.substring(5, 7).toIntOrNull() ?: return false
    val day = text.substring(8, 10).toIntOrNull() ?: return false
    val leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
    val days = when (month) {
        1, 3, 5, 7, 8, 10, 12 -> 31
        4, 6, 9, 11 -> 30
        2 -> if (leap) 29 else 28
        else -> return false
    }
    return day in 1..days
}

private fun execute(stmt: Stmt, state: MutableMap<String, Value>, functions: Map<String, FunctionDef>) {
    when (stmt) {
        is Stmt.Assign -> state[stmt.name] = eval(stmt.expr, state, functions)
        is Stmt.IfStmt -> {
            val branch = if (expectBool(eval(stmt.condition, state, functions))) stmt.thenBody else stmt.elseBody
            branch.forEach { execute(it, state, functions) }
        }
        is Stmt.WhileStmt -> {
            var iterations = 0
            while (expectBool(eval(stmt.condition, state, functions))) {
                iterations++
                if (iterations > 100000) throw ApexError("`while` exceeded 100,000 iterations")
                stmt.body.forEach { execute(it, state, functions) }
            }
        }
    }
}

class ScriptRuntime private constructor(
    val state: SnapshotStateMap<String, Value>,
    private val actions: Map<String, List<Stmt>>,
    private val functions: Map<String, FunctionDef>,
) {
    fun text(name: String): String = (state[name] as? Value.TextValue)?.value ?: ""
    fun int(name: String): Long = (state[name] as? Value.IntValue)?.value ?: -1L
    fun bool(name: String): Boolean = (state[name] as? Value.BoolValue)?.value ?: false

    fun setText(name: String, value: String) { state[name] = Value.TextValue(value) }
    fun setInt(name: String, value: Long) { state[name] = Value.IntValue(value) }

    fun perform(name: String): Boolean {
        val body = actions[name] ?: return false
        val next = HashMap(state)
        body.forEach { execute(it, next, functions) }
        state.clear()
        state.putAll(next)
        return true
    }

    companion object {
        fun fromScript(script: Script?): ScriptRuntime {
            val state = mutableStateMapOf<String, Value>()
            val functions = script?.functions ?: emptyMap()
            if (script != null) {
                for ((name, expr) in script.init) state[name] = eval(expr, state, functions)
            }
            return ScriptRuntime(state, script?.actions ?: emptyMap(), functions)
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


private fun editDistance(a: String, b: String): Int {
    val previous = IntArray(b.length + 1) { it }
    for (i in a.indices) {
        val current = IntArray(b.length + 1) { i + 1 }
        for (j in b.indices) {
            val substitution = previous[j] + if (a[i] == b[j]) 0 else 1
            current[j + 1] = minOf(current[j] + 1, previous[j + 1] + 1, substitution)
        }
        previous.indices.forEach { previous[it] = current[it] }
    }
    return previous[b.length]
}

fun apexSuggestion(name: String): String? {
    val normalized = name.replace("_", "").lowercase()
    val candidates = APEX_FUNCTIONS + APEX_ACTIONS
    val closest = candidates.minByOrNull { editDistance(normalized, it.replace("_", "").lowercase()) } ?: return null
    return closest.takeIf { editDistance(normalized, it.replace("_", "").lowercase()) <= 3 }
}
