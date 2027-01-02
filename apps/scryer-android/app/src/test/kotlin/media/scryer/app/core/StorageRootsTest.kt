package media.scryer.app.core

import org.junit.Assert.assertEquals
import org.junit.Test

class StorageRootsTest {
    @Test
    fun ownFoldersComeFirstAndNoFolderTwice() {
        val roots = StorageRoots.of(
            ownFolders = listOf("/storage/emulated/0/Android/media/media.scryer.app/"),
            volumes = listOf("/storage/emulated/0", "/storage/1A2B-3C4D", "/storage/emulated/0/"),
        )
        assertEquals(
            listOf("/storage/emulated/0/Android/media/media.scryer.app", "/storage/emulated/0", "/storage/1A2B-3C4D"),
            roots,
        )
    }

    @Test
    fun foldersTheListCannotCarryAreLeftOut() {
        val roots = StorageRoots.of(emptyList(), listOf("relative", "/", "", "/storage/a:b", "/storage/a\nb", "/storage/ok"))
        assertEquals(listOf("/storage/ok"), roots)
        assertEquals("/storage/ok", StorageRoots.encode(roots))
    }

    @Test
    fun theListIsJoinedWithColons() {
        assertEquals("/a:/b/c", StorageRoots.encode(listOf("/a", "/b/c")))
        assertEquals("", StorageRoots.encode(emptyList()))
    }
}
