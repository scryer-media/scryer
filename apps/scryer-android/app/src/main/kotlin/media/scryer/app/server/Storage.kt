package media.scryer.app.server

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Environment
import android.os.storage.StorageManager
import android.provider.Settings
import media.scryer.app.core.StorageRoots

/** What Android lets Scryer reach outside its private data. */
enum class StorageAccess {
    /** Every folder on the device and on the drives plugged into it. */
    ALL_FILES,

    /** Only the folders Android gives the app, which it deletes on uninstall. */
    OWN_FOLDER,
}

object Storage {
    fun access(): StorageAccess =
        if (Environment.isExternalStorageManager()) StorageAccess.ALL_FILES else StorageAccess.OWN_FOLDER

    /** Scryer's own folder on each mounted volume, then the volumes themselves. */
    fun roots(context: Context): List<String> {
        @Suppress("DEPRECATION") // The one app folder a media scanner and other apps can read.
        val own = context.externalMediaDirs.filterNotNull().map { it.path }
        val volumes = context.getSystemService(StorageManager::class.java)
            ?.storageVolumes
            .orEmpty()
            .filter { it.state == Environment.MEDIA_MOUNTED }
            .mapNotNull { it.directory?.path }
        return StorageRoots.of(own, volumes)
    }

    /**
     * The system screens that grant the access, best first: Scryer's own
     * entry, then the list of apps. A device may have neither.
     */
    fun settingsIntents(context: Context): List<Intent> = listOf(
        Intent(Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION, Uri.fromParts("package", context.packageName, null)),
        Intent(Settings.ACTION_MANAGE_ALL_FILES_ACCESS_PERMISSION),
    )
}
