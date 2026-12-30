package dev.serene.phone

import android.content.Context
import android.graphics.Bitmap
import android.media.ThumbnailUtils
import android.os.Build
import android.provider.MediaStore
import android.util.Size
import java.io.ByteArrayOutputStream
import java.io.File

/**
 * All files of this phone in one list, for the computer's search and its gallery. Android keeps such a list of its own, so no folder is
 * walked. The computer keeps what it got, and asks for it again only when [stamp] is another one.
 */
object Index {
    private val files = MediaStore.Files.getContentUri("external")

    /** Changes with every file that comes, goes or changes. */
    fun stamp(c: Context): String {
        if (Build.VERSION.SDK_INT >= 30) return MediaStore.getExternalVolumeNames(c).sorted().joinToString("-") { v -> MediaStore.getVersion(c, v).filter { it.isLetterOrDigit() } + "." + MediaStore.getGeneration(c, v) }
        return c.contentResolver.query(files, arrayOf("count(*)", "max(date_modified)", "sum(_id)"), null, null, null)?.use { if (it.moveToFirst()) "${it.getLong(0)}.${it.getLong(1)}.${it.getLong(2)}" else null } ?: "0"
    }

    /** The first line is the stamp, each other one a file: "i" a picture, "v" a video, "-" something else, its size, the second it was
     *  changed, the one it was taken, its path. Null: it is what the computer has already ([was]). */
    fun text(c: Context, tree: Tree, was: String?): ByteArray? {
        val stamp = stamp(c)
        if (stamp == was) return null
        val b = StringBuilder(1 shl 20).append(stamp).append('\n')
        val folder = 0x3001 // MTP's word for a folder
        @Suppress("DEPRECATION")
        val what = arrayOf(MediaStore.MediaColumns.DATA, MediaStore.MediaColumns.SIZE, MediaStore.MediaColumns.DATE_MODIFIED, MediaStore.MediaColumns.DATE_TAKEN, MediaStore.Files.FileColumns.MEDIA_TYPE, "format")
        c.contentResolver.query(files, what, null, null, null)?.use { r ->
            while (r.moveToNext()) {
                val path = r.getString(0)?.let { tree.path(it) } ?: continue
                if (r.getInt(5) == folder || !shown(path)) continue
                val kind = when (r.getInt(4)) { MediaStore.Files.FileColumns.MEDIA_TYPE_IMAGE -> 'i'; MediaStore.Files.FileColumns.MEDIA_TYPE_VIDEO -> 'v'; else -> '-' }
                line(b, kind, r.getLong(1), r.getLong(2), r.getLong(3) / 1000, path)
            }
        }
        return b.toString().toByteArray()
    }

    fun line(b: StringBuilder, kind: Char, size: Long, changed: Long, taken: Long, path: String) {
        b.append(kind).append('\t').append(size).append('\t').append(changed).append('\t').append(taken).append('\t').append(path).append('\n')
    }

    /** Hidden files and the apps' own are nobody's to look for; "Android/media" holds what messengers got. */
    fun shown(path: String) = "/." !in path && !path.startsWith("/Android/data/") && !path.startsWith("/Android/obb/") && path.none { it == '\n' || it == '\r' || it == '\t' } && !path.endsWith(Computer.PART)

    /** A small picture of a picture or a video. */
    fun small(f: File): ByteArray? {
        if (!f.isFile) return null
        return try {
            val size = Size(384, 384)
            val b = if (f.extension.lowercase() in videos) ThumbnailUtils.createVideoThumbnail(f, size, null) else ThumbnailUtils.createImageThumbnail(f, size, null)
            ByteArrayOutputStream().also { b.compress(Bitmap.CompressFormat.JPEG, 82, it); b.recycle() }.toByteArray()
        } catch (e: java.io.IOException) { null }
    }

    private val videos = setOf("mp4", "m4v", "mov", "mkv", "webm", "3gp", "3g2", "avi", "ts", "wmv", "flv", "mpg", "mpeg")
}
