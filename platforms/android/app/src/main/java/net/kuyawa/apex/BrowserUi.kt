package net.kuyawa.apex


import android.content.Context
import android.content.Intent
import android.graphics.BitmapFactory
import android.net.Uri
import android.provider.OpenableColumns
import android.view.ViewGroup
import android.webkit.CookieManager
import android.webkit.WebResourceRequest
import android.webkit.WebSettings
import android.webkit.WebStorage
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.activity.SystemBarStyle
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.rememberTransformableState
import androidx.compose.foundation.gestures.transformable
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Checkbox
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshots.SnapshotStateMap
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.viewinterop.AndroidView
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlin.math.roundToLong
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.io.File

private val Bg = Color(0xFF0B1220)
private val AppBg = Color(0xFF07101D)
private val Panel = Color(0xFF111C2E)
private val TextLight = Color(0xFFF8FAFC)
private val Muted = Color(0xFF94A3B8)
private val Accent = Color(0xFF60A5FA)
private val Primary = Color(0xFF2563EB)
private val Safe = Color(0xFF86EFAC)
private val SafeBg = Color(0xFF0F2A22)
private val ErrorColor = Color(0xFFFDA4AF)
private val Basic = Color(0xFFFDE68A)
private val BasicBg = Color(0xFF3A3218)

private const val THUMBNAIL_ASPECT_RATIO = 3f / 2f
private const val RECENTS_PREFS = "apex.recent-apps"
private const val RECENTS_KEY = "apps"

private fun loadRecentApps(context: Context): List<RecentApp> =
    decodeRecentApps(
        context.getSharedPreferences(RECENTS_PREFS, Context.MODE_PRIVATE)
            .getString(RECENTS_KEY, null)
    ).filter { entry ->
        val uri = Uri.parse(entry.uri)
        if (uri.scheme == "file") {
            uri.path?.let { File(it).isFile } == true
        } else {
            try {
                context.contentResolver.openAssetFileDescriptor(uri, "r")?.use { true } ?: false
            } catch (_: Exception) {
                false
            }
        }
    }

private fun saveRecentApps(context: Context, apps: List<RecentApp>) {
    context.getSharedPreferences(RECENTS_PREFS, Context.MODE_PRIVATE)
        .edit().putString(RECENTS_KEY, encodeRecentApps(apps)).apply()
}

private fun rememberRecentApp(
    context: Context,
    apps: List<RecentApp>,
    app: ApxApp,
    source: String,
): List<RecentApp> {
    if (!source.startsWith("content://") && !source.startsWith("file://")) return apps
    val uri = Uri.parse(source)
    try {
        context.contentResolver.takePersistableUriPermission(
            uri,
            Intent.FLAG_GRANT_READ_URI_PERMISSION,
        )
    } catch (_: Exception) {
        // A VIEW grant may be transient. Keep the entry; a later stale tap
        // reports an error instead of pretending the file is still readable.
    }
    var iconFile: String? = null
    app.iconPng?.let { bytes ->
        try {
            val dir = File(context.filesDir, "recent-icons").apply { mkdirs() }
            val file = File(dir, "${source.hashCode().toUInt().toString(16)}.png")
            file.writeBytes(bytes)
            iconFile = file.absolutePath
        } catch (_: Exception) {
            // The tile falls back to the app's initial if the icon cannot be saved.
        }
    }
    val entry = RecentApp(
        uri = source,
        name = app.manifest.name,
        appId = app.manifest.id,
        version = app.manifest.version,
        iconFile = iconFile,
        lastOpenedAt = System.currentTimeMillis(),
    )
    val next = addRecentApp(apps, entry)
    saveRecentApps(context, next)
    return next
}

private fun clearRecentApps(context: Context, apps: List<RecentApp>) {
    for (entry in apps) {
        try {
            context.contentResolver.releasePersistableUriPermission(
                Uri.parse(entry.uri),
                Intent.FLAG_GRANT_READ_URI_PERMISSION,
            )
        } catch (_: Exception) {
            // A transient VIEW grant was never persisted; nothing to release.
        }
        entry.iconFile?.let { File(it).delete() }
    }
    saveRecentApps(context, emptyList())
}

/** Matches Rust's THEMED_CONTROL_RADIUS: buttons, fields, row surfaces, chips. */
private val ControlCornerRadius = HostGeometry.CONTROL_RADIUS.dp

private enum class ThemePreference(val label: String) {
    SYSTEM("System"),
    LIGHT("Light"),
    DARK("Dark"),
}

private const val THEME_PREFERENCES = "apex.theme-preferences"

private fun loadThemePreference(context: Context, appId: String): ThemePreference? =
    when (context.getSharedPreferences(THEME_PREFERENCES, Context.MODE_PRIVATE)
        .getString(appId, null)) {
        "light" -> ThemePreference.LIGHT
        "dark" -> ThemePreference.DARK
        "system" -> ThemePreference.SYSTEM
        else -> null
    }

private fun themePreferenceForApp(context: Context, app: ApxApp): ThemePreference =
    loadThemePreference(context, app.manifest.id)
        ?: when (app.manifest.themeHint) {
            "light" -> ThemePreference.LIGHT
            "dark" -> ThemePreference.DARK
            else -> ThemePreference.SYSTEM
        }

private fun saveThemePreference(
    context: Context,
    appId: String,
    preference: ThemePreference,
    appHasHint: Boolean,
) {
    val editor = context.getSharedPreferences(THEME_PREFERENCES, Context.MODE_PRIVATE).edit()
    when (preference) {
        ThemePreference.SYSTEM -> if (appHasHint) editor.putString(appId, "system") else editor.remove(appId)
        ThemePreference.LIGHT -> editor.putString(appId, "light")
        ThemePreference.DARK -> editor.putString(appId, "dark")
    }
    editor.apply()
}

private const val HIGH_CONTRAST_KEY = "__high_contrast__"

private fun loadHighContrastPreference(context: Context): Boolean =
    context.getSharedPreferences(THEME_PREFERENCES, Context.MODE_PRIVATE)
        .getBoolean(HIGH_CONTRAST_KEY, false)

private fun saveHighContrastPreference(context: Context, enabled: Boolean) {
    context.getSharedPreferences(THEME_PREFERENCES, Context.MODE_PRIVATE)
        .edit().putBoolean(HIGH_CONTRAST_KEY, enabled).apply()
}

private val LocalCameraGranted = compositionLocalOf { false }
private val LocalNetworkGranted = compositionLocalOf { false }
private val LocalWebviewGranted = compositionLocalOf { false }

private data class AppearanceControls(
    val preference: ThemePreference,
    val highContrast: Boolean,
    val onPreferenceChange: (ThemePreference) -> Unit,
    val onHighContrastChange: (Boolean) -> Unit,
)
private val LocalAppearanceControls = compositionLocalOf<AppearanceControls?> { null }

private fun hasLayoutKind(node: LayoutNode, kind: LayoutKind): Boolean =
    node.kind == kind || node.children.any { hasLayoutKind(it, kind) }

private val LocalApexTheme = compositionLocalOf<ThemePalette> {
    error("ApexTheme is only available inside a themed AppSurface")
}

private fun ThemePalette.color(name: String): Color = Color(argb(name))

private fun ThemePalette.resolveColor(spec: ColorSpec?): Color? =
    resolve(spec)?.let(::Color)

private fun ThemePalette.orLegacy(token: String, legacy: Color): Color =
    if (themed) color(token) else legacy

private fun FormatDef?.textColor(palette: ThemePalette): Color =
    palette.resolveColor(this?.color)
        ?: if (palette.themed) palette.color("text") else TextLight

private fun FormatDef?.backgroundColor(palette: ThemePalette): Color? =
    palette.resolveColor(this?.background)

private fun FormatDef?.fontSize(palette: ThemePalette, legacy: Float = 18f): Float =
    this?.size ?: if (palette.themed) 16f else legacy

private fun FormatDef?.fontWeight(): FontWeight =
    if (this?.weight == 600) FontWeight.SemiBold else FontWeight.Normal

private fun apexColorScheme(palette: ThemePalette) =
    (if (palette.mode == ThemeMode.DARK) darkColorScheme() else lightColorScheme()).copy(
        primary = palette.color("accent"),
        onPrimary = palette.color("on-accent"),
        background = palette.color("background"),
        onBackground = palette.color("text"),
        surface = palette.color("surface"),
        onSurface = palette.color("text"),
        surfaceVariant = palette.color("surface-muted"),
        onSurfaceVariant = palette.color("text-muted"),
        outline = palette.color("border-strong"),
        outlineVariant = palette.color("border"),
        error = palette.color("danger"),
    )

private sealed interface Screen {
    data object Home : Screen
    data class Review(
        val app: ApxApp,
        val source: String,
        val returnAddress: String?,
    ) : Screen
    data class Run(
        val app: ApxApp,
        val runtime: ScriptRuntime,
        val storageGranted: Boolean,
        val filesGranted: Boolean,
        val cameraGranted: Boolean,
        val localNetworkGranted: Boolean,
        val webviewGranted: Boolean,
        val returnAddress: String?,
        val initialError: String?,
    ) : Screen
}

@Composable
fun ApexBrowserApp(
    initialAddress: String? = null,
    initialViewUri: Uri? = null,
    onViewUriHandled: () -> Unit = {},
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var screen by remember { mutableStateOf<Screen>(Screen.Home) }
    var address by remember { mutableStateOf(initialAddress.orEmpty()) }
    var loading by remember { mutableStateOf(false) }
    var homeError by remember { mutableStateOf<String?>(null) }
    var recentApps by remember { mutableStateOf(loadRecentApps(context)) }
    val galleryApps = remember { loadAppCatalog(context) }
    var themePreference by remember { mutableStateOf(ThemePreference.SYSTEM) }
    var highContrast by remember { mutableStateOf(loadHighContrastPreference(context)) }
    val systemDark = isSystemInDarkTheme()
    val activeApp = when (val currentScreen = screen) {
        is Screen.Review -> currentScreen.app
        is Screen.Run -> currentScreen.app
        Screen.Home -> null
    }
    val activeAppId = activeApp?.let { it.manifest.id }
    LaunchedEffect(activeAppId) {
        themePreference = activeApp?.let { themePreferenceForApp(context, it) }
            ?: ThemePreference.SYSTEM
    }
    val effectiveDark = when (val currentScreen = screen) {
        is Screen.Run -> !currentScreen.app.formats.themed || when (themePreference) {
            ThemePreference.SYSTEM -> systemDark
            ThemePreference.LIGHT -> false
            ThemePreference.DARK -> true
        }
        else -> true
    }
    SideEffect {
        val window = context as? androidx.activity.ComponentActivity
        if (window != null) {
            if (effectiveDark) {
                window.enableEdgeToEdge(
                    statusBarStyle = SystemBarStyle.dark(android.graphics.Color.TRANSPARENT),
                    navigationBarStyle = SystemBarStyle.dark(android.graphics.Color.TRANSPARENT),
                )
            } else {
                window.enableEdgeToEdge(
                    statusBarStyle = SystemBarStyle.light(
                        android.graphics.Color.TRANSPARENT,
                        android.graphics.Color.TRANSPARENT,
                    ),
                    navigationBarStyle = SystemBarStyle.light(
                        android.graphics.Color.TRANSPARENT,
                        android.graphics.Color.TRANSPARENT,
                    ),
                )
            }
        }
    }

    fun returnHome() {
        when (val s = screen) {
            is Screen.Review -> s.returnAddress?.let { address = it }
            is Screen.Run -> s.returnAddress?.let { address = it }
            Screen.Home -> {}
        }
        SqliteHost.close()
        HostFilePicker.reset()
        FeedHost.internetGranted = false
        SupportResources.clear()
        screen = Screen.Home
        homeError = null
    }

    BackHandler(enabled = screen !is Screen.Home) {
        val run = screen as? Screen.Run
        if (run != null) {
            fun activeScene() = run.app.root.children
                .firstOrNull { it.kind == LayoutKind.SCENE && (it.showWhen == null || run.runtime.bool(it.showWhen)) }
                ?.text
            val before = activeScene()
            val handled = run.runtime.perform("back")
            if (handled && activeScene() != before) return@BackHandler
        }
        returnHome()
    }

    fun openApproved(
        app: ApxApp,
        source: String,
        choices: Map<String, Boolean>,
        returnAddress: String?,
    ) {
        recentApps = rememberRecentApp(context, recentApps, app, source)
        SupportResources.install(context, app.manifest.id, app.supportImages)
        FeedHost.internetGranted = choices["internet"] == true
        val runtime = ScriptRuntime.fromScript(app.script)
        val storageGranted = choices["storage"] == true
        var initialError: String? = null
        if (storageGranted && app.manifest.id == TODO_APP_ID) {
            try {
                migrateLegacyTodoFile(context, app.manifest.id)
                loadTodo2Store(runtime, todoFile(context, app.manifest.id))
            } catch (e: Exception) {
                initialError = "Could not load saved tasks: ${e.message ?: "Unknown error"}"
            }
        }
        if (storageGranted && app.manifest.modules.any { it.name == "sqlite" }) {
            try {
                SqliteHost.open(context, app.manifest.id)
                if (!runtime.perform("on_open")) throw ApexError("The app has no on_open action")
            } catch (e: Exception) {
                SqliteHost.close()
                initialError = "Could not open SQLite storage: ${e.message ?: "Unknown error"}"
            }
        }
        if (app.manifest.modules.none { it.name == "sqlite" }) {
            try {
                runtime.perform("on_open")
            } catch (e: Exception) {
                initialError = "Could not run app setup: ${e.message ?: "Unknown error"}"
            }
        }
        HostFilePicker.reset()
        screen = Screen.Run(
            app,
            runtime,
            storageGranted,
            choices["files"] == true,
            choices["camera"] == true,
            choices["local_network"] == true,
            choices["webview"] == true,
            returnAddress,
            initialError,
        )
    }

    fun showLoaded(app: ApxApp, source: String, returnAddress: String?) {
        val remembered = rememberedPermissionChoices(context, app)
        if (remembered != null) {
            openApproved(app, source, remembered, returnAddress)
        } else {
            screen = Screen.Review(app, source, returnAddress)
        }
    }

    fun submitAddress() {
        if (loading) return
        val request = try {
            parseAddress(address)
        } catch (e: ApexError) {
            homeError = e.message
            return
        }
        address = request.displayAddress
        homeError = null
        loading = true
        scope.launch {
            try {
                val bytes = fetchApx(request)
                val app = loadApx(bytes, request.fetchUrl)
                loading = false
                showLoaded(app, request.fetchUrl, request.displayAddress)
            } catch (e: Exception) {
                loading = false
                homeError = "Could not open ${request.fetchUrl}.\n${e.message ?: "Unknown error"}"
            }
        }
    }

    suspend fun openLocalUri(uri: Uri) {
        try {
            val bytes = withContext(Dispatchers.IO) {
                context.contentResolver.openInputStream(uri)?.use { it.readBytes() }
                    ?: throw ApexError("Could not read the selected file")
            }
            if (bytes.size > MAX_DOWNLOAD_BYTES) throw ApexError("APX is larger than 8 MiB")
            val app = loadApx(bytes, uri.toString())
            homeError = null
            showLoaded(app, uri.toString(), null)
        } catch (e: Exception) {
            homeError = "Could not open the selected APX.\n${e.message ?: "Unknown error"}"
        }
    }

    val picker = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        if (uri != null) {
            scope.launch { openLocalUri(uri) }
        }
    }

    LaunchedEffect(initialViewUri) {
        val uri = initialViewUri ?: return@LaunchedEffect
        returnHome()
        openLocalUri(uri)
        onViewUriHandled()
    }

    MaterialTheme(
        colorScheme = darkColorScheme(
            primary = Primary,
            onPrimary = Color.White,
            background = Bg,
            onBackground = TextLight,
            surface = Panel,
            onSurface = TextLight,
            surfaceVariant = Panel,
            onSurfaceVariant = Muted,
            outline = Color(0xFF334155),
        )
    ) {
        when (val current = screen) {
            Screen.Home -> HomeScreen(
                address = address,
                onAddressChange = { address = it },
                loading = loading,
                error = homeError,
                onSubmit = ::submitAddress,
                onPickFile = { picker.launch(arrayOf("*/*")) },
                recentApps = recentApps,
                galleryApps = galleryApps,
                onOpenGallery = { entry ->
                    val installed = InstalledAppStore.installedFile(context, entry.appId)
                    if (installed != null) {
                        scope.launch { openLocalUri(Uri.fromFile(installed)) }
                    } else {
                        address = entry.url
                        submitAddress()
                    }
                },
                onOpenRecent = { entry -> scope.launch { openLocalUri(Uri.parse(entry.uri)) } },
                onClearRecents = {
                    clearRecentApps(context, recentApps)
                    recentApps = emptyList()
                },
            )
            is Screen.Review -> AppReviewScreen(
                app = current.app,
                source = current.source,
                onCancel = ::returnHome,
                onOpen = { choices ->
                    rememberPermissionChoices(context, current.app, choices)
                    openApproved(current.app, current.source, choices, current.returnAddress)
                },
            )
            is Screen.Run -> {
                val themed = current.app.formats.themed
                val dark = if (!themed) {
                    true
                } else {
                    when (themePreference) {
                        ThemePreference.SYSTEM -> systemDark
                        ThemePreference.LIGHT -> false
                        ThemePreference.DARK -> true
                    }
                }
                val palette = current.app.formats.palette(
                    if (dark) ThemeMode.DARK else ThemeMode.LIGHT,
                    highContrast,
                )
                if (themed) {
                    MaterialTheme(colorScheme = apexColorScheme(palette)) {
                        RunScreen(
                            run = current,
                            palette = palette,
                            themePreference = themePreference,
                            onThemePreferenceChange = {
                                themePreference = it
                                saveThemePreference(
                                    context,
                                    current.app.manifest.id,
                                    it,
                                    current.app.manifest.themeHint != null,
                                )
                            },
                            highContrast = highContrast,
                            onHighContrastChange = {
                                highContrast = it
                                saveHighContrastPreference(context, it)
                            },
                        )
                    }
                } else {
                    RunScreen(
                        run = current,
                        palette = current.app.formats.palette(ThemeMode.DARK),
                        themePreference = themePreference,
                        onThemePreferenceChange = {},
                        highContrast = false,
                        onHighContrastChange = {},
                    )
                }
            }
        }
    }
}

private fun todoFile(context: android.content.Context, id: String): File =
    File(context.filesDir, "app-data/$id/tasks.json")

private fun migrateLegacyTodoFile(context: android.content.Context, appId: String) {
    if (appId != TODO_APP_ID) return
    val target = todoFile(context, appId)
    if (target.exists()) return
    val legacy = todoFile(context, "net.kuyawa.todo2")
    if (!legacy.isFile) return
    target.parentFile?.mkdirs()
    legacy.copyTo(target, overwrite = false)
}

@Composable
private fun HomeScreen(
    address: String,
    onAddressChange: (String) -> Unit,
    loading: Boolean,
    error: String?,
    onSubmit: () -> Unit,
    onPickFile: () -> Unit,
    recentApps: List<RecentApp>,
    galleryApps: List<CatalogApp>,
    onOpenGallery: (CatalogApp) -> Unit,
    onOpenRecent: (RecentApp) -> Unit,
    onClearRecents: () -> Unit,
) {
    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(Bg)
            .safeDrawingPadding()
            .imePadding()
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .widthIn(max = 560.dp)
                .align(Alignment.TopCenter)
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 22.dp, vertical = 30.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Text("AppBrowser", color = TextLight, fontSize = 38.sp, fontWeight = FontWeight.SemiBold)
            Spacer(Modifier.heightIn(min = 4.dp))
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                OutlinedTextField(
                    value = address,
                    onValueChange = onAddressChange,
                    modifier = Modifier.weight(1f),
                    singleLine = true,
                    enabled = !loading,
                    placeholder = { Text("kuyawa.net/apex/todo", color = Muted) },
                    keyboardOptions = KeyboardOptions(imeAction = ImeAction.Go),
                    keyboardActions = KeyboardActions(onGo = { if (!loading) onSubmit() }),
                    colors = fieldColors(ThemePalette(ThemeMode.DARK, emptyMap(), false)),
                )
                Button(
                    onClick = onSubmit,
                    enabled = !loading,
                    modifier = Modifier.heightIn(min = 54.dp),
                    contentPadding = PaddingValues(horizontal = 18.dp, vertical = 12.dp),
                ) { Text("Go", fontSize = 17.sp) }
            }
            Text(
                "APP GALLERY",
                color = Muted,
                fontSize = 12.sp,
                fontWeight = FontWeight.SemiBold,
                modifier = Modifier.fillMaxWidth(),
            )
            galleryApps.chunked(3).forEach { rowApps ->
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    rowApps.forEach { entry ->
                        GalleryAppTile(
                            entry = entry,
                            onOpen = { onOpenGallery(entry) },
                            modifier = Modifier.weight(1f),
                        )
                    }
                    repeat(3 - rowApps.size) { Spacer(Modifier.weight(1f)) }
                }
            }
            Text(
                "Tap an app to load it from kuyawa.net. Install from App Review to keep it.",
                color = Muted,
                fontSize = 12.sp,
                textAlign = TextAlign.Center,
            )
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    "RECENT APPS",
                    color = Muted,
                    fontSize = 12.sp,
                    fontWeight = FontWeight.SemiBold,
                    modifier = Modifier.weight(1f),
                )
                if (recentApps.isNotEmpty()) {
                    TextButton(onClick = onClearRecents) {
                        Text("Clear", color = Accent, fontSize = 12.sp)
                    }
                }
            }
            if (recentApps.isEmpty()) {
                Text(
                    "Apps you open appear here for one-tap access.",
                    color = Muted,
                    fontSize = 13.sp,
                )
            } else {
                recentApps.chunked(3).forEach { rowApps ->
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        rowApps.forEach { entry ->
                            RecentAppTile(
                                entry = entry,
                                onOpen = { onOpenRecent(entry) },
                                modifier = Modifier.weight(1f),
                            )
                        }
                        repeat(3 - rowApps.size) { Spacer(Modifier.weight(1f)) }
                    }
                }
            }
            if (loading) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    CircularProgressIndicator(modifier = Modifier.size(20.dp), strokeWidth = 2.dp)
                    Text("Fetching package...", color = TextLight, fontSize = 15.sp)
                }
            }
            if (error != null) {
                Surface(
                    color = Color(0xFF3B1F2A),
                    shape = RoundedCornerShape(10.dp),
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text(
                        error,
                        color = ErrorColor,
                        fontSize = 14.sp,
                        modifier = Modifier.padding(14.dp),
                    )
                }
            }
            TextButton(onClick = onPickFile, enabled = !loading) {
                Text("Open a local .apx file", color = Accent)
            }
            Text("APEX prototype · v${BuildConfig.VERSION_NAME}", color = Muted, fontSize = 12.sp)
        }
    }
}

@Composable
private fun GalleryAppTile(
    entry: CatalogApp,
    onOpen: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val context = LocalContext.current
    val icon = remember(entry.slug) {
        try {
            context.assets.open(entry.icon).use { stream ->
                BitmapFactory.decodeStream(stream)?.asImageBitmap()
            }
        } catch (_: Exception) {
            null
        }
    }
    Column(
        modifier = modifier
            .clip(RoundedCornerShape(14.dp))
            .clickable(role = Role.Button, onClick = onOpen)
            .padding(horizontal = 4.dp, vertical = 6.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        Box(
            modifier = Modifier
                .size(68.dp)
                .clip(RoundedCornerShape(17.dp))
                .background(Panel),
            contentAlignment = Alignment.Center,
        ) {
            if (icon != null) {
                Image(
                    bitmap = icon,
                    contentDescription = null,
                    modifier = Modifier.fillMaxSize(),
                )
            } else {
                Text(
                    entry.name.take(1).uppercase(),
                    color = Accent,
                    fontSize = 28.sp,
                    fontWeight = FontWeight.SemiBold,
                )
            }
        }
        Text(
            entry.name,
            color = TextLight,
            fontSize = 12.sp,
            textAlign = TextAlign.Center,
            maxLines = 2,
        )
        Text("v${entry.version}", color = Muted, fontSize = 10.sp)
    }
}

@Composable
private fun RecentAppTile(
    entry: RecentApp,
    onOpen: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val icon = remember(entry.iconFile) {
        entry.iconFile
            ?.let(::File)
            ?.takeIf { it.isFile }
            ?.let { BitmapFactory.decodeFile(it.absolutePath)?.asImageBitmap() }
    }
    Column(
        modifier = modifier
            .clip(RoundedCornerShape(14.dp))
            .clickable(role = Role.Button, onClick = onOpen)
            .padding(horizontal = 4.dp, vertical = 6.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        Box(
            modifier = Modifier
                .size(68.dp)
                .clip(RoundedCornerShape(17.dp))
                .background(Panel),
            contentAlignment = Alignment.Center,
        ) {
            if (icon != null) {
                Image(
                    bitmap = icon,
                    contentDescription = null,
                    modifier = Modifier.fillMaxSize(),
                )
            } else {
                Text(
                    entry.name.take(1).uppercase(),
                    color = Accent,
                    fontSize = 28.sp,
                    fontWeight = FontWeight.SemiBold,
                )
            }
        }
        Text(
            entry.name,
            color = TextLight,
            fontSize = 12.sp,
            textAlign = TextAlign.Center,
            maxLines = 2,
        )
        Text("v${entry.version}", color = Muted, fontSize = 10.sp)
    }
}

@Composable
private fun fieldColors(palette: ThemePalette, invalid: Boolean = false, warning: Boolean = false) = OutlinedTextFieldDefaults.colors(
    focusedTextColor = palette.orLegacy("text", TextLight),
    unfocusedTextColor = palette.orLegacy("text", TextLight),
    disabledTextColor = palette.orLegacy("disabled-text", TextLight),
    cursorColor = palette.orLegacy("accent", Accent),
    focusedContainerColor = if (warning) palette.color("warning-subtle") else palette.orLegacy("surface", Panel),
    unfocusedContainerColor = if (warning) palette.color("warning-subtle") else palette.orLegacy("surface", Panel),
    disabledContainerColor = palette.orLegacy("disabled-surface", Panel),
    focusedBorderColor = if (warning) palette.color("warning") else palette.orLegacy("focus-ring", Accent),
    unfocusedBorderColor = if (warning) palette.color("warning") else palette.orLegacy("border-strong", Color(0xFF334155)),
    disabledBorderColor = palette.orLegacy("border", Color(0xFF334155)),
    focusedPlaceholderColor = palette.orLegacy("text-muted", Muted),
    unfocusedPlaceholderColor = palette.orLegacy("text-muted", Muted),
    disabledPlaceholderColor = palette.orLegacy("disabled-text", Muted),
    errorTextColor = palette.orLegacy("text", TextLight),
    errorCursorColor = palette.orLegacy("accent", Accent),
    errorPlaceholderColor = palette.orLegacy("text-muted", Muted),
    errorContainerColor = if (invalid) palette.color("danger-subtle") else palette.orLegacy("surface", Panel),
    errorBorderColor = if (invalid) palette.color("danger") else palette.orLegacy("danger", Accent),
)

@Composable
private fun AppReviewScreen(
    app: ApxApp,
    source: String,
    onCancel: () -> Unit,
    onOpen: (Map<String, Boolean>) -> Unit,
) {
    val choices = remember(app) {
        mutableStateMapOf<String, Boolean>().apply {
            for (permission in app.manifest.permissions) put(permission, permission == "storage" || permission == "files")
        }
    }
    val icon = remember(app.iconPng) { app.iconPng?.let(::decodeIcon) }
    val context = LocalContext.current
    var installed by remember(app) {
        mutableStateOf(InstalledAppStore.installedFile(context, app.manifest.id) != null)
    }
    var installMessage by remember(app) { mutableStateOf<String?>(null) }
    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(Bg)
            .safeDrawingPadding()
            .imePadding()
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .widthIn(max = 680.dp)
                .align(Alignment.TopCenter)
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 20.dp, vertical = 18.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                if (icon != null) {
                    Image(
                        bitmap = icon,
                        contentDescription = "${app.manifest.name} icon",
                        modifier = Modifier
                            .size(64.dp)
                            .clip(RoundedCornerShape(14.dp)),
                    )
                    Spacer(Modifier.width(12.dp))
                }
                Column(modifier = Modifier.weight(1f)) {
                    Text("APP REVIEW", color = Accent, fontSize = 12.sp)
                    Text(app.manifest.name, color = TextLight, fontSize = 30.sp, fontWeight = FontWeight.SemiBold)
                    Text(
                        "${app.manifest.id}  ·  v${app.manifest.version}",
                        color = Muted,
                        fontSize = 13.sp,
                        fontFamily = FontFamily.Monospace,
                    )
                }
            }
            Surface(color = Panel, shape = RoundedCornerShape(12.dp)) {
                Column(Modifier.fillMaxWidth().padding(14.dp)) {
                    Text("SOURCE", color = Accent, fontSize = 11.sp)
                    Spacer(Modifier.heightIn(min = 2.dp))
                    Text(source, color = TextLight, fontSize = 14.sp)
                }
            }
            if (app.manifest.permissions.isEmpty()) {
                Surface(color = SafeBg, shape = RoundedCornerShape(14.dp)) {
                    Column(Modifier.fillMaxWidth().padding(16.dp)) {
                        Text("No permissions requested", color = Safe, fontSize = 21.sp)
                        Spacer(Modifier.heightIn(min = 3.dp))
                        Text("This app runs inside the default sandbox.", color = Muted, fontSize = 14.sp)
                    }
                }
            } else {
                Text(
                    "${app.manifest.permissions.size} permission requested",
                    color = TextLight,
                    fontSize = 18.sp,
                )
                for (id in app.manifest.permissions) {
                    val enabled = choices[id] == true
                    val moderateRisk = id == "internet" || id == "webview"
                    val badgeColor = if (moderateRisk) Color(0xFFFDBA74) else Basic
                    val badgeBackground = if (moderateRisk) Color(0xFF402A16) else BasicBg
                    Surface(color = Panel, shape = RoundedCornerShape(14.dp)) {
                        Column(Modifier.fillMaxWidth().padding(14.dp)) {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Box(
                                    Modifier
                                        .clip(RoundedCornerShape(6.dp))
                                        .background(badgeBackground)
                                        .padding(horizontal = 8.dp, vertical = 3.dp)
                                ) { Text(if (moderateRisk) "MODERATE" else "BASIC", color = badgeColor, fontSize = 11.sp) }
                                Spacer(Modifier.width(8.dp))
                                Text(
                                    when (id) {
                                        "files" -> "Files you choose"
                                        "camera" -> "Camera while in use"
                                        "local_network" -> "Local network"
                                        "internet" -> "Internet access"
                                        "webview" -> "In-app web pages"
                                        else -> "App storage"
                                    },
                                    color = TextLight,
                                    fontSize = 20.sp,
                                    modifier = Modifier.weight(1f),
                                )
                                Switch(
                                    checked = enabled,
                                    onCheckedChange = { choices[id] = it },
                                )
                            }
                            Text(
                                when (id) {
                                    "files" -> "Read only files you pick with the system file picker. No folder or photo library access."
                                    "camera" -> "Use the camera only while this app is open. No microphone or photo library access."
                                    "local_network" -> "Send and receive messages with other APEX apps on this Wi-Fi. No internet access."
                                    "internet" -> "Fetch public feeds and other HTTPS content when this app asks. No access to files or local-network devices."
                                    "webview" -> "Render web pages inside this app. Pages cannot call APEX actions or access app data."
                                    else -> "Read and write its own app data."
                                },
                                color = Muted,
                                fontSize = 14.sp,
                            )
                        }
                    }
                }
                Text(
                    "Only the permissions switched on here are granted for this run.",
                    color = Muted,
                    fontSize = 13.sp,
                )
            }
            if (installMessage != null) {
                Text(installMessage ?: "", color = Safe, fontSize = 14.sp)
            }
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                OutlinedButton(
                    onClick = onCancel,
                    modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                    contentPadding = PaddingValues(horizontal = 8.dp, vertical = 8.dp),
                ) { Text("Cancel", fontSize = 16.sp, maxLines = 1) }
                OutlinedButton(
                    onClick = {
                        try {
                            InstalledAppStore.install(context, app)
                            installed = true
                            installMessage = "Installed locally. Future gallery taps open this copy."
                        } catch (e: Exception) {
                            installMessage = "Install failed: ${e.message ?: "Unknown error"}"
                        }
                    },
                    enabled = !installed,
                    modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                    contentPadding = PaddingValues(horizontal = 8.dp, vertical = 8.dp),
                ) { Text(if (installed) "Installed" else "Install", fontSize = 16.sp, maxLines = 1) }
                Button(
                    onClick = { onOpen(app.manifest.permissions.associateWith { choices[it] == true }) },
                    modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                    contentPadding = PaddingValues(horizontal = 8.dp, vertical = 8.dp),
                ) { Text("Open app", fontSize = 16.sp, maxLines = 1) }
            }
        }
    }
}

@Composable
private fun RunScreen(
    run: Screen.Run,
    palette: ThemePalette,
    themePreference: ThemePreference,
    onThemePreferenceChange: (ThemePreference) -> Unit,
    highContrast: Boolean,
    onHighContrastChange: (Boolean) -> Unit,
) {
    val context = LocalContext.current
    var error by remember(run) { mutableStateOf(run.initialError) }
    val file = remember(run.app.manifest.id) { todoFile(context, run.app.manifest.id) }
    fun afterChange() {
        if (run.storageGranted && run.app.manifest.id == TODO_APP_ID) {
            try {
                saveTodo2Store(run.runtime, file)
            } catch (e: Exception) {
                error = "Could not save tasks: ${e.message ?: "Unknown error"}"
            }
        }
    }
    CompositionLocalProvider(
        LocalApexTheme provides palette,
        LocalCameraGranted provides run.cameraGranted,
        LocalNetworkGranted provides run.localNetworkGranted,
        LocalWebviewGranted provides run.webviewGranted,
        LocalAppearanceControls provides AppearanceControls(
            themePreference,
            highContrast,
            onThemePreferenceChange,
            onHighContrastChange,
        ),
    ) {
        AppSurface(
            app = run.app,
            runtime = run.runtime,
            filesGranted = run.filesGranted,
            onChanged = ::afterChange,
            onError = { error = it },
            themePreference = themePreference,
            onThemePreferenceChange = onThemePreferenceChange,
            highContrast = highContrast,
            onHighContrastChange = onHighContrastChange,
        )
        if (error != null) {
            AlertDialog(
                onDismissRequest = { error = null },
                title = { Text("APEX") },
                text = { Text(error ?: "") },
                confirmButton = {
                    TextButton(onClick = { error = null }) { Text("OK") }
                },
            )
        }
    }
}

private fun decodeIcon(bytes: ByteArray): ImageBitmap? =
    BitmapFactory.decodeByteArray(bytes, 0, bytes.size)?.asImageBitmap()

@Composable
private fun AppSurface(
    app: ApxApp,
    runtime: ScriptRuntime,
    filesGranted: Boolean,
    onChanged: () -> Unit,
    onError: (String) -> Unit,
    themePreference: ThemePreference,
    onThemePreferenceChange: (ThemePreference) -> Unit,
    highContrast: Boolean,
    onHighContrastChange: (Boolean) -> Unit,
) {
    val context = LocalContext.current
    HostUrlOpener.context = context.applicationContext
    val palette = LocalApexTheme.current
    val imagePicker = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        if (uri != null) {
            try {
                val originalName = context.contentResolver.query(
                    uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null
                )?.use { c -> if (c.moveToFirst()) c.getString(0) else null }
                    ?: uri.lastPathSegment ?: "gallery-image.png"
                val safeName = originalName.substringAfterLast('/').substringAfterLast('\\')
                    .takeIf { it.isNotBlank() && it != "." && it != ".." } ?: "gallery-image.png"
                val cacheDir = File(context.cacheDir, "gallery-picked").apply { mkdirs() }
                val file = File(cacheDir, safeName)
                context.contentResolver.openInputStream(uri)?.use { input ->
                    file.outputStream().use { output -> input.copyTo(output) }
                } ?: throw ApexError("Could not read the selected image")
                HostFilePicker.pickedPath = file.absolutePath
                HostFilePicker.originalName = originalName
                if (!runtime.perform("image_picked")) throw ApexError("The app has no image_picked action")
                onChanged()
            } catch (e: Exception) {
                onError("Could not pick image: ${e.message ?: "Unknown error"}")
            }
        }
    }
    LaunchedEffect(HostFilePicker.request) {
        if (HostFilePicker.request > 0L) {
            if (filesGranted) imagePicker.launch(arrayOf("image/*"))
            else onError("Files permission not granted")
        }
    }
    val rootBg = app.root.format?.let { app.formats[it] }?.backgroundColor(palette)
        ?: if (app.formats.themed) palette.color("background") else AppBg
    val childScenes = app.root.children.filter { it.kind == LayoutKind.SCENE }
    val activeScene = childScenes.firstOrNull { it.showWhen == null || runtime.bool(it.showWhen) }
    val activeChildren = if (childScenes.isNotEmpty()) {
        activeScene?.children ?: emptyList()
    } else {
        app.root.children
    }
    val sceneKey = activeScene?.text ?: "root"
    val hasScreen = activeChildren.any { it.kind == LayoutKind.SCREEN }
    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(rootBg)
            .safeDrawingPadding()
            .imePadding()
    ) {
        if (app.formats.themed && !hasLayoutKind(app.root, LayoutKind.APPEARANCE)) {
            AppearanceBar(
                palette,
                themePreference,
                onThemePreferenceChange,
                highContrast,
                onHighContrastChange,
            )
        }
        Box(modifier = Modifier.fillMaxWidth().weight(1f)) {
            key(sceneKey) {
                if (activeChildren.any { it.kind == LayoutKind.CANVAS }) {
                    activeChildren.forEach { child ->
                        RenderNode(child, app, runtime, onChanged, onError, palette)
                    }
                } else if (hasScreen) {
                    val fillScreen = activeChildren.firstOrNull {
                        it.kind == LayoutKind.SCREEN && it.fill
                    }
                    if (fillScreen != null) {
                        FillScreenNode(fillScreen, app, runtime, onChanged, onError, palette)
                    } else {
                        Column(
                            modifier = Modifier
                                .fillMaxSize()
                                .verticalScroll(rememberScrollState()),
                        ) {
                            activeChildren.forEach { child ->
                                RenderNode(child, app, runtime, onChanged, onError, palette)
                            }
                        }
                    }
                } else {
                    Box(
                        modifier = Modifier.fillMaxSize().padding(24.dp),
                        contentAlignment = Alignment.Center,
                    ) {
                        Column(
                            horizontalAlignment = Alignment.CenterHorizontally,
                            verticalArrangement = Arrangement.spacedBy(18.dp),
                        ) {
                            activeChildren.forEach { child ->
                                RenderNode(child, app, runtime, onChanged, onError, palette)
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun AppearanceBar(
    palette: ThemePalette,
    current: ThemePreference,
    onChange: (ThemePreference) -> Unit,
    highContrast: Boolean,
    onHighContrastChange: (Boolean) -> Unit,
) {
    Column(Modifier.fillMaxWidth().background(palette.color("surface"))) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                "THEME",
                color = palette.color("text-muted"),
                fontSize = 12.sp,
                modifier = Modifier.weight(1f),
            )
            for (option in ThemePreference.entries) {
                val selected = option == current
                Box(
                    modifier = Modifier
                        .padding(horizontal = 2.dp)
                        .clip(RoundedCornerShape(ControlCornerRadius))
                        .background(
                            if (selected) palette.color("accent-subtle") else Color.Transparent
                        )
                        .clickable(role = Role.RadioButton) { onChange(option) }
                        .heightIn(min = 44.dp)
                        .widthIn(min = 68.dp)
                        .padding(horizontal = 8.dp, vertical = 8.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        option.label,
                        color = if (selected) palette.color("accent-text") else palette.color("text-muted"),
                        fontSize = 13.sp,
                        fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal,
                    )
                }
            }
        }
        Row(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                "CONTRAST",
                color = palette.color("text-muted"),
                fontSize = 12.sp,
                modifier = Modifier.weight(1f),
            )
            Text(
                "High contrast",
                color = if (highContrast) palette.color("accent-text") else palette.color("text-muted"),
                fontSize = 13.sp,
            )
            Spacer(Modifier.width(8.dp))
            Switch(
                checked = highContrast,
                onCheckedChange = onHighContrastChange,
            )
        }
        HorizontalDivider(color = palette.color("border"))
    }
}

private fun runAction(
    runtime: ScriptRuntime,
    name: String,
    onChanged: () -> Unit,
    onError: (String) -> Unit,
) {
    try {
        if (!runtime.perform(name)) throw ApexError("Unknown action '$name'")
        onChanged()
    } catch (e: Exception) {
        onError(e.message ?: "Action failed")
    }
}

@Composable
private fun RenderNode(
    node: LayoutNode,
    app: ApxApp,
    runtime: ScriptRuntime,
    onChanged: () -> Unit,
    onError: (String) -> Unit,
    palette: ThemePalette,
    modifier: Modifier = Modifier,
) {
    val fmt = node.format?.let { app.formats[it] }
    when (node.kind) {
        LayoutKind.SCENE -> Column(modifier) {
            node.children.forEach { RenderNode(it, app, runtime, onChanged, onError, palette) }
        }
        LayoutKind.CENTER -> Box(modifier.fillMaxWidth(), contentAlignment = Alignment.Center) {
            Column(
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(18.dp),
            ) {
                node.children.forEach { RenderNode(it, app, runtime, onChanged, onError, palette) }
            }
        }
        LayoutKind.SCREEN -> Column(
            modifier = modifier.fillMaxWidth().padding(
                horizontal = 16.dp,
                vertical = if (palette.themed) 14.dp else 10.dp,
            ),
            verticalArrangement = Arrangement.spacedBy(if (palette.themed) 16.dp else 12.dp),
        ) {
            node.children.filter { it.kind == LayoutKind.HEADER }.forEach {
                RenderNode(it, app, runtime, onChanged, onError, palette)
            }
            node.children.filter { it.kind != LayoutKind.HEADER && it.kind != LayoutKind.FOOTER }.forEach {
                RenderNode(it, app, runtime, onChanged, onError, palette)
            }
            node.children.filter { it.kind == LayoutKind.FOOTER }.forEach {
                RenderNode(it, app, runtime, onChanged, onError, palette)
            }
        }
        LayoutKind.HEADER -> Column(
            modifier = modifier.fillMaxWidth(),
            verticalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            node.children.forEach { RenderNode(it, app, runtime, onChanged, onError, palette) }
        }
        LayoutKind.FOOTER -> {
            val footerBg = fmt.backgroundColor(palette)
            Column(
                modifier = modifier
                    .fillMaxWidth()
                    .then(if (footerBg != null) Modifier.background(footerBg, RoundedCornerShape(12.dp)) else Modifier)
                    .padding(10.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                node.children.forEach { RenderNode(it, app, runtime, onChanged, onError, palette) }
            }
        }
        LayoutKind.SIDES -> BoxWithConstraints(modifier.fillMaxWidth()) {
            val wide = maxWidth >= 600.dp || node.nowrap
            if (wide) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(16.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    node.children.forEachIndexed { index, child ->
                        val childModifier = if (index == 0) Modifier.weight(1f) else Modifier
                        Box(childModifier) { RenderNode(child, app, runtime, onChanged, onError, palette) }
                    }
                }
            } else {
                Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    node.children.forEach { RenderNode(it, app, runtime, onChanged, onError, palette) }
                }
            }
        }
        LayoutKind.STACK -> Column(
            modifier = modifier.fillMaxWidth(),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(if (palette.themed) 16.dp else 18.dp),
        ) {
            node.children.forEach { RenderNode(it, app, runtime, onChanged, onError, palette) }
        }
        LayoutKind.ROW -> BoxWithConstraints(modifier.fillMaxWidth()) {
            val wide = maxWidth >= 600.dp || node.nowrap
            val hasFill = node.children.any { it.fill }
            if (wide) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = if (hasFill) {
                        Arrangement.spacedBy(8.dp)
                    } else {
                        Arrangement.spacedBy(8.dp, Alignment.CenterHorizontally)
                    },
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    node.children.forEach { child ->
                        val childModifier = if (child.fill) Modifier.weight(1f) else Modifier
                        RenderNode(child, app, runtime, onChanged, onError, palette, childModifier)
                    }
                }
            } else {
                Column(
                    modifier = Modifier.fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                    horizontalAlignment = if (hasFill) {
                        Alignment.Start
                    } else {
                        Alignment.CenterHorizontally
                    },
                ) {
                    node.children.forEach { child ->
                        val childModifier = if (child.fill) Modifier.fillMaxWidth() else Modifier
                        RenderNode(child, app, runtime, onChanged, onError, palette, childModifier)
                    }
                }
            }
        }
        LayoutKind.LABEL -> {
            val value = node.bind?.let { runtime.state[it]?.displayText() } ?: node.text.orEmpty()
            if (value.isNotEmpty()) {
                val labelColor = fmt.textColor(palette)
                Text(
                    value,
                    modifier = modifier,
                    color = labelColor,
                    fontSize = fmt.fontSize(palette).sp,
                    fontWeight = fmt.fontWeight(),
                )
            }
        }
        LayoutKind.IMAGE -> ImageNode(node, runtime, fmt, modifier)
        LayoutKind.THUMBNAILS -> ThumbnailsNode(node, runtime, onChanged, onError, fmt, modifier)
        LayoutKind.BUTTON -> {
            val label = node.bind?.let(runtime::text) ?: node.text.orEmpty()
            val isEnabled = node.enabled?.let {
                (runtime.state[it] as? Value.BoolValue)?.value ?: true
            } ?: true
            val onClick: () -> Unit = {
                node.action?.let { runAction(runtime, it, onChanged, onError) }
            }
            if (palette.themed) {
                ThemedButton(node, label, isEnabled, palette, fmt, modifier, onClick)
            } else {
                Button(
                    onClick = onClick,
                    enabled = isEnabled,
                    modifier = modifier.then(
                        if (node.square) {
                            if (node.fill) Modifier.heightIn(min = 48.dp).aspectRatio(1f)
                            else Modifier.size(48.dp)
                        } else {
                            Modifier.heightIn(min = 48.dp)
                        }
                    ),
                    shape = if (node.square) RoundedCornerShape(18.dp) else ButtonDefaults.shape,
                    colors = ButtonDefaults.buttonColors(
                        containerColor = fmt.backgroundColor(palette) ?: Color(0xFF1E293B),
                        contentColor = fmt.textColor(palette),
                        disabledContainerColor = (fmt.backgroundColor(palette) ?: Color(0xFF1E293B)).copy(alpha = 0.25f),
                        disabledContentColor = fmt.textColor(palette).copy(alpha = 0.45f),
                    ),
                    contentPadding = PaddingValues(horizontal = 16.dp, vertical = 10.dp),
                ) {
                    Text(label, fontSize = fmt.fontSize(palette).sp)
                }
            }
        }
        LayoutKind.TEXTFIELD -> {
            val binding = node.bind
            val isEnabled = node.enabled?.let {
                (runtime.state[it] as? Value.BoolValue)?.value ?: true
            } ?: true
            val isInvalid = palette.themed && isEnabled && (node.invalid?.let {
                (runtime.state[it] as? Value.BoolValue)?.value ?: false
            } ?: false)
            val isWarning = palette.themed && isEnabled && !isInvalid && (node.warning?.let {
                (runtime.state[it] as? Value.BoolValue)?.value ?: false
            } ?: false)
            val helperText = node.helper?.let(runtime::text).orEmpty()
            val helperColor = when {
                !palette.themed -> fmt.textColor(palette)
                !isEnabled -> palette.color("disabled-text")
                isInvalid -> palette.color("danger")
                isWarning -> palette.color("warning")
                else -> palette.color("text-muted")
            }
            val placeholderColor = palette.orLegacy("text-muted", Muted)
            OutlinedTextField(
                value = binding?.let(runtime::text).orEmpty(),
                onValueChange = { if (binding != null) runtime.setText(binding, it) },
                enabled = isEnabled,
                isError = isInvalid,
                modifier = modifier.fillMaxWidth(),
                singleLine = true,
                placeholder = { Text(node.placeholder.orEmpty(), color = placeholderColor) },
                supportingText = if (helperText.isNotEmpty()) {
                    { Text(helperText, color = helperColor, fontSize = 12.sp) }
                } else {
                    null
                },
                textStyle = TextStyle(
                    color = if (palette.themed && !isEnabled) palette.color("disabled-text") else fmt.textColor(palette),
                    fontSize = fmt.fontSize(palette).sp,
                    fontWeight = fmt.fontWeight(),
                ),
                shape = RoundedCornerShape(if (palette.themed) fmt?.radius?.dp ?: ControlCornerRadius else 10.dp),
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                keyboardActions = KeyboardActions(onDone = {
                    node.submit?.let { runAction(runtime, it, onChanged, onError) }
                }),
                colors = fieldColors(palette, isInvalid, isWarning),
            )
        }
        LayoutKind.CAMERA -> CameraNode(node, runtime, onChanged, onError, fmt, modifier)
        LayoutKind.LAN -> LanNode(node, runtime, onChanged, onError, modifier)
        LayoutKind.CHAT -> ChatNode(node, runtime, fmt, modifier)
        LayoutKind.APPEARANCE -> InlineAppearanceControls(modifier)
        LayoutKind.CANVAS -> CanvasNode(node, runtime, onChanged, onError, modifier)
        LayoutKind.WEBVIEW -> WebViewNode(node, runtime, modifier)
        LayoutKind.LIST -> ListNode(node, runtime, onChanged, onError, fmt, modifier)
        LayoutKind.CHECKLIST -> ChecklistNode(node, runtime, onChanged, onError, fmt, modifier)
        LayoutKind.TABLE -> TableNode(node, app, runtime, onChanged, onError, fmt, modifier)
        LayoutKind.DATATABLE -> DataTableNode(node, runtime, onChanged, onError, fmt, modifier)
    }
}

private fun themedButtonColors(
    palette: ThemePalette,
    role: ControlRole,
    enabled: Boolean,
    hovered: Boolean,
    pressed: Boolean,
): Triple<Color, Color, Color> {
    if (!enabled) {
        val surface = palette.color("disabled-surface")
        return Triple(surface, surface, palette.color("disabled-text"))
    }
    return when (role) {
        ControlRole.PRIMARY -> {
            val fill = when {
                pressed -> palette.color("accent-pressed")
                hovered -> palette.color("accent-hover")
                else -> palette.color("accent")
            }
            Triple(fill, fill, palette.color("on-accent"))
        }
        ControlRole.SECONDARY -> {
            val fill = when {
                pressed -> palette.color("selection")
                hovered -> palette.color("surface-muted")
                else -> palette.color("surface")
            }
            Triple(fill, palette.color("border-strong"), palette.color("text"))
        }
        ControlRole.QUIET -> {
            val fill = when {
                pressed -> palette.color("selection")
                hovered -> palette.color("accent-subtle")
                else -> Color.Transparent
            }
            Triple(fill, Color.Transparent, palette.color("accent-text"))
        }
        ControlRole.DESTRUCTIVE -> {
            val fill = when {
                pressed -> palette.color("danger-pressed")
                hovered -> palette.color("danger-hover")
                else -> palette.color("danger-solid")
            }
            Triple(fill, fill, palette.color("on-danger"))
        }
    }
}

@Composable
private fun ThemedButton(
    node: LayoutNode,
    label: String,
    enabled: Boolean,
    palette: ThemePalette,
    fmt: FormatDef?,
    modifier: Modifier,
    onClick: () -> Unit,
) {
    val role = fmt?.role ?: ControlRole.SECONDARY
    val compact = fmt?.density == ControlDensity.COMPACT
    val minHeight = if (compact) 36.dp else 48.dp
    val interaction = remember { MutableInteractionSource() }
    val hovered by interaction.collectIsHoveredAsState()
    val pressed by interaction.collectIsPressedAsState()
    val focused by interaction.collectIsFocusedAsState()
    val (fill, border, content) = themedButtonColors(palette, role, enabled, hovered, pressed)
    val shape = RoundedCornerShape(fmt?.radius?.dp ?: ControlCornerRadius)
    val sizing = if (node.square) {
        if (node.fill) Modifier.heightIn(min = minHeight).aspectRatio(1f)
        else Modifier.size(minHeight)
    } else {
        Modifier.heightIn(min = minHeight)
    }
    Box(
        modifier = modifier
            .then(sizing)
            .clip(shape)
            .background(fill)
            .border(
                width = if (enabled && focused) 2.dp else 1.dp,
                color = if (enabled && focused) palette.color("focus-ring") else border,
                shape = shape,
            )
            .clickable(
                interactionSource = interaction,
                indication = null,
                enabled = enabled,
                role = Role.Button,
                onClick = onClick,
            )
            .padding(horizontal = if (compact) 12.dp else 16.dp, vertical = if (compact) 4.dp else 10.dp),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            label,
            color = content,
            fontSize = fmt.fontSize(palette).sp,
            fontWeight = fmt.fontWeight(),
        )
    }
}

@Composable
private fun ListNode(
    node: LayoutNode,
    runtime: ScriptRuntime,
    onChanged: () -> Unit,
    onError: (String) -> Unit,
    fmt: FormatDef?,
    modifier: Modifier,
) {
    val items = ((node.bind?.let { runtime.state[it] } as? Value.ListValue)?.items ?: emptyList())
        .mapNotNull { (it as? Value.TextValue)?.value }
    val disabled = disabledRowMask(node, runtime)
    val selected = node.select?.let { runtime.int(it) } ?: -1L
    val palette = LocalApexTheme.current
    val textColor = fmt.textColor(palette)
    val textSize = fmt.fontSize(palette).sp

    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(4.dp)) {
        if (items.isEmpty()) {
            Text(
                node.empty ?: "No tasks yet.",
                color = if (palette.themed) palette.color("text-muted") else textColor.copy(alpha = 0.6f),
                fontSize = maxOf(fmt.fontSize(palette) - 4f, 12f).sp,
            )
        } else {
            items.forEachIndexed { index, item ->
                val isSelected = selected == index.toLong()
                val isDisabled = disabled.getOrElse(index) { false }
                Surface(
                    color = if (isDisabled) {
                        palette.orLegacy("disabled-surface", Color(0xFF0B1827))
                    } else if (isSelected) {
                        palette.orLegacy("selection", Color(0xFF163549))
                    } else {
                        palette.orLegacy("surface", Color(0xFF102135))
                    },
                    shape = RoundedCornerShape(if (palette.themed) ControlCornerRadius else 8.dp),
                    modifier = Modifier
                        .fillMaxWidth()
                        .then(if (palette.themed) Modifier.heightIn(min = 48.dp) else Modifier)
                        .border(1.dp, rowBorderColor(isSelected && !isDisabled, palette), RoundedCornerShape(if (palette.themed) ControlCornerRadius else 8.dp))
                        .clickable(enabled = !isDisabled) {
                            try {
                                node.select?.let { runtime.setInt(it, index.toLong()) }
                                onChanged()
                            } catch (e: Exception) {
                                onError(e.message ?: "Action failed")
                            }
                        },
                ) {
                    Text(
                        item,
                        color = if (isDisabled) palette.orLegacy("disabled-text", textColor.copy(alpha = 0.45f))
                            else if (palette.themed && isSelected) palette.color("selection-text") else textColor,
                        fontSize = textSize,
                        fontWeight = fmt.fontWeight(),
                        modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 9.dp),
                    )
                }
            }
        }
    }
}

@Composable
private fun ChecklistNode(
    node: LayoutNode,
    runtime: ScriptRuntime,
    onChanged: () -> Unit,
    onError: (String) -> Unit,
    fmt: FormatDef?,
    modifier: Modifier,
) {
    val items = ((node.bind?.let { runtime.state[it] } as? Value.ListValue)?.items ?: emptyList())
        .mapNotNull { (it as? Value.TextValue)?.value }
    val checks = ((node.checked?.let { runtime.state[it] } as? Value.ListValue)?.items ?: emptyList())
        .map { (it as? Value.BoolValue)?.value == true }
    val disabled = disabledRowMask(node, runtime)
    val selected = node.select?.let { runtime.int(it) } ?: -1L
    val palette = LocalApexTheme.current
    val textColor = fmt.textColor(palette)
    val textSize = fmt.fontSize(palette).sp

    fun selectAndToggle(index: Int) {
        if (disabled.getOrElse(index) { false }) return
        try {
            node.select?.let { runtime.setInt(it, index.toLong()) }
            node.toggle?.let {
                if (!runtime.perform(it)) throw ApexError("Unknown action '$it'")
            }
            onChanged()
        } catch (e: Exception) {
            onError(e.message ?: "Action failed")
        }
    }

    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(4.dp)) {
        if (items.isEmpty()) {
            Text(
                node.empty ?: "No tasks yet.",
                color = if (palette.themed) palette.color("text-muted") else textColor.copy(alpha = 0.6f),
                fontSize = maxOf(fmt.fontSize(palette) - 4f, 12f).sp,
            )
        } else {
            items.forEachIndexed { index, item ->
                val checked = checks.getOrElse(index) { false }
                val isSelected = selected == index.toLong()
                val isDisabled = disabled.getOrElse(index) { false }
                Surface(
                    color = if (isDisabled) {
                        palette.orLegacy("disabled-surface", Color(0xFF0B1827))
                    } else if (isSelected) {
                        palette.orLegacy("selection", Color(0xFF163549))
                    } else {
                        palette.orLegacy("surface", Color(0xFF102135))
                    },
                    shape = RoundedCornerShape(if (palette.themed) ControlCornerRadius else 8.dp),
                    modifier = Modifier
                        .fillMaxWidth()
                        .then(if (palette.themed) Modifier.heightIn(min = 48.dp) else Modifier)
                        .border(1.dp, rowBorderColor(isSelected && !isDisabled, palette), RoundedCornerShape(if (palette.themed) ControlCornerRadius else 8.dp))
                        .clickable(enabled = !isDisabled) {
                            try {
                                node.select?.let { runtime.setInt(it, index.toLong()) }
                                onChanged()
                            } catch (e: Exception) {
                                onError(e.message ?: "Action failed")
                            }
                        },
                ) {
                    Row(
                        modifier = Modifier.fillMaxWidth().padding(horizontal = 8.dp, vertical = 4.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Checkbox(
                            checked = checked,
                            enabled = !isDisabled,
                            onCheckedChange = { selectAndToggle(index) },
                        )
                        Text(
                            item,
                            color = when {
                                isDisabled -> palette.orLegacy("disabled-text", textColor.copy(alpha = 0.45f))
                                palette.themed && isSelected -> palette.color("selection-text")
                                palette.themed && checked -> palette.color("text-muted")
                                checked -> Color(0xFF7C90A8)
                                else -> textColor
                            },
                            fontSize = textSize,
                            fontWeight = fmt.fontWeight(),
                            textDecoration = if (checked) TextDecoration.LineThrough else null,
                            modifier = Modifier.weight(1f),
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun ThumbnailsNode(
    node: LayoutNode,
    runtime: ScriptRuntime,
    onChanged: () -> Unit,
    onError: (String) -> Unit,
    fmt: FormatDef?,
    modifier: Modifier,
) {
    val binding = node.bindings.orEmpty().split("|").map { it.trim() }.firstOrNull { it.isNotEmpty() }.orEmpty()
    val paths = ((runtime.state[binding] as? Value.ListValue)?.items ?: emptyList())
        .mapNotNull { (it as? Value.TextValue)?.value }
    val selected = node.select?.let { runtime.int(it) } ?: -1L
    val disabled = disabledRowMask(node, runtime)
    val palette = LocalApexTheme.current
    val textColor = fmt.textColor(palette)
    if (paths.isEmpty()) {
        Text(node.empty ?: "No photos.", color = textColor)
        return
    }
    BoxWithConstraints(modifier.fillMaxWidth()) {
        val gap = HostGeometry.SPACE_SM.dp
        val columns = 2
        val tileWidth = (maxWidth - gap * (columns - 1)) / columns
        Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(gap)) {
            for ((rowIndex, rowPaths) in paths.chunked(columns).withIndex()) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(gap),
                ) {
                    for ((colIndex, path) in rowPaths.withIndex()) {
                        val index = rowIndex * columns + colIndex
                        val bitmap = remember(path) { BitmapFactory.decodeFile(path)?.asImageBitmap() }
                        val label = File(path).name
                        val isSelected = selected == index.toLong()
                        val isDisabled = disabled.getOrElse(index) { false }
                        val interaction = remember(index, path) { MutableInteractionSource() }
                        val hovered by interaction.collectIsHoveredAsState()
                        val focused by interaction.collectIsFocusedAsState()
                        val shape = RoundedCornerShape(if (palette.themed) ControlCornerRadius else 8.dp)
                        val borderColor = if (palette.themed) when {
                            isDisabled -> palette.color("border")
                            isSelected -> palette.color("accent")
                            focused -> palette.color("focus-ring")
                            hovered -> palette.color("border-strong")
                            else -> palette.color("border")
                        } else if (isSelected) textColor else Muted
                        val borderWidth = if (isSelected || focused) 2.dp else 1.dp
                        val secondaryColor = if (palette.themed) {
                            palette.color("text-muted")
                        } else {
                            textColor.copy(alpha = 0.65f)
                        }
                        val fileSize = File(path).length()
                        val onSelect = {
                            node.select?.let { runtime.setInt(it, index.toLong()) }
                            node.onselect?.let { runAction(runtime, it, onChanged, onError) }
                            Unit
                        }
                        Column(
                            Modifier.width(tileWidth).graphicsLayer(alpha = if (isDisabled) 0.55f else 1f),
                        ) {
                            if (bitmap != null) {
                                Image(
                                    bitmap = bitmap,
                                    contentDescription = label,
                                    modifier = Modifier.fillMaxWidth().aspectRatio(THUMBNAIL_ASPECT_RATIO)
                                        .clip(shape)
                                        .border(borderWidth, borderColor, shape)
                                        .clickable(
                                            interactionSource = interaction,
                                            indication = null,
                                            enabled = !isDisabled,
                                            onClick = onSelect,
                                        ),
                                    contentScale = androidx.compose.ui.layout.ContentScale.Crop,
                                )
                            } else {
                                Text(
                                    "?",
                                    color = if (isDisabled && palette.themed) palette.color("disabled-text") else textColor,
                                    modifier = Modifier.fillMaxWidth().aspectRatio(THUMBNAIL_ASPECT_RATIO)
                                        .border(borderWidth, borderColor, shape)
                                        .clickable(
                                            interactionSource = interaction,
                                            indication = null,
                                            enabled = !isDisabled,
                                            onClick = onSelect,
                                        ),
                                )
                            }
                            val filenameColor = if (isDisabled && palette.themed) {
                                palette.color("disabled-text")
                            } else if (palette.themed) {
                                palette.color("text")
                            } else {
                                textColor
                            }
                            Text(
                                label,
                                color = filenameColor,
                                fontSize = 11.sp,
                                lineHeight = 13.sp,
                                fontWeight = FontWeight.SemiBold,
                                maxLines = 1,
                            )
                            if (bitmap != null) {
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    verticalAlignment = Alignment.CenterVertically,
                                ) {
                                    Text(
                                        "${bitmap.width} × ${bitmap.height}",
                                        color = secondaryColor,
                                        fontSize = 10.sp,
                                        lineHeight = 12.sp,
                                        maxLines = 1,
                                    )
                                    Text(
                                        formatThumbnailSize(fileSize),
                                        color = secondaryColor,
                                        fontSize = 10.sp,
                                        lineHeight = 12.sp,
                                        maxLines = 1,
                                    )
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

private fun formatThumbnailSize(bytes: Long): String = when {
    bytes >= 1_048_576 -> String.format(java.util.Locale.US, "%.1f MB", bytes / 1_048_576.0)
    bytes >= 1024 -> String.format(java.util.Locale.US, "%.1f KB", bytes / 1024.0)
    else -> "$bytes B"
}

@Composable
private fun ImageNode(
    node: LayoutNode,
    runtime: ScriptRuntime,
    fmt: FormatDef?,
    modifier: Modifier,
) {
    val path = node.bind?.let { runtime.text(it) }.orEmpty()
    val bitmap = remember(path) {
        path.takeIf { it.isNotEmpty() }
            ?.let { BitmapFactory.decodeFile(it)?.asImageBitmap() }
    }
    val palette = LocalApexTheme.current
    val textColor = fmt.textColor(palette)
    if (path.isEmpty()) {
        Text("No photo selected.", color = textColor)
    } else if (bitmap == null) {
        Text("Could not decode image.", color = textColor)
    } else {
        var scale by remember(path) { mutableStateOf(1f) }
        var offset by remember(path) { mutableStateOf(Offset.Zero) }
        val transform = rememberTransformableState { zoomChange, panChange, _ ->
            scale = (scale * zoomChange).coerceIn(0.5f, 4f)
            offset = Offset(offset.x + panChange.x, offset.y + panChange.y)
        }
        Column(Modifier.fillMaxWidth()) {
            Row(
                Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Button(onClick = { scale = (scale / 1.25f).coerceAtLeast(0.5f) }) { Text("−") }
                Text("${(scale * 100).toInt()}%", color = textColor)
                Button(onClick = { scale = (scale * 1.25f).coerceAtMost(4f) }) { Text("+") }
                Button(onClick = { scale = 1f; offset = Offset.Zero }) { Text("Fit") }
            }
            val mediaFrame = if (node.fill) {
                Modifier.fillMaxWidth().aspectRatio(
                    bitmap.width.toFloat() / bitmap.height.coerceAtLeast(1),
                )
            } else {
                Modifier.fillMaxWidth().heightIn(max = 520.dp)
            }
            Box(
                modifier = mediaFrame.clipToBounds().transformable(transform),
                contentAlignment = androidx.compose.ui.Alignment.Center,
            ) {
                Image(
                    bitmap = bitmap,
                    contentDescription = "Selected photo",
                    modifier = mediaFrame.graphicsLayer(
                        scaleX = scale, scaleY = scale,
                        translationX = offset.x, translationY = offset.y,
                    ),
                    contentScale = androidx.compose.ui.layout.ContentScale.Fit,
                )
            }
        }
    }
}

@Composable
private fun DataTableNode(
    node: LayoutNode,
    runtime: ScriptRuntime,
    onChanged: () -> Unit,
    onError: (String) -> Unit,
    fmt: FormatDef?,
    modifier: Modifier,
) {
    val palette = LocalApexTheme.current
    val headers = node.headers.orEmpty().split("|").map { it.trim() }.filter { it.isNotEmpty() }
    val bindings = node.bindings.orEmpty().split("|").map { it.trim() }.filter { it.isNotEmpty() }
    val alignment = node.align?.split("|")?.map { it.trim() } ?: emptyList()
    val columns = bindings.map { binding ->
        ((runtime.state[binding] as? Value.ListValue)?.items ?: emptyList())
            .mapNotNull { (it as? Value.TextValue)?.value }
    }
    val rowCount = columns.minOfOrNull { it.size } ?: 0
    val disabled = disabledRowMask(node, runtime)
    val selected = node.select?.let { runtime.int(it) } ?: -1L
    val textColor = fmt.textColor(palette)
    val textSize = fmt.fontSize(palette, 18f).sp
    val headerColor = if (palette.themed) palette.color("text-muted") else textColor.copy(alpha = 0.65f)
    val selectionColor = palette.orLegacy("selection", Color(0xFF1E3A5F))
    val borderColor = if (palette.themed) palette.color("border") else textColor.copy(alpha = 0.18f)
    val selectedBorder = if (palette.themed) palette.color("accent") else textColor.copy(alpha = 0.35f)
    val rowShape = RoundedCornerShape(if (palette.themed) ControlCornerRadius else 8.dp)

    fun select(index: Int) {
        if (disabled.getOrElse(index) { false }) return
        try {
            node.select?.let { runtime.setInt(it, index.toLong()) }
            node.onselect?.let {
                if (!runtime.perform(it)) throw ApexError("Unknown action '$it'")
            }
            onChanged()
        } catch (e: Exception) {
            onError(e.message ?: "Action failed")
        }
    }

    if (rowCount == 0) {
        Text(
            node.empty ?: "No rows yet.",
            color = if (palette.themed) palette.color("text-muted") else textColor.copy(alpha = 0.6f),
            fontSize = maxOf(fmt.fontSize(palette, 18f) - 4f, 12f).sp,
        )
        return
    }

    BoxWithConstraints(modifier.fillMaxWidth()) {
        val wide = maxWidth >= 640.dp
        val horizontalPad = if (palette.themed) 12.dp else 6.dp
        val verticalPad = if (palette.themed) 8.dp else 4.dp
        val tableModifier = if (palette.themed) {
            Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(12.dp))
                .background(palette.color("surface"))
                .border(1.dp, palette.color("border"), RoundedCornerShape(12.dp))
                .padding(vertical = 4.dp)
        } else {
            Modifier.fillMaxWidth()
        }
        Column(tableModifier, verticalArrangement = Arrangement.spacedBy(if (palette.themed) 6.dp else 4.dp)) {
            if (wide) {
                Row(
                    Modifier.fillMaxWidth().padding(
                        horizontal = horizontalPad,
                        vertical = if (palette.themed) 6.dp else verticalPad,
                    )
                ) {
                    headers.forEachIndexed { col, header ->
                        Text(
                            header,
                            color = headerColor,
                            fontSize = maxOf(fmt.fontSize(palette, 18f) * 0.78f, 12f).sp,
                            fontWeight = if (palette.themed) FontWeight.SemiBold else FontWeight.Normal,
                            textAlign = if (alignment.getOrNull(col) == "right") TextAlign.End else TextAlign.Start,
                            modifier = Modifier.weight(if (palette.themed) 1f else if (col == 2) 2.2f else 1f),
                        )
                    }
                }
                for (row in 0 until rowCount) {
                    val isSelected = selected == row.toLong()
                    val isDisabled = disabled.getOrElse(row) { false }
                    val fill = if (isDisabled) palette.orLegacy("disabled-surface", Color(0xFF0B1827))
                        else if (isSelected) selectionColor else Color.Transparent
                    val border = if (isSelected && !isDisabled) selectedBorder else borderColor
                    val rowModifier = if (palette.themed) {
                        Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 4.dp)
                            .clip(rowShape)
                            .background(fill)
                            .border(1.dp, border, rowShape)
                            .clickable(enabled = !isDisabled) { select(row) }
                            .heightIn(min = 48.dp)
                            .padding(horizontal = horizontalPad, vertical = verticalPad)
                    } else {
                        Modifier
                            .fillMaxWidth()
                            .background(fill)
                            .clickable(enabled = !isDisabled) { select(row) }
                            .padding(horizontal = horizontalPad, vertical = verticalPad)
                    }
                    Row(
                        modifier = rowModifier,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        headers.indices.forEach { col ->
                            Text(
                                columns.getOrNull(col)?.getOrNull(row).orEmpty(),
                                color = if (isDisabled) palette.orLegacy("disabled-text", textColor.copy(alpha = 0.45f))
                                    else if (palette.themed && isSelected) palette.color("selection-text") else textColor,
                                fontSize = textSize,
                                fontWeight = fmt.fontWeight(),
                                textAlign = if (alignment.getOrNull(col) == "right") TextAlign.End else TextAlign.Start,
                                modifier = Modifier.weight(if (palette.themed) 1f else if (col == 2) 2.2f else 1f),
                            )
                        }
                    }
                }
            } else {
                for (row in 0 until rowCount) {
                    val isSelected = selected == row.toLong()
                    val isDisabled = disabled.getOrElse(row) { false }
                    val fill = if (isDisabled) palette.orLegacy("disabled-surface", Color(0xFF0B1827))
                        else if (isSelected) selectionColor else if (palette.themed) palette.color("surface") else Color.Transparent
                    val border = if (isSelected && !isDisabled) selectedBorder else borderColor
                    val cardModifier = if (palette.themed) {
                        Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 4.dp)
                            .clip(rowShape)
                            .background(fill)
                            .border(1.dp, border, rowShape)
                            .clickable(enabled = !isDisabled) { select(row) }
                            .heightIn(min = 48.dp)
                            .padding(horizontal = 12.dp, vertical = 10.dp)
                    } else {
                        Modifier
                            .fillMaxWidth()
                            .background(fill)
                            .border(1.dp, border, rowShape)
                            .clickable(enabled = !isDisabled) { select(row) }
                            .padding(horizontal = 10.dp, vertical = 8.dp)
                    }
                    Column(cardModifier, verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        if (headers.size == 1) {
                            Text(
                                columns.getOrNull(0)?.getOrNull(row).orEmpty(),
                                color = if (isDisabled) palette.orLegacy("disabled-text", textColor.copy(alpha = 0.45f))
                                    else if (palette.themed && isSelected) palette.color("selection-text") else textColor,
                                fontSize = textSize,
                                fontWeight = fmt.fontWeight(),
                                modifier = Modifier.fillMaxWidth(),
                            )
                        } else {
                            headers.indices.forEach { col ->
                                Row(Modifier.fillMaxWidth()) {
                                    Text(
                                        headers[col],
                                        color = if (isDisabled) palette.orLegacy("disabled-text", headerColor.copy(alpha = 0.45f))
                                            else if (palette.themed && isSelected) palette.color("selection-text") else headerColor,
                                        fontSize = 12.sp,
                                        fontWeight = if (palette.themed) FontWeight.SemiBold else FontWeight.Normal,
                                        modifier = Modifier.width(88.dp),
                                    )
                                    Text(
                                        columns.getOrNull(col)?.getOrNull(row).orEmpty(),
                                        color = if (isDisabled) palette.orLegacy("disabled-text", textColor.copy(alpha = 0.45f))
                                            else if (palette.themed && isSelected) palette.color("selection-text") else textColor,
                                        fontSize = textSize,
                                        fontWeight = fmt.fontWeight(),
                                        modifier = Modifier.weight(1f),
                                    )
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun TableNode(
    node: LayoutNode,
    app: ApxApp,
    runtime: ScriptRuntime,
    onChanged: () -> Unit,
    onError: (String) -> Unit,
    fmt: FormatDef?,
    modifier: Modifier,
) {
    val palette = LocalApexTheme.current
    val items = ((node.bind?.let { runtime.state[it] } as? Value.ListValue)?.items ?: emptyList())
        .mapNotNull { (it as? Value.TextValue)?.value }
    val checks = ((node.checked?.let { runtime.state[it] } as? Value.ListValue)?.items ?: emptyList())
        .map { (it as? Value.BoolValue)?.value == true }
    val badges = ((node.badge?.let { runtime.state[it] } as? Value.ListValue)?.items ?: emptyList())
        .map { (it as? Value.TextValue)?.value ?: "Normal" }
    val disabled = disabledRowMask(node, runtime)
    val selected = node.select?.let { runtime.int(it) } ?: -1L
    val bg = fmt.backgroundColor(palette) ?: if (palette.themed) palette.color("surface") else Color(0xFF0C192B)
    val textColor = fmt.textColor(palette)
    val textSize = fmt.fontSize(palette, 20f).sp
    val outerShape = RoundedCornerShape(if (palette.themed) 12.dp else 16.dp)

    fun selectRow(index: Int, action: String?) {
        if (disabled.getOrElse(index) { false }) return
        try {
            node.select?.let { runtime.setInt(it, index.toLong()) }
            node.onselect?.let {
                if (!runtime.perform(it)) throw ApexError("Unknown action '$it'")
            }
            action?.let {
                if (!runtime.perform(it)) throw ApexError("Unknown action '$it'")
            }
            onChanged()
        } catch (e: Exception) {
            onError(e.message ?: "Action failed")
        }
    }

    Surface(
        color = bg,
        shape = outerShape,
        modifier = modifier.fillMaxWidth().border(
            1.dp,
            if (palette.themed) palette.color("border") else Color(0xFF192C43),
            outerShape,
        ),
    ) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(8.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            if (items.isEmpty()) {
                Column(
                    modifier = Modifier.fillMaxWidth().padding(vertical = 28.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    Text(
                        node.empty ?: "Nothing on your list yet.",
                        color = if (palette.themed) textColor else Color(0xFFDBE6F4),
                        fontSize = (fmt.fontSize(palette, 20f) + 4f).sp,
                    )
                    if (!palette.themed) {
                        Text("Add a task above to get started.", color = Muted, fontSize = 15.sp)
                    }
                }
            } else {
                for (index in items.indices) {
                    val checked = checks.getOrElse(index) { false }
                    val isSelected = selected == index.toLong()
                    val isDisabled = disabled.getOrElse(index) { false }
                    val badge = badges.getOrElse(index) { "Normal" }
                    val rowBg = if (isDisabled) {
                        palette.orLegacy("disabled-surface", Color(0xFF0B1827))
                    } else when {
                        isSelected -> palette.orLegacy("selection", Color(0xFF163549))
                        checked -> palette.orLegacy("surface-muted", Color(0xFF0B1827))
                        else -> palette.orLegacy("surface", Color(0xFF102135))
                    }
                    val border = rowBorderColor(isSelected && !isDisabled, palette)
                    val titleColor = if (isDisabled) {
                        palette.orLegacy("disabled-text", Color(0xFF7C90A8))
                    } else if (checked) {
                        palette.orLegacy("text-muted", Color(0xFF7C90A8))
                    } else {
                        textColor
                    }
                    val (badgeBg, badgeColor) = if (isDisabled) {
                        palette.orLegacy("disabled-surface", Color(0xFF0B1827)) to
                            palette.orLegacy("disabled-text", Color(0xFF7C90A8))
                    } else when (badge.lowercase()) {
                        "high" -> palette.orLegacy("danger-subtle", Color(0xFF4B2031)) to
                            palette.orLegacy("danger", Color(0xFFFECDD3))
                        "low" -> palette.orLegacy("success-subtle", Color(0xFF133B38)) to
                            palette.orLegacy("success", Color(0xFF99F6E4))
                        else -> palette.orLegacy("accent-subtle", Color(0xFF18324A)) to
                            palette.orLegacy("accent-text", Color(0xFFBAE6FD))
                    }
                    // The row-level click covers empty space; child buttons
                    // consume their own taps and still call selectRow first.
                    Surface(
                        color = rowBg,
                        shape = RoundedCornerShape(
                            if (palette.themed) ControlCornerRadius else 12.dp
                        ),
                        modifier = Modifier.fillMaxWidth().border(
                            1.dp,
                            border,
                            RoundedCornerShape(
                                if (palette.themed) ControlCornerRadius else 12.dp
                            ),
                        ).clickable(enabled = !isDisabled) { selectRow(index, null) },
                    ) {
                        Column(
                            modifier = Modifier.fillMaxWidth().padding(10.dp),
                            verticalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(10.dp),
                            ) {
                                Box(
                                    modifier = Modifier
                                        .clip(
                                            RoundedCornerShape(
                                                if (palette.themed) ControlCornerRadius else 9.dp
                                            )
                                        )
                                        .background(badgeBg)
                                        .clickable(enabled = !isDisabled) { selectRow(index, node.cycle) }
                                        .padding(horizontal = 12.dp, vertical = 9.dp),
                                ) { Text(badge, color = badgeColor, fontSize = 13.sp) }
                                Text(
                                    items[index],
                                    color = titleColor,
                                    fontSize = textSize,
                                    fontWeight = fmt.fontWeight(),
                                    textDecoration = if (checked) TextDecoration.LineThrough else null,
                                    modifier = Modifier.weight(1f),
                                )
                            }
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.End,
                            ) {
                                Button(
                                    onClick = { selectRow(index, node.toggle) },
                                    enabled = !isDisabled,
                                    modifier = Modifier.heightIn(min = 44.dp),
                                    contentPadding = PaddingValues(horizontal = 14.dp, vertical = 8.dp),
                                    shape = if (palette.themed) {
                                        RoundedCornerShape(ControlCornerRadius)
                                    } else {
                                        ButtonDefaults.shape
                                    },
                                    colors = ButtonDefaults.buttonColors(
                                        containerColor = if (checked) {
                                            palette.orLegacy("accent-subtle", Color(0xFF1E3A5F))
                                        } else {
                                            palette.orLegacy("surface-muted", Color(0xFF182C43))
                                        },
                                        contentColor = if (checked) {
                                            palette.orLegacy("accent-text", Accent)
                                        } else {
                                            palette.orLegacy("text", Color(0xFFD9E6F3))
                                        },
                                        disabledContainerColor = palette.orLegacy("disabled-surface", Color(0xFF0B1827)),
                                        disabledContentColor = palette.orLegacy("disabled-text", Color(0xFF7C90A8)),
                                    ),
                                ) {
                                    Text(
                                        if (checked) "Reopen" else "Mark done",
                                        fontSize = 14.sp,
                                        fontWeight = if (palette.themed) FontWeight.SemiBold else FontWeight.Normal,
                                    )
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

private fun rowBorderColor(selected: Boolean, palette: ThemePalette): Color =
    if (selected) palette.orLegacy("accent", Color(0xFF2C7686)) else palette.orLegacy("border", Color(0xFF162B40))

private fun disabledRowMask(node: LayoutNode, runtime: ScriptRuntime): List<Boolean> =
    ((node.disabled?.let { runtime.state[it] } as? Value.ListValue)?.items ?: emptyList())
        .map { (it as? Value.BoolValue)?.value == true }

@Composable
private fun CameraNode(
    node: LayoutNode,
    runtime: ScriptRuntime,
    onChanged: () -> Unit,
    onError: (String) -> Unit,
    fmt: FormatDef?,
    modifier: Modifier,
) {
    val context = LocalContext.current
    val palette = LocalApexTheme.current
    val captionColor = fmt?.textColor(palette) ?: palette.color("text-muted")
    if (!LocalCameraGranted.current) {
        Text(
            "Camera is off for this run. Reopen the app and turn on Camera in App Review.",
            color = captionColor,
            fontSize = 15.sp,
            modifier = modifier.fillMaxWidth(),
        )
        return
    }
    var osGranted by remember {
        mutableStateOf(
            context.checkSelfPermission(android.Manifest.permission.CAMERA) ==
                android.content.pm.PackageManager.PERMISSION_GRANTED,
        )
    }
    val permissionLauncher = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) {
        osGranted = it
    }
    LaunchedEffect(osGranted) {
        if (!osGranted) permissionLauncher.launch(android.Manifest.permission.CAMERA)
    }
    if (!osGranted) {
        Text(
            "Allow camera access to continue.",
            color = captionColor,
            fontSize = 15.sp,
            modifier = modifier.fillMaxWidth(),
        )
        return
    }
    val facing = node.facing ?: "back"
    val mode = node.mode ?: "photo"
    val previewView = remember {
        androidx.camera.view.PreviewView(context).apply {
            implementationMode = androidx.camera.view.PreviewView.ImplementationMode.COMPATIBLE
        }
    }
    val executor = remember { java.util.concurrent.Executors.newSingleThreadExecutor() }
    val scanned = remember(facing, mode) { java.util.concurrent.atomic.AtomicBoolean(false) }
    val startToken = remember { HostCamera.resultToken }
    val resultToken = HostCamera.resultToken
    val scope = rememberCoroutineScope()
    LaunchedEffect(resultToken) {
        if (mode == "photo" && resultToken != startToken) {
            node.bind?.let { runtime.setText(it, HostCamera.lastResult) }
            node.action?.let { runAction(runtime, it, onChanged, onError) }
        }
    }
    var previewError by remember(facing, mode) { mutableStateOf<String?>(null) }
    var provider by remember { mutableStateOf<androidx.camera.lifecycle.ProcessCameraProvider?>(null) }
    var capture by remember { mutableStateOf<androidx.camera.core.ImageCapture?>(null) }
    androidx.compose.runtime.DisposableEffect(Unit) {
        onDispose {
            provider?.unbindAll()
            capture?.let(HostCamera::release)
            executor.shutdown()
        }
    }
    LaunchedEffect(facing, mode, osGranted) {
        if (!osGranted) return@LaunchedEffect
        previewError = null
        try {
            val cameraProvider = withContext(Dispatchers.IO) {
                androidx.camera.lifecycle.ProcessCameraProvider.getInstance(context).get()
            }
            val preview = androidx.camera.core.Preview.Builder().build().also {
                it.setSurfaceProvider(previewView.surfaceProvider)
            }
            val imageCapture = androidx.camera.core.ImageCapture.Builder()
                .setCaptureMode(androidx.camera.core.ImageCapture.CAPTURE_MODE_MINIMIZE_LATENCY)
                .build()
            val useCases = mutableListOf<androidx.camera.core.UseCase>(preview, imageCapture)
            if (mode == "qr") {
                val analysis = androidx.camera.core.ImageAnalysis.Builder()
                    .setBackpressureStrategy(androidx.camera.core.ImageAnalysis.STRATEGY_KEEP_ONLY_LATEST)
                    .build()
                analysis.setAnalyzer(executor) { image ->
                    try {
                        val text = HostCamera.decodeQr(image)
                        if (text != null && scanned.compareAndSet(false, true)) {
                            scope.launch {
                                node.bind?.let { runtime.setText(it, text) }
                                node.action?.let { runAction(runtime, it, onChanged, onError) }
                            }
                        }
                    } finally {
                        image.close()
                    }
                }
                useCases.add(analysis)
            }
            cameraProvider.unbindAll()
            val selector = if (facing == "front") {
                androidx.camera.core.CameraSelector.DEFAULT_FRONT_CAMERA
            } else {
                androidx.camera.core.CameraSelector.DEFAULT_BACK_CAMERA
            }
            cameraProvider.bindToLifecycle(
                context as androidx.lifecycle.LifecycleOwner,
                selector,
                *useCases.toTypedArray(),
            )
            provider = cameraProvider
            capture = imageCapture
            HostCamera.install(context, imageCapture)
        } catch (e: Exception) {
            previewError = "Camera unavailable: ${e.message ?: "Unknown error"}"
        }
    }
    previewError?.let { message ->
        Text(message, color = captionColor, fontSize = 15.sp, modifier = modifier.fillMaxWidth())
        return
    }
    Box(
        modifier = modifier
            .fillMaxWidth()
            .height(if (mode == "qr") 360.dp else 340.dp)
            .clipToBounds(),
    ) {
        androidx.compose.ui.viewinterop.AndroidView(
            factory = { previewView },
            modifier = Modifier.fillMaxSize(),
        )
    }
}


@Composable
private fun LanNode(
    node: LayoutNode,
    runtime: ScriptRuntime,
    onChanged: () -> Unit,
    onError: (String) -> Unit,
    modifier: Modifier,
) {
    val palette = LocalApexTheme.current
    val context = LocalContext.current
    if (!LocalNetworkGranted.current) {
        Text(
            "Local network is off for this run. Reopen Messenger and turn on Local network in App Review.",
            color = palette.color("text-muted"),
            fontSize = 14.sp,
            modifier = modifier.fillMaxWidth(),
        )
        return
    }
    val room = node.text.orEmpty().trim()
    val bindings = node.bindings.orEmpty().split('|').map { it.trim() }.filter { it.isNotEmpty() }
    val mineBinding = node.checked?.trim().orEmpty()
    if (room.isEmpty() || bindings.size != 2 || mineBinding.isEmpty()) {
        Text("Local network binding is invalid.", color = palette.color("warning"), fontSize = 14.sp, modifier = modifier.fillMaxWidth())
        return
    }
    DisposableEffect(room) {
        HostLan.start(context, room)
        onDispose { HostLan.stop() }
    }
    val version = HostLan.version
    LaunchedEffect(version) {
        if (version == 0L) return@LaunchedEffect
        runtime.state[bindings[0]] = Value.ListValue(HostLan.messages.map { Value.TextValue(it) })
        runtime.state[bindings[1]] = Value.ListValue(HostLan.peers.map { Value.TextValue(it) })
        runtime.state[mineBinding] = Value.ListValue(HostLan.mine.map { Value.BoolValue(it) })
        node.action?.let { runAction(runtime, it, onChanged, onError) }
    }
    HostLan.notice?.let { notice ->
        Text(notice, color = palette.color("warning"), fontSize = 14.sp, modifier = modifier.fillMaxWidth())
    }
}


@Composable
private fun WebViewNode(
    node: LayoutNode,
    runtime: ScriptRuntime,
    modifier: Modifier,
) {
    val palette = LocalApexTheme.current
    if (!LocalWebviewGranted.current) {
        Text(
            "In-app web pages are off for this run. Reopen the app and turn on In-app web pages in App Review.",
            color = palette.color("text"),
            fontSize = 14.sp,
            modifier = modifier,
        )
        return
    }
    val url = node.bind?.let(runtime::text).orEmpty().trim()
    if (!url.startsWith("https://")) {
        Text(
            "This web view needs an HTTPS page address.",
            color = palette.color("text"),
            fontSize = 14.sp,
            modifier = modifier,
        )
        return
    }
    val context = LocalContext.current
    val webView = remember {
        WebView(context).apply {
            webViewClient = object : WebViewClient() {
                override fun shouldOverrideUrlLoading(view: WebView?, request: WebResourceRequest): Boolean =
                    request.url.scheme != "https"

                override fun shouldOverrideUrlLoading(view: WebView?, url: String?): Boolean =
                    url?.startsWith("https://") != true
            }
            settings.apply {
                javaScriptEnabled = true
                domStorageEnabled = true
                allowFileAccess = false
                allowContentAccess = false
                mixedContentMode = WebSettings.MIXED_CONTENT_NEVER_ALLOW
                setSupportMultipleWindows(false)
                javaScriptCanOpenWindowsAutomatically = false
                setGeolocationEnabled(false)
                mediaPlaybackRequiresUserGesture = true
            }
            layoutParams = ViewGroup.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT,
            )
        }
    }
    DisposableEffect(webView) {
        onDispose {
            webView.stopLoading()
            webView.clearHistory()
            webView.clearCache(true)
            webView.destroy()
            CookieManager.getInstance().removeAllCookies(null)
            WebStorage.getInstance().deleteAllData()
        }
    }
    LaunchedEffect(url) {
        if (webView.url != url) webView.loadUrl(url)
    }
    AndroidView(factory = { webView }, modifier = modifier)
}

@Composable
private fun FillScreenNode(
    node: LayoutNode,
    app: ApxApp,
    runtime: ScriptRuntime,
    onChanged: () -> Unit,
    onError: (String) -> Unit,
    palette: ThemePalette,
) {
    Column(
        modifier = Modifier.fillMaxSize().padding(horizontal = 16.dp, vertical = 12.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        node.children.filter { it.kind == LayoutKind.HEADER }.forEach {
            RenderNode(it, app, runtime, onChanged, onError, palette)
        }
        Column(
            modifier = Modifier.fillMaxWidth().weight(1f),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            node.children.filter { it.kind != LayoutKind.HEADER && it.kind != LayoutKind.FOOTER }.forEach { child ->
                if (child.kind == LayoutKind.CHAT) {
                    ChatNode(child, runtime, child.format?.let { app.formats[it] }, Modifier.fillMaxWidth().weight(1f))
                } else if (child.kind == LayoutKind.WEBVIEW) {
                    RenderNode(child, app, runtime, onChanged, onError, palette, Modifier.fillMaxWidth().weight(1f))
                } else {
                    RenderNode(child, app, runtime, onChanged, onError, palette)
                }
            }
        }
        node.children.filter { it.kind == LayoutKind.FOOTER }.forEach {
            RenderNode(it, app, runtime, onChanged, onError, palette)
        }
    }
}

@Composable
private fun ChatNode(
    node: LayoutNode,
    runtime: ScriptRuntime,
    fmt: FormatDef?,
    modifier: Modifier = Modifier,
) {
    val palette = LocalApexTheme.current
    val messages = (node.bind?.let { runtime.state[it] } as? Value.ListValue)?.items
        ?.mapNotNull { (it as? Value.TextValue)?.value }
        .orEmpty()
    val flags = (node.checked?.let { runtime.state[it] } as? Value.ListValue)?.items.orEmpty()
    val textSize = fmt?.fontSize(palette)?.sp ?: 16.sp
    BoxWithConstraints(modifier.fillMaxWidth()) {
        val bubbleMax = (maxWidth * 0.78f).coerceAtMost(440.dp)
        if (messages.isEmpty()) {
            Text(
                node.empty ?: "No messages yet.",
                color = palette.color("text-muted"),
                fontSize = 15.sp,
            )
            return@BoxWithConstraints
        }
        val listState = rememberLazyListState()
        LaunchedEffect(messages.size) {
            if (messages.isNotEmpty()) listState.scrollToItem(messages.lastIndex)
        }
        LazyColumn(
            state = listState,
            modifier = Modifier.fillMaxSize(),
            verticalArrangement = Arrangement.spacedBy(6.dp),
            contentPadding = PaddingValues(vertical = 4.dp),
        ) {
            items(messages.size) { index ->
                val raw = messages[index]
                val isMine = (flags.getOrNull(index) as? Value.BoolValue)?.value == true
                val separator = raw.indexOf(": ")
                val sender = if (separator > 0) raw.substring(0, separator) else ""
                val body = if (separator > 0) raw.substring(separator + 2) else raw
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = if (isMine) Arrangement.End else Arrangement.Start,
                ) {
                    Surface(
                        color = if (isMine) palette.color("accent") else palette.color("surface-raised"),
                        contentColor = if (isMine) palette.color("on-accent") else palette.color("text"),
                        shape = RoundedCornerShape(14.dp),
                        modifier = Modifier.widthIn(max = bubbleMax),
                    ) {
                        Column(Modifier.padding(horizontal = 12.dp, vertical = 8.dp)) {
                            if (!isMine && sender.isNotEmpty()) {
                                Text(
                                    sender,
                                    color = palette.color("accent-text"),
                                    fontSize = 12.sp,
                                    fontWeight = FontWeight.SemiBold,
                                )
                            }
                            Text(body, fontSize = textSize)
                        }
                    }
                }
            }
        }
    }
}


@Composable
private fun InlineAppearanceControls(modifier: Modifier = Modifier) {
    val controls = LocalAppearanceControls.current ?: return
    val next = when (controls.preference) {
        ThemePreference.SYSTEM -> ThemePreference.LIGHT
        ThemePreference.LIGHT -> ThemePreference.DARK
        ThemePreference.DARK -> ThemePreference.SYSTEM
    }
    val themeIcon = when (controls.preference) {
        ThemePreference.SYSTEM -> "◐"
        ThemePreference.LIGHT -> "☀"
        ThemePreference.DARK -> "☾"
    }
    val themeName = when (controls.preference) {
        ThemePreference.SYSTEM -> "System"
        ThemePreference.LIGHT -> "Light"
        ThemePreference.DARK -> "Dark"
    }
    Row(
        modifier = modifier,
        horizontalArrangement = Arrangement.spacedBy(6.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        AppearanceIconButton(
            glyph = themeIcon,
            description = "Theme: $themeName. Switch theme",
            active = false,
            onClick = { controls.onPreferenceChange(next) },
        )
        AppearanceIconButton(
            glyph = if (controls.highContrast) "◉" else "◌",
            description = if (controls.highContrast) "High contrast: on. Turn off"
            else "High contrast: off. Turn on",
            active = controls.highContrast,
            onClick = { controls.onHighContrastChange(!controls.highContrast) },
        )
    }
}

@Composable
private fun AppearanceIconButton(
    glyph: String,
    description: String,
    active: Boolean,
    onClick: () -> Unit,
) {
    val palette = LocalApexTheme.current
    val shape = RoundedCornerShape(12.dp)
    Box(
        modifier = Modifier
            .size(40.dp)
            .clip(shape)
            .background(if (active) palette.color("accent-subtle") else palette.color("surface-raised"))
            .border(1.dp, palette.color("border"), shape)
            .semantics { contentDescription = description }
            .clickable(role = Role.Button, onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            glyph,
            color = if (active) palette.color("accent-text") else palette.color("text"),
            fontSize = 19.sp,
        )
    }
}


private fun canvasColor(value: Value): Int? {
    val text = (value as? Value.TextValue)?.value ?: return null
    val hex = text.removePrefix("#")
    fun channel(start: Int): Int? = hex.substring(start, start + 2).toIntOrNull(16)
    return when (hex.length) {
        6 -> android.graphics.Color.rgb(channel(0) ?: return null, channel(2) ?: return null, channel(4) ?: return null)
        8 -> android.graphics.Color.argb(
            channel(6) ?: return null,
            channel(0) ?: return null,
            channel(2) ?: return null,
            channel(4) ?: return null,
        )
        else -> null
    }
}

private fun drawCanvasText(
    canvas: android.graphics.Canvas,
    text: String,
    x: Float,
    y: Float,
    size: Float,
    color: Int,
    anchor: String,
    paint: android.graphics.Paint,
) {
    paint.textSize = size
    paint.color = color
    paint.textAlign = when (anchor.getOrNull(0)) {
        'c' -> android.graphics.Paint.Align.CENTER
        'r' -> android.graphics.Paint.Align.RIGHT
        else -> android.graphics.Paint.Align.LEFT
    }
    val metrics = paint.fontMetrics
    val baseline = when (anchor.getOrNull(1)) {
        'c' -> y - (metrics.ascent + metrics.descent) / 2f
        'b' -> y - metrics.descent
        else -> y - metrics.ascent
    }
    canvas.drawText(text, x, baseline, paint)
}

private fun drawCanvasFrame(canvas: android.graphics.Canvas, frame: Value, density: Float) {
    val commands = (frame as? Value.ListValue)?.items ?: return
    val paint = android.graphics.Paint(android.graphics.Paint.ANTI_ALIAS_FLAG)
    fun number(parts: List<Value>, index: Int): Float? =
        (parts.getOrNull(index) as? Value.IntValue)?.value?.toFloat()?.times(density)
    for (command in commands) {
        val parts = (command as? Value.ListValue)?.items ?: continue
        val op = (parts.getOrNull(0) as? Value.TextValue)?.value ?: continue
        when (op) {
            "rect" -> {
                if (parts.size != 7) continue
                val x = number(parts, 1) ?: continue
                val y = number(parts, 2) ?: continue
                val width = number(parts, 3) ?: continue
                val height = number(parts, 4) ?: continue
                val color = canvasColor(parts[5]) ?: continue
                val radius = number(parts, 6) ?: continue
                paint.color = color
                paint.style = android.graphics.Paint.Style.FILL
                canvas.drawRoundRect(x, y, x + width, y + height, radius, radius, paint)
            }
            "line" -> {
                if (parts.size != 7) continue
                val x1 = number(parts, 1) ?: continue
                val y1 = number(parts, 2) ?: continue
                val x2 = number(parts, 3) ?: continue
                val y2 = number(parts, 4) ?: continue
                paint.color = canvasColor(parts[5]) ?: continue
                paint.strokeWidth = number(parts, 6) ?: continue
                paint.style = android.graphics.Paint.Style.STROKE
                paint.strokeCap = android.graphics.Paint.Cap.ROUND
                canvas.drawLine(x1, y1, x2, y2, paint)
            }
            "arc" -> {
                if (parts.size != 7) continue
                val cx = number(parts, 1) ?: continue
                val cy = number(parts, 2) ?: continue
                val radius = number(parts, 3) ?: continue
                val start = number(parts, 4)?.div(density) ?: continue
                val sweep = number(parts, 5)?.div(density) ?: continue
                paint.color = canvasColor(parts[6]) ?: continue
                paint.style = android.graphics.Paint.Style.FILL
                if (kotlin.math.abs(sweep) >= 359f) {
                    canvas.drawCircle(cx, cy, radius, paint)
                } else {
                    val path = android.graphics.Path()
                    path.moveTo(cx, cy)
                    path.arcTo(cx - radius, cy - radius, cx + radius, cy + radius, start, sweep, false)
                    path.close()
                    canvas.drawPath(path, paint)
                }
            }
            "polygon" -> {
                if (parts.size < 8 || parts.size % 2 != 0) continue
                paint.color = canvasColor(parts.last()) ?: continue
                paint.style = android.graphics.Paint.Style.FILL
                val path = android.graphics.Path()
                var first = true
                var index = 1
                while (index < parts.size - 1) {
                    val x = number(parts, index) ?: break
                    val y = number(parts, index + 1) ?: break
                    if (first) { path.moveTo(x, y); first = false } else { path.lineTo(x, y) }
                    index += 2
                }
                path.close()
                canvas.drawPath(path, paint)
            }
            "text" -> {
                if (parts.size != 7) continue
                val text = (parts[1] as? Value.TextValue)?.value ?: continue
                val x = number(parts, 2) ?: continue
                val y = number(parts, 3) ?: continue
                val size = number(parts, 4) ?: continue
                val color = canvasColor(parts[5]) ?: continue
                val anchor = (parts[6] as? Value.TextValue)?.value ?: "lt"
                drawCanvasText(canvas, text, x, y, size, color, anchor, paint)
            }
        }
    }
}

private fun dispatchCanvasEvent(
    runtime: ScriptRuntime,
    action: String,
    event: List<Value>,
    width: Long,
    height: Long,
    onChanged: () -> Unit,
    onError: (String) -> Unit,
) {
    HostCanvas.publish(event, width, height)
    try {
        if (!runtime.perform(action)) throw ApexError("Unknown action '$action'")
        onChanged()
    } catch (e: Exception) {
        onError(e.message ?: "Canvas action failed")
    }
}

@Composable
private fun CanvasNode(
    node: LayoutNode,
    runtime: ScriptRuntime,
    onChanged: () -> Unit,
    onError: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val binding = node.bind
    val action = node.action
    if (binding == null || action == null) return
    BoxWithConstraints(modifier = modifier.fillMaxSize()) {
        val widthDp = maxWidth.value.roundToLong()
        val heightDp = maxHeight.value.roundToLong()
        val density = LocalDensity.current.density
        val size = remember(node) { longArrayOf(widthDp, heightDp) }
        size[0] = widthDp
        size[1] = heightDp
        val firstSize = remember(node) { booleanArrayOf(true) }
        LaunchedEffect(widthDp, heightDp) {
            if (widthDp <= 0 || heightDp <= 0) return@LaunchedEffect
            val kind = if (firstSize[0]) "ready" else "resize"
            firstSize[0] = false
            dispatchCanvasEvent(runtime, action, listOf(Value.TextValue(kind)), widthDp, heightDp, onChanged, onError)
        }
        val tickState = node.tick
        LaunchedEffect(binding, tickState) {
            if (tickState == null) return@LaunchedEffect
            var previous = System.nanoTime()
            while (isActive) {
                delay(16L)
                if (!runtime.bool(tickState)) {
                    previous = System.nanoTime()
                    continue
                }
                val now = System.nanoTime()
                val dt = ((now - previous) / 1_000_000L).coerceIn(0L, 100L)
                previous = now
                dispatchCanvasEvent(
                    runtime,
                    action,
                    listOf(Value.TextValue("tick"), Value.IntValue(dt)),
                    size[0],
                    size[1],
                    onChanged,
                    onError,
                )
            }
        }
        node.backWhen?.let { backWhen ->
            BackHandler(enabled = runtime.bool(backWhen)) {
                dispatchCanvasEvent(
                    runtime,
                    action,
                    listOf(Value.TextValue("back")),
                    size[0],
                    size[1],
                    onChanged,
                    onError,
                )
            }
        }
        val frame = runtime.state[binding] ?: Value.ListValue(emptyList())
        Canvas(
            modifier = Modifier
                .fillMaxSize()
                .semantics { contentDescription = node.text ?: "Canvas" }
                .pointerInput(binding, action) {
                    detectTapGestures { point ->
                        dispatchCanvasEvent(
                            runtime,
                            action,
                            listOf(
                                Value.TextValue("tap"),
                                Value.IntValue((point.x / density).roundToLong()),
                                Value.IntValue((point.y / density).roundToLong()),
                            ),
                            size[0],
                            size[1],
                            onChanged,
                            onError,
                        )
                    }
                },
        ) {
            drawCanvasFrame(drawContext.canvas.nativeCanvas, frame, density)
        }
    }
}
