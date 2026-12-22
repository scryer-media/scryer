package media.scryer.app.core

import java.net.URI
import java.net.URISyntaxException

/** What the web screen does with an address the page wants to go to. */
enum class LinkTarget {
    /** The app's own server: shown in the web screen. */
    SERVER,

    /** Somewhere else: handed to whichever app on the device opens it. */
    OTHER_APP,

    /** Not an address the app will follow. */
    REFUSED,
}

object Origins {
    /** Schemes that name something inside the page or on the device, never another app. */
    private val refused = setOf("file", "content", "javascript", "data", "about", "blob", "intent")

    fun classify(origin: String, target: String): LinkTarget {
        val home = parse(origin) ?: return LinkTarget.REFUSED
        val uri = parse(target) ?: return LinkTarget.REFUSED
        val scheme = uri.scheme?.lowercase() ?: return LinkTarget.REFUSED
        if (scheme in refused) return LinkTarget.REFUSED
        val same = scheme == home.scheme?.lowercase() &&
            uri.host.equals(home.host, ignoreCase = true) &&
            port(uri) == port(home)
        return if (same) LinkTarget.SERVER else LinkTarget.OTHER_APP
    }

    private fun parse(text: String): URI? = try {
        URI(text)
    } catch (_: URISyntaxException) {
        null
    }

    private fun port(uri: URI): Int = when {
        uri.port >= 0 -> uri.port
        uri.scheme.equals("https", ignoreCase = true) -> 443
        uri.scheme.equals("http", ignoreCase = true) -> 80
        else -> -1
    }
}
