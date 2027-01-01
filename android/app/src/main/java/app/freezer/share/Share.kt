package app.freezer.share

import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL

// The shared folder from the phone: the same server, the same ids and the same seal the desktop uses
// (crates/rf-sync: ids.rs, seal.rs, cloudflare.rs, and cloudflare/worker.js for the routes).

/// The address the desktop talks to when the person has not named one: crates/rf-app/src/share_folder.rs, DEFAULT_SERVER.
const val DEFAULT_SERVER = "https://freezer-share.elkhonizy6.workers.dev"

/// One file as the server holds it, with the name opened on this device: the server never sees the name.
data class RemoteFile(
    val id: String,
    val name: String,
    val size: Long,
    val written: Long,
    val device: String,
    val version: Long,
)

/// One machine that has written to the folder.
data class RemoteDevice(val id: String, val files: Int, val written: Long)

/// How the folder looks, chosen where it lives: the desktop's own icon name, a colour, and - when the person picked an image of
/// their own - the image itself, so a phone draws exactly what the desktop shows.
data class FolderLook(val icon: String, val colour: Int?, val image: ByteArray?) {
    override fun equals(other: Any?): Boolean = other is FolderLook && other.icon == icon && other.colour == colour &&
        ((other.image == null && image == null) || (other.image != null && image != null && other.image.contentEquals(image)))
    override fun hashCode(): Int = icon.hashCode() * 31 + (colour ?: 0) + (image?.size ?: 0)
}

/// What one read of the folder answered: its files by name, the machines, how the folder looks, and the error when there was one.
data class FolderView(val files: List<RemoteFile>, val devices: List<RemoteDevice>, val error: String, val look: FolderLook? = null)

/// The path the folder's own appearance lives under: not a file a person sees, and sealed like the rest.
const val LOOK_PATH = ".freezer-appearance"

/// The folder's key: 64 hex characters a person carries, and everything the server is never told.
class FolderKey(private val secret: ByteArray) {

    private fun subkey(purpose: String): ByteArray =
        sha256("freezer-share-v1".toByteArray(), purpose.toByteArray(), secret)

    /// The room's name on the server: 16 bytes of the folder subkey, as hex.
    fun folderId(): String = hexOf(subkey("folder").copyOfRange(0, 16))

    /// The id of a path: the same on every device that holds this key, and meaningless to the server.
    fun idOf(path: String): String {
        val key = subkey("id")
        val digest = sha256(key, path.replace('\\', '/').trim('/').toByteArray())
        return hexOf(digest.copyOfRange(0, 16))
    }

    private fun sealKey(): ByteArray = sha256("freezer-seal-v1".toByteArray(), secret)
    private fun pathKey(): ByteArray = sha256("freezer-path-v1".toByteArray(), secret)

    private fun blobNonce(id: String, version: Long): ByteArray {
        val v = ByteArray(8) { i -> ((version ushr (8 * i)) and 0xFF).toByte() }
        return sha256("freezer-nonce-v1".toByteArray(), id.toByteArray(), v).copyOfRange(0, 24)
    }

    private fun pathNonce(id: String): ByteArray =
        sha256("freezer-pathnonce-v1".toByteArray(), id.toByteArray()).copyOfRange(0, 24)

    fun sealBlob(id: String, version: Long, plain: ByteArray): ByteArray =
        Seal.seal(sealKey(), blobNonce(id, version), id.toByteArray(), plain)

    fun openBlob(id: String, version: Long, sealed: ByteArray): ByteArray? =
        Seal.open(sealKey(), blobNonce(id, version), id.toByteArray(), sealed)

    fun sealPath(id: String, path: String): String =
        hexOf(Seal.seal(pathKey(), pathNonce(id), id.toByteArray(), path.toByteArray()))

    fun openPath(id: String, sealedHex: String): String? {
        val sealed = unhex(sealedHex) ?: return null
        val plain = Seal.open(pathKey(), pathNonce(id), id.toByteArray(), sealed) ?: return null
        return String(plain, Charsets.UTF_8)
    }

    companion object {
        /// A code a person typed or a camera read: 64 hex characters, with or without the groups' dashes.
        fun fromCode(code: String): FolderKey? {
            val hex = code.filter { it.isLetterOrDigit() }
            if (hex.length != 64) return null
            val bytes = unhex(hex) ?: return null
            return FolderKey(bytes)
        }
    }
}

/// The server's routes, as cloudflare/worker.js answers them.
object ShareClient {

    private fun open(url: String, method: String): HttpURLConnection {
        val conn = URL(url).openConnection() as HttpURLConnection
        conn.requestMethod = method
        conn.connectTimeout = 15000
        conn.readTimeout = 20000
        return conn
    }

    /// One read of the folder: every file with its name opened, and the machines that wrote them.
    fun index(server: String, folder: FolderKey): FolderView {
        val base = server.trimEnd('/')
        val url = "$base/f/${folder.folderId()}/index"
        return try {
            val conn = open(url, "GET")
            val body = conn.inputStream.bufferedReader().use { it.readText() }
            val entries = JSONObject(body).getJSONArray("entries")
            val files = ArrayList<RemoteFile>()
            val devices = LinkedHashMap<String, RemoteDevice>()
            var lookEntry: RemoteFile? = null
            for (i in 0 until entries.length()) {
                val e = entries.getJSONObject(i)
                val id = e.optString("id")
                val name = folder.openPath(id, e.optString("path")) ?: id
                val file = RemoteFile(
                    id = id,
                    name = name,
                    size = e.optLong("size"),
                    written = e.optLong("written"),
                    device = e.optString("device"),
                    version = e.optLong("version", 1),
                )
                if (name == LOOK_PATH) {
                    // the folder's appearance, not one of its files
                    lookEntry = file
                    continue
                }
                files.add(file)
                val seen = devices[file.device]
                devices[file.device] = if (seen == null) {
                    RemoteDevice(file.device, 1, file.written)
                } else {
                    RemoteDevice(file.device, seen.files + 1, maxOf(seen.written, file.written))
                }
            }
            val look = lookEntry?.let { readLook(server, folder, it) }
            FolderView(files.sortedByDescending { it.written }, devices.values.sortedByDescending { it.written }, "", look)
        } catch (e: Exception) {
            FolderView(emptyList(), emptyList(), "err_server")
        }
    }

    /// The folder's appearance as the machine that chose it wrote it: {"icon": ..., "color": "#RRGGBB", "image": "<base64>"}.
    private fun readLook(server: String, folder: FolderKey, entry: RemoteFile): FolderLook? {
        val sealed = blob(server, folder, entry.id) ?: return null
        val plain = folder.openBlob(entry.id, entry.version, sealed) ?: return null
        return try {
            val json = JSONObject(String(plain, Charsets.UTF_8))
            val colour = json.optString("color").trim().removePrefix("#").takeIf { it.length == 6 }
                ?.toIntOrNull(16)?.let { 0xFF000000.toInt() or it }
            val image = json.optString("image").takeIf { it.isNotEmpty() }?.let { b64 ->
                try { android.util.Base64.decode(b64, android.util.Base64.DEFAULT) } catch (e: Exception) { null }
            }
            FolderLook(json.optString("icon"), colour, image)
        } catch (e: Exception) {
            null
        }
    }

    /// The sealed bytes of one file, as the server holds them.
    fun blob(server: String, folder: FolderKey, id: String): ByteArray? = try {
        val conn = open("${server.trimEnd('/')}/f/${folder.folderId()}/blob/$id", "GET")
        conn.inputStream.use { it.readBytes() }
    } catch (e: Exception) {
        null
    }

    /// One file up, sealed, with the version the server is about to give it.
    fun put(server: String, folder: FolderKey, id: String, version: Long, sealed: ByteArray, sealedPath: String, device: String, written: Long): Boolean = try {
        val conn = open("${server.trimEnd('/')}/f/${folder.folderId()}/blob/$id", "PUT")
        conn.doOutput = true
        conn.setRequestProperty("content-type", "application/octet-stream")
        conn.setRequestProperty("x-device", device)
        conn.setRequestProperty("x-written", written.toString())
        conn.setRequestProperty("x-path", sealedPath)
        conn.outputStream.use { it.write(sealed) }
        conn.responseCode in 200..299
    } catch (e: Exception) {
        false
    }

    /// One file gone, from the server and from every device that syncs with it.
    fun delete(server: String, folder: FolderKey, id: String): Boolean = try {
        val conn = open("${server.trimEnd('/')}/f/${folder.folderId()}/blob/$id", "DELETE")
        conn.responseCode in 200..299
    } catch (e: Exception) {
        false
    }

    /// A file the phone has, into the folder: the id comes from its path, the version from what the server holds now.
    fun upload(server: String, folder: FolderKey, path: String, bytes: ByteArray, device: String, written: Long): Boolean {
        val id = folder.idOf(path)
        val view = index(server, folder)
        val current = view.files.firstOrNull { it.id == id }
        val version = (current?.version ?: 0L) + 1L
        val sealed = folder.sealBlob(id, version, bytes)
        return put(server, folder, id, version, sealed, folder.sealPath(id, path), device, written)
    }

    /// A file that is already in the folder, under a new name: the bytes come down, open, and go up under the new path.
    fun rename(server: String, folder: FolderKey, from: RemoteFile, to: String, device: String, written: Long): Boolean {
        val sealed = blob(server, folder, from.id) ?: return false
        val plain = folder.openBlob(from.id, from.version, sealed) ?: return false
        if (!upload(server, folder, to, plain, device, written)) return false
        return delete(server, folder, from.id)
    }
}
