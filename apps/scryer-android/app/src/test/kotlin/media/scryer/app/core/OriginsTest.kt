package media.scryer.app.core

import org.junit.Assert.assertEquals
import org.junit.Test

class OriginsTest {
    private val origin = "http://127.0.0.1:8080"

    @Test
    fun pagesOfTheServerStayInTheWebScreen() {
        assertEquals(LinkTarget.SERVER, Origins.classify(origin, "http://127.0.0.1:8080/movies/12?tab=files"))
        assertEquals(LinkTarget.SERVER, Origins.classify(origin, "HTTP://127.0.0.1:8080/"))
    }

    @Test
    fun thePageOpensTheAppsScreenAboutTheServer() {
        assertEquals(LinkTarget.STATUS_SCREEN, Origins.classify(origin, "http://127.0.0.1:8080/device/server"))
        // Only this address, and only on the app's own server.
        assertEquals(LinkTarget.SERVER, Origins.classify(origin, "http://127.0.0.1:8080/device/server/more"))
        assertEquals(LinkTarget.SERVER, Origins.classify(origin, "http://127.0.0.1:8080/device/weaver-address"))
        assertEquals(LinkTarget.OTHER_APP, Origins.classify(origin, "http://127.0.0.1:8096/device/server"))
    }

    @Test
    fun anotherPortOrHostLeavesTheApp() {
        assertEquals(LinkTarget.OTHER_APP, Origins.classify(origin, "http://127.0.0.1:8096/web/index.html"))
        assertEquals(LinkTarget.OTHER_APP, Origins.classify(origin, "https://app.plex.tv/desktop/"))
        assertEquals(LinkTarget.OTHER_APP, Origins.classify(origin, "http://127.0.0.1.example.com:8080/"))
    }

    @Test
    fun anAppLinkLeavesTheApp() {
        assertEquals(LinkTarget.OTHER_APP, Origins.classify(origin, "plex://server/abc/details"))
    }

    @Test
    fun addressesInsideThePageOrTheDeviceAreRefused() {
        for (target in listOf("file:///sdcard/a.html", "content://media/1", "javascript:alert(1)", "data:text/html,hi", "intent://x#Intent;end", "not a url")) {
            assertEquals(target, LinkTarget.REFUSED, Origins.classify(origin, target))
        }
    }
}
