package net.kuyawa.apex

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test

class RecentAppsTest {
    private fun entry(uri: String, name: String = "App", appId: String = "net.kuyawa.test") = RecentApp(
        uri = uri,
        name = name,
        appId = appId,
        version = "0.2.0",
        iconFile = "/tmp/icon.png",
        lastOpenedAt = 1234L,
    )

    @Test
    fun recentAppsRoundTrip() {
        val apps = listOf(
            entry("content://downloads/todo-v2.apx", "ToDo"),
            entry("content://downloads/counter-v2.apx", "Counter"),
        )
        val decoded = decodeRecentApps(encodeRecentApps(apps))
        assertEquals(apps, decoded)
    }

    @Test
    fun recentAppsAreNewestFirstDedupedAndCapped() {
        val start = listOf(entry("content://downloads/a", "A"))
        val same = addRecentApp(start, entry("content://downloads/other-uri", "A2"))
        assertEquals(listOf("content://downloads/other-uri"), same.map { it.uri })
        assertEquals("content://downloads/other-uri", same.first().uri)
        assertEquals("A2", same.first().name)

        var apps = emptyList<RecentApp>()
        for (index in 0 until MAX_RECENT_APPS + 2) {
            apps = addRecentApp(
                apps,
                entry("content://downloads/$index", "App $index", "net.kuyawa.app$index"),
            )
        }
        assertEquals(MAX_RECENT_APPS, apps.size)
        assertEquals("content://downloads/${MAX_RECENT_APPS + 1}", apps.first().uri)
        assertFalse(removeRecentApp(apps, "content://downloads/3").any { it.uri == "content://downloads/3" })
    }

    @Test
    fun malformedOrNonContentRecentsAreIgnored() {
        assertEquals(emptyList<RecentApp>(), decodeRecentApps("not json"))
        val json = encodeRecentApps(
            listOf(entry("https://example.test/app.apx"), entry("content://downloads/ok", "OK"))
        )
        val decoded = decodeRecentApps(json)
        assertEquals(listOf("content://downloads/ok"), decoded.map { it.uri })
        assertEquals("/tmp/icon.png", decoded.first().iconFile)
    }
}
