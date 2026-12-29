package net.kuyawa.apex

internal data class SharedThemeLibrary(
    val name: String,
    val light: Map<String, Long>,
    val dark: Map<String, Long>,
)

internal val SHARED_THEME_LIBRARIES: List<SharedThemeLibrary> = listOf(
    SharedThemeLibrary(
        name = "violet",
        light = mapOf(
            "accent" to 0xFF6D28D9L,
            "accent-hover" to 0xFF5B21B6L,
            "accent-pressed" to 0xFF4C1D95L,
            "accent-subtle" to 0xFFEDE9FEL,
            "accent-text" to 0xFF5B21B6L,
            "focus-ring" to 0xFF6D28D9L,
            "selection" to 0xFFE4E0FBL,
            "selection-text" to 0xFF3B1C80L,
        ),
        dark = mapOf(
            "accent" to 0xFF7C3AEDL,
            "accent-hover" to 0xFF6D28D9L,
            "accent-pressed" to 0xFF5B21B6L,
            "accent-subtle" to 0xFF2E1D57L,
            "accent-text" to 0xFFC4B5FDL,
            "focus-ring" to 0xFFC4B5FDL,
            "selection" to 0xFF372868L,
            "selection-text" to 0xFFEEE7FFL,
        ),
    ),
)

internal fun sharedThemeLibrary(name: String): SharedThemeLibrary? =
    SHARED_THEME_LIBRARIES.firstOrNull { it.name == name }
