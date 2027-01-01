package app.freezer.share

import java.math.BigInteger
import java.security.MessageDigest

// The desktop's own seal, byte for byte: crates/rf-sync/src/seal.rs (XChaCha20-Poly1305) and ids.rs (SHA-256 keys).
// Nothing here is invented: the test in app/src/test holds the vectors another implementation produced for the same key.

/// Bytes as lowercase hex, the way the server carries a sealed path.
fun hexOf(bytes: ByteArray): String {
    val out = StringBuilder(bytes.size * 2)
    for (b in bytes) {
        val v = b.toInt() and 0xFF
        out.append("0123456789abcdef"[v ushr 4]).append("0123456789abcdef"[v and 0x0F])
    }
    return out.toString()
}

/// Hex back to bytes; null when a character is not hex or the digits do not make whole bytes.
fun unhex(text: String): ByteArray? {
    val t = text.trim()
    if (t.length % 2 != 0) return null
    val out = ByteArray(t.length / 2)
    for (i in out.indices) {
        val hi = Character.digit(t[i * 2], 16)
        val lo = Character.digit(t[i * 2 + 1], 16)
        if (hi < 0 || lo < 0) return null
        out[i] = ((hi shl 4) or lo).toByte()
    }
    return out
}

fun sha256(vararg parts: ByteArray): ByteArray {
    val h = MessageDigest.getInstance("SHA-256")
    for (p in parts) h.update(p)
    return h.digest()
}

private fun leInt(b: ByteArray, at: Int): Int =
    (b[at].toInt() and 0xFF) or ((b[at + 1].toInt() and 0xFF) shl 8) or
        ((b[at + 2].toInt() and 0xFF) shl 16) or ((b[at + 3].toInt() and 0xFF) shl 24)

private fun leLong(v: Long): ByteArray = ByteArray(8) { i -> ((v ushr (8 * i)) and 0xFF).toByte() }

private fun rotl(v: Int, n: Int): Int = (v shl n) or (v ushr (32 - n))

private fun quarter(s: IntArray, a: Int, b: Int, c: Int, d: Int) {
    s[a] += s[b]; s[d] = rotl(s[d] xor s[a], 16)
    s[c] += s[d]; s[b] = rotl(s[b] xor s[c], 12)
    s[a] += s[b]; s[d] = rotl(s[d] xor s[a], 8)
    s[c] += s[d]; s[b] = rotl(s[b] xor s[c], 7)
}

/// The HChaCha20 subkey: the first 16 bytes of the nonce, run through the block function and cut to its own first and last rows.
private fun hchacha20(key: ByteArray, nonce16: ByteArray): ByteArray {
    val s = IntArray(16)
    s[0] = 0x61707865; s[1] = 0x3320646e; s[2] = 0x79622d32; s[3] = 0x6b206574
    for (i in 0 until 8) s[4 + i] = leInt(key, i * 4)
    for (i in 0 until 4) s[12 + i] = leInt(nonce16, i * 4)
    repeat(10) {
        quarter(s, 0, 4, 8, 12); quarter(s, 1, 5, 9, 13); quarter(s, 2, 6, 10, 14); quarter(s, 3, 7, 11, 15)
        quarter(s, 0, 5, 10, 15); quarter(s, 1, 6, 11, 12); quarter(s, 2, 7, 8, 13); quarter(s, 3, 4, 9, 14)
    }
    val out = ByteArray(32)
    val words = intArrayOf(s[0], s[1], s[2], s[3], s[12], s[13], s[14], s[15])
    for (i in words.indices) {
        out[i * 4] = (words[i] and 0xFF).toByte()
        out[i * 4 + 1] = ((words[i] ushr 8) and 0xFF).toByte()
        out[i * 4 + 2] = ((words[i] ushr 16) and 0xFF).toByte()
        out[i * 4 + 3] = ((words[i] ushr 24) and 0xFF).toByte()
    }
    return out
}

/// One ChaCha20 block: the key and nonce with a counter, twenty rounds, and the result added to what it started from.
private fun chachaBlock(key: ByteArray, counter: Int, nonce12: ByteArray): ByteArray {
    val s = IntArray(16)
    s[0] = 0x61707865; s[1] = 0x3320646e; s[2] = 0x79622d32; s[3] = 0x6b206574
    for (i in 0 until 8) s[4 + i] = leInt(key, i * 4)
    s[12] = counter
    for (i in 0 until 3) s[13 + i] = leInt(nonce12, i * 4)
    val x = s.copyOf()
    repeat(10) {
        quarter(x, 0, 4, 8, 12); quarter(x, 1, 5, 9, 13); quarter(x, 2, 6, 10, 14); quarter(x, 3, 7, 11, 15)
        quarter(x, 0, 5, 10, 15); quarter(x, 1, 6, 11, 12); quarter(x, 2, 7, 8, 13); quarter(x, 3, 4, 9, 14)
    }
    val out = ByteArray(64)
    for (i in 0 until 16) {
        val v = x[i] + s[i]
        out[i * 4] = (v and 0xFF).toByte()
        out[i * 4 + 1] = ((v ushr 8) and 0xFF).toByte()
        out[i * 4 + 2] = ((v ushr 16) and 0xFF).toByte()
        out[i * 4 + 3] = ((v ushr 24) and 0xFF).toByte()
    }
    return out
}

private fun chachaXor(key: ByteArray, counter: Int, nonce12: ByteArray, input: ByteArray): ByteArray {
    val out = ByteArray(input.size)
    var at = 0
    var c = counter
    while (at < input.size) {
        val block = chachaBlock(key, c, nonce12)
        val n = minOf(64, input.size - at)
        for (i in 0 until n) out[at + i] = (input[at + i].toInt() xor block[i].toInt()).toByte()
        at += n
        c++
    }
    return out
}

/// Poly1305 over the whole message: r and s from the one-time key, each 16-byte block taken with its trailing one.
private fun poly1305(oneTimeKey: ByteArray, msg: ByteArray): ByteArray {
    val rBytes = oneTimeKey.copyOfRange(0, 16)
    rBytes[3] = (rBytes[3].toInt() and 15).toByte()
    rBytes[7] = (rBytes[7].toInt() and 15).toByte()
    rBytes[11] = (rBytes[11].toInt() and 15).toByte()
    rBytes[15] = (rBytes[15].toInt() and 15).toByte()
    rBytes[4] = (rBytes[4].toInt() and 252).toByte()
    rBytes[8] = (rBytes[8].toInt() and 252).toByte()
    rBytes[12] = (rBytes[12].toInt() and 252).toByte()
    val r = BigInteger(1, rBytes.reversedArray())
    val s = BigInteger(1, oneTimeKey.copyOfRange(16, 32).reversedArray())
    val p = BigInteger.ONE.shiftLeft(130).subtract(BigInteger.valueOf(5))
    var acc = BigInteger.ZERO
    var at = 0
    while (at < msg.size) {
        val n = minOf(16, msg.size - at)
        val block = ByteArray(n + 1)
        System.arraycopy(msg, at, block, 0, n)
        block[n] = 1
        acc = acc.add(BigInteger(1, block.reversedArray())).multiply(r).mod(p)
        at += 16
    }
    var tag = acc.add(s).mod(BigInteger.ONE.shiftLeft(128))
    val be = tag.toByteArray()
    val out = ByteArray(16)
    val src = if (be.size > 16) be.copyOfRange(be.size - 16, be.size) else be
    for (i in src.indices) out[i] = src[src.size - 1 - i]
    return out
}

/// The bytes Poly1305 reads: the associated data, the ciphertext, both padded to 16, and their lengths.
private fun macData(aad: ByteArray, cipher: ByteArray): ByteArray {
    val padA = (16 - aad.size % 16) % 16
    val padC = (16 - cipher.size % 16) % 16
    val out = ByteArray(aad.size + padA + cipher.size + padC + 16)
    var at = 0
    System.arraycopy(aad, 0, out, at, aad.size); at += aad.size + padA
    System.arraycopy(cipher, 0, out, at, cipher.size); at += cipher.size + padC
    System.arraycopy(leLong(aad.size.toLong()), 0, out, at, 8)
    System.arraycopy(leLong(cipher.size.toLong()), 0, out, at + 8, 8)
    return out
}

/// XChaCha20-Poly1305, the seal the desktop uses: a 24-byte nonce, the file's id as associated data.
object Seal {
    fun seal(key: ByteArray, nonce24: ByteArray, aad: ByteArray, plain: ByteArray): ByteArray {
        val sub = hchacha20(key, nonce24.copyOfRange(0, 16))
        val nonce12 = ByteArray(12)
        System.arraycopy(nonce24, 16, nonce12, 4, 8)
        val oneTime = chachaBlock(sub, 0, nonce12).copyOfRange(0, 32)
        val cipher = chachaXor(sub, 1, nonce12, plain)
        val tag = poly1305(oneTime, macData(aad, cipher))
        return cipher + tag
    }

    /// The plain bytes, or null when the tag does not match: a blob moved to another file, or another key.
    fun open(key: ByteArray, nonce24: ByteArray, aad: ByteArray, sealed: ByteArray): ByteArray? {
        if (sealed.size < 16) return null
        val cipher = sealed.copyOfRange(0, sealed.size - 16)
        val tag = sealed.copyOfRange(sealed.size - 16, sealed.size)
        val sub = hchacha20(key, nonce24.copyOfRange(0, 16))
        val nonce12 = ByteArray(12)
        System.arraycopy(nonce24, 16, nonce12, 4, 8)
        val oneTime = chachaBlock(sub, 0, nonce12).copyOfRange(0, 32)
        val want = poly1305(oneTime, macData(aad, cipher))
        var diff = 0
        for (i in 0 until 16) diff = diff or (want[i].toInt() xor tag[i].toInt())
        if (diff != 0) return null
        return chachaXor(sub, 1, nonce12, cipher)
    }
}
