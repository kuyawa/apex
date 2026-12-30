package net.kuyawa.apex

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class PermissionGrantsTest {
    @Test
    fun sha256HexMatchesTheKnownAbcDigest() {
        assertEquals(
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            sha256Hex("abc".toByteArray()),
        )
    }

    @Test
    fun grantRoundTripKeepsGrantedAndDeniedChoices() {
        val grant = RememberedPermissionGrant(
            version = "1.0.0",
            sha256 = "a".repeat(64),
            granted = setOf("files"),
        )
        val decoded = decodePermissionGrant(encodePermissionGrant(grant))
        assertNotNull(decoded)
        assertEquals(grant, decoded)
        val permissions = listOf("files", "storage")
        assertEquals(
            mapOf("files" to true, "storage" to false),
            decoded!!.choicesFor("1.0.0", "a".repeat(64), permissions),
        )
    }

    @Test
    fun changedVersionOrChecksumRequiresReview() {
        val grant = RememberedPermissionGrant("1.0.0", "a".repeat(64), setOf("files"))
        val permissions = listOf("files")
        assertNull(grant.choicesFor("1.0.1", "a".repeat(64), permissions))
        assertNull(grant.choicesFor("1.0.0", "b".repeat(64), permissions))
    }

    @Test
    fun malformedGrantIsIgnored() {
        assertNull(decodePermissionGrant("not json"))
        assertNull(decodePermissionGrant("{}"))
        val bad = encodePermissionGrant(
            RememberedPermissionGrant("1.0.0", "a".repeat(64), setOf("files")),
        ).replace("files", "bogus")
        assertTrue(decodePermissionGrant(bad)!!.granted.contains("bogus"))
        assertFalse(decodePermissionGrant("{}") != null)
    }
}
