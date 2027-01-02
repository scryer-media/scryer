package media.scryer.app.core

/**
 * The folders the server's folder browser starts from. Android lets an app
 * list neither the top of the filesystem nor the folders above a volume, so
 * the server is told where the volumes are.
 */
object StorageRoots {
    /** The server reads the list from this variable. */
    const val ENVIRONMENT = "SCRYER_ANDROID_STORAGE_ROOTS"

    private const val SEPARATOR = ':'

    /** Scryer's own folders first, then each volume, no folder twice. */
    fun of(ownFolders: List<String>, volumes: List<String>): List<String> {
        val seen = LinkedHashSet<String>()
        for (path in ownFolders + volumes) {
            val trimmed = path.trimEnd('/')
            if (usable(trimmed)) seen += trimmed
        }
        return seen.toList()
    }

    fun encode(roots: List<String>): String = roots.filter(::usable).joinToString(SEPARATOR.toString())

    /** Absolute, and free of the characters the list is split on. */
    private fun usable(path: String): Boolean =
        path.startsWith('/') && path.length > 1 && SEPARATOR !in path && '\n' !in path && '\u0000' !in path
}
