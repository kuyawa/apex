package net.kuyawa.apex

/** Canonical control geometry, checked against design/geometry.json by tests. */
internal object HostGeometry {
    const val CONTROL_RADIUS = 6
    const val CARD_RADIUS = 12
    const val DESKTOP_CONTROL_HEIGHT = 44
    const val DESKTOP_ACTION_BUTTON_HEIGHT = 40
    const val ANDROID_TOUCH_TARGET = 48
    const val DESKTOP_TABLE_ROW_HEIGHT = 42

    const val SPACE_XS = 4
    const val SPACE_SM = 8
    const val SPACE_MD = 12
    const val SPACE_LG = 16
    const val SPACE_XL = 24
    const val SPACE_2XL = 32

    const val ELEVATION_FLAT = 0
    const val ELEVATION_RAISED = 1
    const val ELEVATION_OVERLAY = 2
}
