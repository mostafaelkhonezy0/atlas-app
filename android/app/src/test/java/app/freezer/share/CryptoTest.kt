package app.freezer.share

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Test

/// The seal, against the bytes another implementation produced for the same key: crates/rf-sync/src/seal.rs and ids.rs.
/// If these change, the phone stops reading the desktop's folder.
class CryptoTest {

    private val folder = FolderKey(ByteArray(32) { 7 })
    private val id = "118f07dbb9621d9bac0aff6f356441a8"
    private val path = "Photos/2026/holiday.jpg"

    @Test
    fun theRoomAndTheFileHaveTheDesktopNames() {
        assertEquals("053dbfc8faff00ff7e9e465c46a25eba", folder.folderId())
        assertEquals(id, folder.idOf(path))
    }

    @Test
    fun aFileSealedHereIsTheFileTheDesktopSeals() {
        val sealed = folder.sealBlob(id, 1, "holiday photo".toByteArray())
        assertEquals("b64f9e6ba22d46df3fb308c7bfabc0f40ff7736f0fadd8c0bfdbd94c74", hexOf(sealed))
        assertEquals("holiday photo", String(folder.openBlob(id, 1, sealed)!!, Charsets.UTF_8))
    }

    @Test
    fun aPathSealedHereIsThePathTheDesktopSeals() {
        assertEquals(
            "03bfe8fcd12e1a2fc4f2f1b3842d132dd3f50913343ca6c82a0a066e1ad436ec0eb3722c6b575a",
            folder.sealPath(id, path),
        )
        assertEquals(path, folder.openPath(id, folder.sealPath(id, path)))
    }

    @Test
    fun anotherKeyCannotOpenIt() {
        val other = FolderKey(ByteArray(32) { 4 })
        val sealed = folder.sealBlob(id, 1, "secret".toByteArray())
        assertNull(other.openBlob(id, 1, sealed))
    }

    @Test
    fun aCodeIsTheKey() {
        assertNotNull(FolderKey.fromCode("0707070707070707-0707070707070707-0707070707070707-0707070707070707"))
        assertNull(FolderKey.fromCode("0707"))
    }
}
