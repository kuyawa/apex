package net.kuyawa.apex

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

class ApexCoreTest {
    private val repoRoot: File by lazy {
        var dir: File? = File(System.getProperty("user.dir") ?: ".").absoluteFile
        repeat(8) {
            val candidate = dir ?: error("could not locate repo root")
            if (File(candidate, "apps/v2/hello/hello.apx").isFile) return@lazy candidate
            dir = candidate.parentFile
        }
        error("could not locate repo root from ${System.getProperty("user.dir")}")
    }

    private fun load(name: String): ApxApp =
        loadApx(File(repoRoot, "apps/v2/$name/$name.apx").readBytes(), name)

    @Test
    fun allFourPackagesLoadWithIdsAndIcons() {
        val expected = mapOf(
            "hello" to "net.kuyawa.hello",
            "counter" to "net.kuyawa.counter",
            "todo" to "net.kuyawa.todo",
        )
        for ((name, id) in expected) {
            val app = load(name)
            assertEquals(id, app.manifest.id)
            assertNotNull(app.iconPng)
            assertEquals(LayoutKind.SCENE, app.root.kind)
        }
        assertTrue(load("todo").manifest.permissions == listOf("storage"))
        assertTrue(load("hello").manifest.permissions.isEmpty())
    }

    @Test
    fun counterActionsRunTheScript() {
        val runtime = ScriptRuntime.fromScript(load("counter").script)
        assertEquals(0L, runtime.int("count"))
        assertTrue(runtime.perform("increment"))
        assertEquals(1L, runtime.int("count"))
        assertTrue(runtime.perform("decrement"))
        assertTrue(runtime.perform("decrement"))
        assertEquals(-1L, runtime.int("count"))
        assertTrue(runtime.perform("reset"))
        assertEquals(0L, runtime.int("count"))
    }

    @Test
    fun todoActionsChangeTheSameStateAsDesktop() {
        val runtime = ScriptRuntime.fromScript(load("todo").script)
        assertTrue((runtime.state["todos"] as Value.ListValue).items.isEmpty())
        assertEquals(0L, runtime.int("remaining"))

        runtime.setText("draft", "Write tests")
        assertTrue(runtime.perform("add"))
        assertTrue(runtime.perform("cycle_priority"))
        assertEquals(listOf("High"), (runtime.state["priorities"] as Value.ListValue).items.map { (it as Value.TextValue).value })
        assertTrue(runtime.perform("toggle"))
        assertEquals(0L, runtime.int("remaining"))
        assertTrue(runtime.perform("delete"))
        assertTrue((runtime.state["todos"] as Value.ListValue).items.isEmpty())
    }

    @Test
    fun addressShorthandMatchesDesktopBehavior() {
        val shorthand = parseAddress("kuyawa.net/apex/todo")
        assertEquals("app://kuyawa.net/apex/todo.apx", shorthand.displayAddress)
        assertEquals("https://kuyawa.net/apex/todo.apx", shorthand.fetchUrl)
        assertTrue(shorthand.aliased)

        val direct = parseAddress("https://kuyawa.net/apex/todo.apx")
        assertEquals("https://kuyawa.net/apex/todo.apx", direct.fetchUrl)
        assertFalse(direct.aliased)

        val already = parseAddress("app://kuyawa.net/apex/todo.apx?x=1")
        assertEquals("app://kuyawa.net/apex/todo.apx?x=1", already.displayAddress)
    }

    @Test
    fun controlSheetLoadsWithoutPermissionsAndCoversEveryPortableNode() {
        val app = load("control-sheet")
        assertEquals("net.kuyawa.controlsheet", app.manifest.id)
        assertTrue(app.manifest.permissions.isEmpty())
        assertNotNull(app.iconPng)

        fun kinds(node: LayoutNode): Set<LayoutKind> =
            node.children.fold(setOf(node.kind)) { found, child -> found + kinds(child) }

        assertEquals(
            LayoutKind.entries.toSet() - setOf(LayoutKind.CENTER, LayoutKind.IMAGE, LayoutKind.THUMBNAILS, LayoutKind.CAMERA, LayoutKind.LAN, LayoutKind.CHAT, LayoutKind.CANVAS, LayoutKind.WEBVIEW),
            kinds(app.root),
        )
    }

    @Test
    fun controlSheetOptsIntoTheSharedSemanticTheme() {
        val app = load("control-sheet")
        assertTrue(app.formats.themed)
        assertEquals(ControlRole.PRIMARY, app.formats["primary_button"]?.role)
        assertEquals(ControlRole.SECONDARY, app.formats["button"]?.role)
        assertEquals(ControlRole.QUIET, app.formats["quiet_button"]?.role)
        assertEquals(ControlRole.DESTRUCTIVE, app.formats["danger_button"]?.role)
        assertEquals(600, app.formats["title"]?.weight)
        assertEquals(600, app.formats["section"]?.weight)
        assertEquals(ColorSpec.Token("background"), app.formats["page"]?.background)
        assertEquals(ColorSpec.Token("text"), app.formats["title"]?.color)

        val light = app.formats.palette(ThemeMode.LIGHT)
        val dark = app.formats.palette(ThemeMode.DARK)
        assertEquals(0xFFF4F6FAL, light.argb("background"))
        assertEquals(0xFF0F1218L, dark.argb("background"))
        assertEquals(0xFF1D4ED8L, light.argb("accent-text"))
        assertEquals(0xFF60A5FAL, dark.argb("accent-text"))
        assertEquals(0xFF2563EBL, light.argb("accent"))
        assertEquals(0xFFFFFFFFL, dark.argb("on-accent"))
        for (name in APEX_TOKEN_NAMES) {
            assertTrue("light token $name", light.tokens.containsKey(name))
            assertTrue("dark token $name", dark.tokens.containsKey(name))
        }

        // Hello migrated to semantic tokens in the full v2 pass.
        assertTrue(load("hello").formats.themed)
    }

    @Test
    fun themeOverridesAndFormatRolesParseWithDesktopVocabulary() {
        val formats = parseFormats(
            """
            theme "dark" {
                token "accent-text" "#93c5fd"
            }
            format "page" { background "surface" color "text" weight 400 }
            format "primary" { role "primary" size 16 weight 600 }
            """.trimIndent()
        )
        assertTrue(formats.themed)
        assertEquals(ColorSpec.Token("surface"), formats["page"]?.background)
        assertEquals(400, formats["page"]?.weight)
        assertEquals(ControlRole.PRIMARY, formats["primary"]?.role)
        assertEquals(600, formats["primary"]?.weight)
        assertEquals(0xFFF4F6FAL, formats.palette(ThemeMode.LIGHT).argb("background"))
        assertEquals(0xFF93C5FDL, formats.palette(ThemeMode.DARK).argb("accent-text"))
    }

    @Test
    fun customAndComponentScopedTokensResolveInBothThemes() {
        val formats = parseFormats(
            """
            theme "light" {
                token "brand.accent" "#123456"
                token "panel-accent" "#234567"
            }
            theme "dark" {
                token "brand.accent" "#abcdef"
                token "panel-accent" "#fedcba"
            }
            format "page" { background "brand.accent" color "panel-accent" }
            """.trimIndent()
        )
        assertTrue(formats.themed)
        assertEquals(ColorSpec.Token("brand.accent"), formats["page"]?.background)
        assertEquals(0xFF123456L, formats.palette(ThemeMode.LIGHT).argb("brand.accent"))
        assertEquals(0xFFABCDEFL, formats.palette(ThemeMode.DARK).argb("brand.accent"))
        assertEquals(0xFF234567L, formats.palette(ThemeMode.LIGHT).argb("panel-accent"))
    }

    @Test
    fun aReferencedCustomTokenNeedsLightAndDarkDefinitions() {
        val message = try {
            parseFormats(
                """
                theme "light" { token "brand.accent" "#123456" }
                format "page" { background "brand.accent" }
                """.trimIndent()
            )
            ""
        } catch (e: ApexError) {
            e.message.orEmpty()
        }
        assertTrue(message, message.contains("must be defined in both light and dark"))
    }

    @Test
    fun radiusIsAnOptionalFormatOverride() {
        val formats = parseFormats("format \"primary\" { role \"primary\" radius 10 }")
        assertEquals(10, formats["primary"]?.radius)
        val message = try {
            parseFormats("format \"primary\" { role \"primary\" radius 25 }")
            ""
        } catch (e: ApexError) {
            e.message.orEmpty()
        }
        assertTrue(message, message.contains("radius"))
    }

    @Test
    fun densityIsAnOptionalCompactFormatAttribute() {
        val formats = parseFormats("format \"toolbar\" { role \"quiet\" size 13 density \"compact\" }")
        assertEquals(ControlDensity.COMPACT, formats["toolbar"]?.density)
        val message = try {
            parseFormats("format \"toolbar\" { density \"tiny\" }")
            ""
        } catch (e: ApexError) {
            e.message.orEmpty()
        }
        assertTrue(message, message.contains("control density"))
    }

    @Test
    fun highContrastPalettesStrengthenNeutralsAndSurviveAppOverrides() {
        val formats = parseFormats(
            """
            theme "dark" {
                token "text" "#111111"
            }
            format "page" { background "background" color "text" }
            """.trimIndent()
        )
        val light = formats.palette(ThemeMode.LIGHT, highContrast = true)
        val dark = formats.palette(ThemeMode.DARK, highContrast = true)
        assertEquals(0xFFFFFFFFL, light.argb("background"))
        assertEquals(0xFF000000L, light.argb("text"))
        assertEquals(0xFF000000L, dark.argb("background"))
        assertEquals(0xFFFFFFFFL, dark.argb("text"))
        assertEquals(0xFF2563EBL, light.argb("accent"))
    }

    @Test
    fun controlSheetActionsMatchDesktopSemantics() {
        val runtime = ScriptRuntime.fromScript(load("control-sheet").script)
        assertEquals(0L, runtime.int("presses"))
        assertTrue(runtime.perform("increment"))
        assertTrue(runtime.perform("increment"))
        assertEquals(2L, runtime.int("presses"))
        assertTrue(runtime.perform("reset_count"))
        assertEquals(0L, runtime.int("presses"))

        runtime.setText("input", "Hello, Android")
        assertTrue(runtime.perform("submit_input"))
        assertEquals("Hello, Android", (runtime.state["echo"] as Value.TextValue).value)
        assertEquals(1L, runtime.int("submissions"))
        assertEquals("", runtime.text("input"))
        assertFalse(runtime.bool("input_invalid"))
        assertTrue(runtime.perform("submit_input"))
        assertEquals("Empty input ignored.", (runtime.state["echo"] as Value.TextValue).value)
        assertTrue(runtime.bool("input_invalid"))

        runtime.setInt("check_selected", 1L)
        assertTrue(runtime.perform("toggle_check"))
        assertEquals(3L, runtime.int("check_count"))
        assertEquals(
            listOf(true, true, true, false),
            (runtime.state["check_flags"] as Value.ListValue).items.map { (it as Value.BoolValue).value },
        )

        runtime.setInt("table_selected", 0L)
        assertTrue(runtime.perform("select_table"))
        assertEquals("Layout passes", (runtime.state["table_notice"] as Value.TextValue).value)
        assertTrue(runtime.perform("cycle_table"))
        assertEquals(
            listOf("Low", "Normal", "Low"),
            (runtime.state["table_badges"] as Value.ListValue).items.map { (it as Value.TextValue).value },
        )
        assertTrue(runtime.perform("toggle_table"))
        assertTrue(runtime.perform("delete_table"))
        assertEquals(2L, (runtime.state["table_items"] as Value.ListValue).items.size.toLong())
        assertEquals(-1L, runtime.int("table_selected"))

        runtime.setInt("data_selected", 3L)
        assertTrue(runtime.perform("select_data"))
        assertEquals("Buttons", (runtime.state["data_notice"] as Value.TextValue).value)
        assertEquals("Both hosts", (runtime.state["data_platform_notice"] as Value.TextValue).value)
        assertEquals("Runtime", (runtime.state["data_owner_notice"] as Value.TextValue).value)
        assertEquals("Ready", (runtime.state["data_status_notice"] as Value.TextValue).value)
    }

    @Test
    fun controlSheetInvalidIndexRollsBack() {
        val runtime = ScriptRuntime.fromScript(load("control-sheet").script)
        val guard = (runtime.state["guard"] as Value.TextValue).value
        var failed = false
        try {
            runtime.perform("bad_index")
        } catch (e: ApexError) {
            failed = true
            assertTrue(e.message.orEmpty().contains("out of range"))
        }
        assertTrue(failed)
        assertEquals(guard, (runtime.state["guard"] as Value.TextValue).value)
        assertEquals(3, (runtime.state["table_items"] as Value.ListValue).items.size)
    }

    @Test
    fun ticTacToeLoadsWithBoundEnabledSquareButtons() {
        val app = load("tic-tac-toe")
        assertEquals("net.kuyawa.tictactoe", app.manifest.id)
        assertTrue(app.manifest.permissions.isEmpty())
        assertNotNull(app.iconPng)

        fun all(node: LayoutNode): List<LayoutNode> =
            listOf(node) + node.children.flatMap(::all)
        val nodes = all(app.root)
        val cells = nodes.filter { it.kind == LayoutKind.BUTTON && it.bind != null }
        assertEquals(9, cells.size)
        for ((i, cell) in cells.withIndex()) {
            assertEquals("c$i", cell.bind)
            assertEquals("e$i", cell.enabled)
            assertEquals("play$i", cell.action)
            assertTrue(cell.square)
            assertTrue(cell.fill)
        }
        assertTrue(nodes.count { it.kind == LayoutKind.ROW && it.nowrap && it.children.size == 3 } >= 3)
    }

    @Test
    fun ticTacToeXWinDrawAndResetMatchDesktopSemantics() {
        val runtime = ScriptRuntime.fromScript(load("tic-tac-toe").script)
        fun text(name: String) = (runtime.state[name] as Value.TextValue).value
        fun flag(name: String) = (runtime.state[name] as Value.BoolValue).value
        assertEquals("X to move", text("status"))
        assertTrue(runtime.perform("play0"))
        assertEquals("X", text("c0"))
        assertFalse(flag("e0"))
        assertTrue(runtime.perform("play0"))
        assertEquals(1L, runtime.int("moves"))
        for (action in listOf("play4", "play1", "play5", "play2")) {
            assertTrue(runtime.perform(action))
        }
        assertEquals("X wins!", text("status"))
        assertEquals(1L, runtime.int("x_wins"))
        for (i in 0..8) assertFalse(flag("e$i"))
        assertTrue(runtime.perform("play6"))
        assertEquals("·", text("c6"))
        assertTrue(runtime.perform("new_round"))
        assertEquals("X to move", text("status"))
        assertEquals(1L, runtime.int("x_wins"))

        for (action in listOf("play0", "play3", "play1", "play4", "play5", "play8", "play6", "play2", "play7")) {
            assertTrue(runtime.perform(action))
        }
        assertEquals("Draw game!", text("status"))
        assertEquals(1L, runtime.int("draws"))
    }

    @Test
    fun expensesSqliteModuleAndFunctionsLoad() {
        val app = load("expenses")
        assertEquals("net.kuyawa.expenses", app.manifest.id)
        assertEquals(listOf("storage"), app.manifest.permissions)
        assertEquals(listOf("sqlite"), app.manifest.modules.map { it.name })
        assertEquals("storage", app.manifest.modules.single().capabilities.single())
        val runtime = ScriptRuntime.fromScript(app.script)
        assertFalse(runtime.bool("storage_ready"))
        assertTrue(app.script!!.functions.containsKey("sqlite_query"))
        val script = parseScript(
            """
            state { value = 0 }
            function "double" (x) { result = x * 2 }
            action "go" { value = double(21) }
            """.trimIndent(),
        )
        val testRuntime = ScriptRuntime.fromScript(script)
        assertTrue(testRuntime.perform("go"))
        assertEquals(42L, testRuntime.int("value"))
    }

    @Test
    fun todoJsonStoreRoundTripsThroughTheAndroidImplementation() {
        val runtime = ScriptRuntime.fromScript(load("todo").script)
        runtime.setText("draft", "Android task")
        assertTrue(runtime.perform("add"))
        runtime.setInt("selected", 0)
        assertTrue(runtime.perform("toggle"))

        val file = File.createTempFile("apex-android-todo-", ".json")
        try {
            saveTodo2Store(runtime, file)
            val restored = ScriptRuntime.fromScript(load("todo").script)
            loadTodo2Store(restored, file)
            assertEquals(listOf("Android task"), (restored.state["todos"] as Value.ListValue).items.map { (it as Value.TextValue).value })
            assertEquals(listOf(true), (restored.state["done"] as Value.ListValue).items.map { (it as Value.BoolValue).value })
            assertEquals(0L, restored.int("remaining"))
            assertEquals(-1L, restored.int("selected"))
        } finally {
            file.delete()
        }
    }
    @Test
    fun galleryBundlesSupportImagesAndThumbnails() {
        val app = load("gallery")
        assertEquals(listOf("files"), app.manifest.permissions)
        assertEquals(9, app.supportImages.size)
        assertEquals(
            (1..9).map { "support/image$it.jpg" }.toSet(),
            app.supportImages.keys,
        )
        assertTrue(app.supportImages.keys.all { it.startsWith("support/") })
        fun kinds(node: LayoutNode): Set<LayoutKind> =
            node.children.fold(setOf(node.kind)) { found, child -> found + kinds(child) }
        assertTrue(LayoutKind.THUMBNAILS in kinds(app.root))
    }

    @Test
    fun datatableAlignTakesOneLeftOrRightValuePerColumn() {
        val root = parseLayout(
            "scene { datatable { headers \"A|B\" bindings \"aa|bb\" select \"sel\" align \"left|right\" } }"
        )
        assertEquals("left|right", root.children.single().align)
        val badCount = runCatching {
            parseLayout("scene { datatable { headers \"A|B\" bindings \"aa|bb\" select \"sel\" align \"right\" } }")
        }.exceptionOrNull()?.message.orEmpty()
        assertTrue(badCount, badCount.contains("one value per column"))
        assertEquals(
            "`align` is only valid on `datatable` nodes",
            runCatching { parseLayout("scene { label \"x\" { align \"right\" } }") }.exceptionOrNull()?.message,
        )
    }

    @Test
    fun datatableParsesTheDisabledRowMask() {
        val table = parseLayout(
            "scene { datatable { headers \"A\" bindings \"rows\" disabled \"off\" } }"
        ).children.single()
        assertEquals("off", table.disabled)
    }

    @Test
    fun textFieldParsesTheInvalidStateBinding() {
        val field = parseLayout("scene { textfield { bind \"name\" invalid \"name_bad\" } }")
            .children.single()
        assertEquals("name_bad", field.invalid)
        val helpers = parseLayout(
            "scene { textfield { bind \"name\" helper \"name_helper\" warning \"name_warning\" } }"
        ).children.single()
        assertEquals("name_helper", helpers.helper)
        assertEquals("name_warning", helpers.warning)
    }


    @Test
    fun themeLabLoadsWithHintAndBundledThumbnails() {
        val app = load("theme-lab")
        assertEquals("net.kuyawa.themelab", app.manifest.id)
        assertEquals("dark", app.manifest.themeHint)
        assertEquals(4, app.supportImages.size)
        assertTrue(app.formats.themed)
    }

    @Test
    fun sharedThemeLibraryMatchesTheSharedJson() {
        val json = org.json.JSONObject(File(repoRoot, "design/theme_libraries.json").readText())
        assertEquals(json.length(), SHARED_THEME_LIBRARIES.size)
        for (library in SHARED_THEME_LIBRARIES) {
            val entry = json.getJSONObject(library.name)
            for ((mode, colors) in listOf("light" to library.light, "dark" to library.dark)) {
                val expected = entry.getJSONObject(mode)
                assertEquals(expected.length(), colors.size)
                for ((name, value) in colors) {
                    assertEquals(
                        expected.getString(name).removePrefix("#").uppercase(),
                        String.format(java.util.Locale.US, "%06X", value and 0xFFFFFFL),
                    )
                }
            }
        }
        val base = parseFormats("format \"page\" { color \"accent-text\" }")
        val themed = base.withSharedTheme("violet")
        assertEquals(0xFF5B21B6L, themed.palette(ThemeMode.LIGHT).argb("accent-text"))
        assertEquals(0xFFC4B5FDL, themed.palette(ThemeMode.DARK).argb("accent-text"))
    }

    @Test
    fun geometryConstantsMatchTheSharedJsonContract() {
        val json = org.json.JSONObject(File(repoRoot, "design/geometry.json").readText())
        assertEquals(json.getInt("controlRadius"), HostGeometry.CONTROL_RADIUS)
        assertEquals(json.getInt("cardRadius"), HostGeometry.CARD_RADIUS)
        assertEquals(json.getInt("desktopControlHeight"), HostGeometry.DESKTOP_CONTROL_HEIGHT)
        assertEquals(json.getInt("desktopActionButtonHeight"), HostGeometry.DESKTOP_ACTION_BUTTON_HEIGHT)
        assertEquals(json.getInt("androidTouchTarget"), HostGeometry.ANDROID_TOUCH_TARGET)
        assertEquals(json.getInt("desktopTableRowHeight"), HostGeometry.DESKTOP_TABLE_ROW_HEIGHT)
        assertEquals(json.getInt("spaceXs"), HostGeometry.SPACE_XS)
        assertEquals(json.getInt("spaceSm"), HostGeometry.SPACE_SM)
        assertEquals(json.getInt("spaceMd"), HostGeometry.SPACE_MD)
        assertEquals(json.getInt("spaceLg"), HostGeometry.SPACE_LG)
        assertEquals(json.getInt("spaceXl"), HostGeometry.SPACE_XL)
        assertEquals(json.getInt("space2xl"), HostGeometry.SPACE_2XL)
        assertEquals(json.getInt("elevationFlat"), HostGeometry.ELEVATION_FLAT)
        assertEquals(json.getInt("elevationRaised"), HostGeometry.ELEVATION_RAISED)
        assertEquals(json.getInt("elevationOverlay"), HostGeometry.ELEVATION_OVERLAY)
    }

    @Test
    fun cameraIsKnownAndCameraNodeValidatesItsFacingAndMode() {
        assertTrue(load("selfie-booth").manifest.permissions == listOf("camera"))
        assertTrue(load("qr-scanner").manifest.permissions == listOf("camera", "files"))
        assertEquals("front", load("selfie-booth").let(::cameraNode)?.facing)
        assertEquals("qr", load("qr-scanner").let(::cameraNode)?.mode)
        val badFacing = try {
            parseLayout("scene { camera { facing \"side\" } }")
            ""
        } catch (e: ApexError) {
            e.message.orEmpty()
        }
        assertTrue(badFacing, badFacing.contains("facing"))
    }

    private fun cameraNode(app: ApxApp): LayoutNode? {
        fun find(node: LayoutNode): LayoutNode? {
            if (node.kind == LayoutKind.CAMERA) return node
            return node.children.firstNotNullOfOrNull(::find)
        }
        return find(app.root)
    }


    @Test
    fun qrLumaDecodesTheBundledFixtureInAllRotations() {
        val data = javaClass.classLoader!!.getResourceAsStream("test-qr-luma.raw")!!.use { it.readBytes() }
        assertEquals(600 * 600, data.size)
        assertEquals("https://example.com", QrDecoder.decode(data, 600, 600))
        val rotated90 = ByteArray(data.size)
        for (y in 0 until 600) for (x in 0 until 600) rotated90[x * 600 + (599 - y)] = data[y * 600 + x]
        assertEquals("https://example.com", QrDecoder.decode(rotated90, 600, 600))
        val rotated180 = data.reversedArray()
        assertEquals("https://example.com", QrDecoder.decode(rotated180, 600, 600))
        val rotated270 = ByteArray(data.size)
        for (y in 0 until 600) for (x in 0 until 600) rotated270[(599 - x) * 600 + y] = data[y * 600 + x]
        assertEquals("https://example.com", QrDecoder.decode(rotated270, 600, 600))
    }


    @Test
    fun messengerLoadsWithLocalNetworkAndLanNode() {
        val app = load("messenger")
        assertEquals("net.kuyawa.messenger", app.manifest.id)
        assertEquals(listOf("local_network"), app.manifest.permissions)
        fun all(node: LayoutNode): List<LayoutNode> =
            listOf(node) + node.children.flatMap(::all)
        val nodes = all(app.root)
        val lan = nodes.first { it.kind == LayoutKind.LAN }
        assertEquals("Home", lan.text)
        assertEquals("messages|peers", lan.bindings)
        assertEquals("mine", lan.checked)
        assertEquals("lan_changed", lan.action)
        val chat = nodes.first { it.kind == LayoutKind.CHAT }
        assertEquals("messages", chat.bind)
        assertEquals("mine", chat.checked)
        assertEquals(1, nodes.count { it.icon == "theme" && it.action == "apex.theme.cycle" })
        assertEquals(1, nodes.count { it.icon == "contrast" && it.action == "apex.theme.toggle_contrast" })
        val appName = app.root.children.first { it.kind == LayoutKind.SCENE && it.text == "name" }
        assertTrue(appName.showWhen == "showing_name")
        val chatScene = app.root.children.first { it.kind == LayoutKind.SCENE && it.text == "chat" }
        assertTrue(chatScene.showWhen == "showing_chat")
        val composerRow = nodes.first {
            it.kind == LayoutKind.ROW && it.children.any { child -> child.bind == "draft" }
        }
        assertEquals("composer row flags", listOf(true, false), composerRow.children.map { it.fill })
        assertEquals("composer row single line", true, composerRow.nowrap)

        val bad = try {
            parseLayout("scene { lan \"Home\" { bindings \"messages|peers\" action \"x\" } }")
            ""
        } catch (e: ApexError) {
            e.message.orEmpty()
        }
        assertTrue(bad, bad.contains("checked"))
    }

    @Test
    fun tetrisUsesGenericCanvasAndScriptRules() {
        val app = load("tetris")
        assertEquals("net.kuyawa.tetris", app.manifest.id)
        assertTrue(app.manifest.permissions.isEmpty())
        val canvas = app.root.children.first { it.kind == LayoutKind.CANVAS }
        assertEquals("Tetris", canvas.text)
        assertEquals("frame", canvas.bind)
        assertEquals("canvas_event", canvas.action)
        assertEquals("ticking", canvas.tick)
        assertEquals("help_on", canvas.backWhen)
        assertTrue(canvas.children.isEmpty())

        val runtime = ScriptRuntime.fromScript(app.script)
        HostCanvas.publish(listOf(Value.TextValue("ready")), 560, 800)
        assertTrue(runtime.perform("canvas_event"))
        assertEquals(0L, runtime.int("phase"))
        val frame = runtime.state["frame"] as? Value.ListValue
        assertTrue(frame != null && frame.items.isNotEmpty())

        HostCanvas.publish(listOf(Value.TextValue("key"), Value.TextValue("enter")), 560, 800)
        assertTrue(runtime.perform("canvas_event"))
        assertEquals(1L, runtime.int("phase"))
        assertTrue(runtime.bool("ticking"))

        HostCanvas.publish(listOf(Value.TextValue("key"), Value.TextValue("down")), 560, 800)
        assertTrue(runtime.perform("canvas_event"))
        val board = runtime.state["board"] as Value.ListValue
        assertTrue(board.items.any { it is Value.IntValue && it.value != 0L })

        HostCanvas.publish(listOf(Value.TextValue("key"), Value.TextValue("h")), 560, 800)
        assertTrue(runtime.perform("canvas_event"))
        assertTrue(runtime.bool("help_on"))
        HostCanvas.publish(listOf(Value.TextValue("back")), 560, 800)
        assertTrue(runtime.perform("canvas_event"))
        assertFalse(runtime.bool("help_on"))

        HostCanvas.publish(listOf(Value.TextValue("key"), Value.TextValue("p")), 560, 800)
        assertTrue(runtime.perform("canvas_event"))
        assertEquals(2L, runtime.int("phase"))
    }
    @Test
    fun appScriptWhileLoopsAccumulate() {
        val runtime = ScriptRuntime.fromScript(parseScript("""
            state { total = 0 i = 0 }
            action "sum" {
                while i < 5 {
                    total = total + i
                    i = i + 1
                }
            }
        """))
        assertTrue(runtime.perform("sum"))
        assertEquals(10L, runtime.int("total"))
    }
    @Test
    fun defaultAppGalleryMatchesTheV2Packages() {
        val catalog = parseAppCatalog(File(repoRoot, "gallery/apps.json").readText())
        assertEquals(13, catalog.size)
        for (entry in catalog) {
            assertEquals("app://kuyawa.net/apex/${entry.slug}.apx", entry.url)
            assertTrue("missing gallery icon ${entry.icon}", File(repoRoot, "gallery/${entry.icon}").isFile)
            val app = load(entry.slug)
            assertEquals(entry.appId, app.manifest.id)
            assertEquals(entry.name, app.manifest.name)
            assertEquals(entry.version, app.manifest.version)
        }
    }

    @Test
    fun feedReaderDeclaresInternetAndOnlyThreeFixedFeedUrls() {
        val app = load("feed-reader")
        assertEquals("net.kuyawa.feedreader", app.manifest.id)
        assertEquals(listOf("internet", "webview"), app.manifest.permissions)
        val runtime = ScriptRuntime.fromScript(app.script)
        val urls = (runtime.state["feed_urls"] as Value.ListValue).items.map { (it as Value.TextValue).value }
        assertEquals(
            listOf(
                "https://news.ycombinator.com/rss",
                "https://feeds.arstechnica.com/arstechnica/index",
                "https://theverge.com/rss/index.xml",
            ),
            urls,
        )
    }

    @Test
    fun appReviewStartsEveryRequestedPermissionOn() {
        assertEquals(
            mapOf("internet" to true, "webview" to true),
            defaultPermissionChoices(load("feed-reader").manifest.permissions),
        )
        assertEquals(emptyMap<String, Boolean>(), defaultPermissionChoices(emptyList()))
    }

    @Test
    fun apexRegistryMatchesHostFunctionsAndActions() {
        val raw = File(repoRoot, "docs/apex-api.json").readText()
        val names = Regex("""name"\s*:\s*"(apex\.[^"]+)"""").findAll(raw)
            .map { it.groupValues[1] }.toSet()
        assertEquals(APEX_FUNCTIONS + APEX_ACTIONS, names)
        assertTrue((APEX_FUNCTIONS + APEX_ACTIONS).all { it.count { c -> c == '.' } >= 2 })
        val stateError = runCatching { parseScript("state { apex.foo = 1 }") }
            .exceptionOrNull()?.message.orEmpty()
        assertTrue(stateError, stateError.contains("reserved `apex.`"))
        val actionError = runCatching {
            parseScript("state { x = 1 } action \"apex.custom\" { x = 2 }")
        }.exceptionOrNull()?.message.orEmpty()
        assertTrue(actionError, actionError.contains("reserved `apex.`"))
        assertEquals("apex.feed.fetch", apexSuggestion("apex.feed.fetchh"))
    }

    @Test
    fun iconIsAButtonOnlyThemeOrContrastProperty() {
        val root = parseLayout("scene { button \"Theme\" { action \"go\" icon \"theme\" } }")
        assertEquals("theme", root.children.single().icon)
        val invalid = runCatching {
            parseLayout("scene { button \"Theme\" { action \"go\" icon \"sun\" } }")
        }.exceptionOrNull()?.message.orEmpty()
        assertTrue(invalid, invalid.contains("`theme`") || invalid.contains("`contrast`"))
        val wrongKind = runCatching {
            parseLayout("scene { label \"Theme\" { icon \"theme\" } }")
        }.exceptionOrNull()?.message.orEmpty()
        assertTrue(wrongKind, wrongKind.contains("only valid on `button`"))
        val fitRow = parseLayout("scene { row { fit \"true\" label \"x\" { } } }")
        assertTrue(fitRow.children.single().fit)
        val badFit = runCatching { parseLayout("scene { label \"x\" { fit \"true\" } }") }
            .exceptionOrNull()?.message.orEmpty()
        assertTrue(badFit, badFit.contains("only valid on `row`"))
    }

    @Test
    fun webviewRequiresAUrlBindingAndIsALeaf() {
        val root = parseLayout("scene { webview { bind \"page_url\" fill \"true\" } }")
        assertEquals(LayoutKind.WEBVIEW, root.children.single().kind)
        assertEquals("page_url", root.children.single().bind)
        val missing = runCatching { parseLayout("scene { webview { fill \"true\" } }") }
            .exceptionOrNull()?.message.orEmpty()
        assertTrue(missing, missing.contains("needs a `bind` URL"))
        val child = runCatching { parseLayout("scene { webview { bind \"url\" label \"no\" {} } }") }
            .exceptionOrNull()?.message.orEmpty()
        assertTrue(child, child.contains("cannot contain child"))
    }

    @Test
    fun feedOnOpenWithoutInternetGrantShowsAStatusInsteadOfFetching() {
        FeedHost.internetGranted = false
        try {
            val app = load("feed-reader")
            val runtime = ScriptRuntime.fromScript(app.script)
            assertTrue(runtime.perform("on_open"))
            assertTrue(runtime.text("status").contains("Internet access is off for this run"))
            assertTrue((runtime.state["titles"] as Value.ListValue).items.isEmpty())
            assertFalse(runtime.perform("refresh"))
        } finally {
            FeedHost.internetGranted = false
        }
    }

    @Test
    fun feedSourceButtonSelectsAndAttemptsToLoadImmediately() {
        FeedHost.internetGranted = false
        try {
            val app = load("feed-reader")
            val runtime = ScriptRuntime.fromScript(app.script)
            assertTrue(runtime.perform("select_ars"))
            assertEquals(1L, runtime.int("selected_feed"))
            assertEquals("Ars Technica", runtime.text("source_name"))
            assertTrue(runtime.text("status").contains("Internet access is off for this run"))
        } finally {
            FeedHost.internetGranted = false
        }
    }

    @Test
    fun feedParserHandlesRssCdataAndAtomLinks() {
        val rss = """<rss><channel><title>Feed</title><item><title>First &amp; Best</title><link>https://example.com/a</link><pubDate>Wed, 30 Dec 2026 16:50:14 +0000</pubDate><description><![CDATA[<p>Hello <b>world</b> &amp; welcome.</p>]]></description></item></channel></rss>"""
        val rssItems = parseFeedXml(rss, "https://example.com/feed")
        assertEquals(1, rssItems.size)
        assertEquals("First & Best", rssItems[0].title)
        assertEquals("2026-12-30", rssItems[0].date)
        assertEquals("Hello world & welcome.", rssItems[0].summary)
        val numeric = parseFeedXml(
            """<rss><channel><item><title>N</title><link>https://example.com/n</link><description>More&#8230; &#x2713;</description></item></channel></rss>""",
            "https://example.com/feed",
        )
        assertEquals("More… ✓", numeric[0].summary)
        assertEquals("https://example.com/a", rssItems[0].link)

        val atom = """<feed xmlns="http://www.w3.org/2005/Atom"><title>Feed</title><entry><title>Atom story</title><link rel="alternate" href="https://example.com/atom"/><published>2026-12-30T12:04:09-05:00</published><summary>Plain summary.</summary></entry></feed>"""
        val atomItems = parseFeedXml(atom, "https://example.com/feed")
        assertEquals(1, atomItems.size)
        assertEquals("Atom story", atomItems[0].title)
        assertEquals("2026-12-30", atomItems[0].date)
        assertEquals("Plain summary.", atomItems[0].summary)
        assertEquals("https://example.com/atom", atomItems[0].link)
    }
}
