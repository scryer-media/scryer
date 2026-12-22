package media.scryer.app.debug

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.os.Build
import android.os.Environment
import android.os.storage.StorageManager
import android.system.ErrnoException
import android.system.Os
import android.system.OsConstants
import android.util.Log
import java.io.File
import java.io.IOException

/**
 * Reports what this app may do on each storage volume with the permissions
 * it holds: which folders it can create and write in, and whether hard links
 * and renames work there. Everything it creates sits in a `ScryerProbe`
 * folder that it makes itself and removes again, unless `--ez keep true`
 * asks for one marker file to stay so a later uninstall can be checked. A
 * marker found from an earlier install is read, changed and removed first.
 */
class StorageProbeReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val keep = intent.getBooleanExtra("keep", false)
        val only = intent.getStringExtra("root")
        val pending = goAsync()
        Thread({
            try {
                probe(context.applicationContext, keep, only)
            } finally {
                pending.finish()
            }
        }, "scryer-probe").start()
    }

    /**
     * Every volume is described without writing anything. Files are created
     * only on the primary volume, or on the one volume `--es root <path>`
     * names, so a network share or another drive is never written to unasked.
     */
    private fun probe(context: Context, keep: Boolean, only: String?) {
        say("android ${Build.VERSION.RELEASE} api ${Build.VERSION.SDK_INT} model ${Build.MODEL}")
        say("all files access: ${Build.VERSION.SDK_INT >= Build.VERSION_CODES.R && Environment.isExternalStorageManager()}")
        val manager = context.getSystemService(StorageManager::class.java)
        @Suppress("DEPRECATION")
        val mediaDirs = context.externalMediaDirs.filterNotNull()
        say("app media folders: " + mediaDirs.joinToString { it.path })
        for (volume in manager.storageVolumes) {
            val root = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) volume.directory else null
            say("volume '${volume.getDescription(context)}' state=${volume.state} removable=${volume.isRemovable} primary=${volume.isPrimary} uuid=${volume.uuid} root=$root")
            if (root == null) continue
            say("  can read=${root.canRead()} can write=${root.canWrite()} entries=${root.list()?.size} total bytes=${root.totalSpace}")
            val chosen = if (only != null) root.path == only else volume.isPrimary
            if (!chosen) continue
            val media = mediaDirs.firstOrNull { it.path.startsWith(root.path + "/") }
            if (media != null) folder("  app media folder", File(media, FOLDER), keep = false)
            for (shared in listOf("Movies", "Documents", "Download", "Scryer")) {
                folder("  $shared", File(File(root, shared), FOLDER), keep)
            }
        }
        say("done")
    }

    private fun folder(label: String, dir: File, keep: Boolean) {
        if (!dir.isDirectory && !dir.mkdirs()) {
            say("$label: cannot create ${dir.path}")
            return
        }
        val results = ArrayList<String>()
        // A marker an earlier install left: what a reinstalled app may still do with its old library.
        val marker = File(dir, "keep.mkv")
        if (marker.exists()) {
            results += "earlier marker read=" + attempt { marker.readText() }
            results += "earlier marker append=" + attempt { marker.appendText("again") }
            results += "earlier marker rename=" + attempt { Os.rename(marker.path, File(dir, "kept.mkv").path) }
            results += "earlier marker delete=" + attempt { if (!File(dir, "kept.mkv").delete() && !marker.delete()) throw IOException("delete refused") }
        }
        results += "list=" + attempt { if (dir.list() == null) throw IOException("list refused") }
        val video = File(dir, "a.mkv")
        for (name in listOf("a.mkv", "a.nfo", "a.srt", "a.jpg")) {
            results += "write $name=" + attempt { File(dir, name).writeText("probe") }
        }
        val link = File(dir, "link.mkv")
        results += "hardlink=" + attempt { Os.link(video.path, link.path) }
        val renamed = File(dir, "b.mkv")
        results += "rename=" + attempt { Os.rename(video.path, renamed.path) }
        val sub = File(dir, "Season 01")
        results += "subfolder=" + attempt { if (!sub.isDirectory && !sub.mkdirs()) throw IOException("mkdirs refused") }
        results += "rename into subfolder=" + attempt { Os.rename(renamed.path, File(sub, "b.mkv").path) }
        say("$label: " + results.joinToString(", "))
        for (file in listOf(File(sub, "b.mkv"), renamed, video, link, File(dir, "a.nfo"), File(dir, "a.srt"), File(dir, "a.jpg"))) file.delete()
        sub.delete()
        if (keep) {
            say("$label: left ${File(dir, "keep.mkv").path}: " + attempt { File(dir, "keep.mkv").writeText("probe") })
        } else {
            dir.delete()
        }
    }

    private fun attempt(action: () -> Unit): String = try {
        action()
        "ok"
    } catch (error: ErrnoException) {
        OsConstants.errnoName(error.errno) ?: "errno ${error.errno}"
    } catch (error: IOException) {
        "refused (${error.message})"
    } catch (_: SecurityException) {
        "refused (security)"
    }

    private fun say(line: String) {
        Log.i(TAG, line)
    }

    private companion object {
        const val TAG = "ScryerProbe"
        const val FOLDER = "ScryerProbe"
    }
}
