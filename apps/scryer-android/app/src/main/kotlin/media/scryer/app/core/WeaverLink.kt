package media.scryer.app.core

import java.net.URI
import java.net.URISyntaxException
import java.net.URLDecoder

/**
 * Linking Scryer with the Weaver app on the same device.
 *
 * Scryer's page starts a link by going to Weaver's authorize address.
 * Weaver's own pages belong to its app, which has no sign-in to offer this
 * one, so the request is handed to that app instead: it asks the person, and
 * answers with the address the page goes to next.
 */
object WeaverLink {
    const val PACKAGE = "media.scryer.weaver"
    const val ACTION = "media.scryer.weaver.action.LINK"
    const val EXTRA_AUTHORIZE_QUERY = "media.scryer.weaver.extra.AUTHORIZE_QUERY"
    const val EXTRA_ORIGIN = "media.scryer.weaver.extra.ORIGIN"
    const val EXTRA_REDIRECT_URL = "media.scryer.weaver.extra.REDIRECT_URL"

    /** The longest request Weaver reads. */
    const val MAX_QUERY_BYTES = 4096

    private const val AUTHORIZE_PATH = "/oauth/authorize"
    private const val REDIRECT_FIELD = "redirect_uri"

    /** How the Weaver app answered. */
    enum class Answer {
        OK,

        /** The person backed out. */
        BACKED_OUT,

        /** Weaver does not take requests from this copy of Scryer. */
        NOT_RECOGNISED,

        /** Weaver's server is not running. */
        NOT_STARTED,

        ;

        companion object {
            /** Android's result codes: OK is -1, cancelled 0, and Weaver's own start at 1. */
            fun of(resultCode: Int): Answer = when (resultCode) {
                -1 -> OK
                1 -> NOT_RECOGNISED
                2 -> NOT_STARTED
                else -> BACKED_OUT
            }
        }
    }

    /**
     * The request in `target` when it is an authorize address Weaver would
     * read whose answer comes back to the server at `origin`; null otherwise.
     */
    fun authorizeQuery(origin: String, target: String): String? {
        val uri = parse(target) ?: return null
        val scheme = uri.scheme?.lowercase()
        if (scheme != "http" && scheme != "https") return null
        if (uri.rawPath != AUTHORIZE_PATH || uri.rawUserInfo != null) return null
        val query = uri.rawQuery ?: return null
        if (query.isEmpty() || query.toByteArray(Charsets.UTF_8).size > MAX_QUERY_BYTES) return null
        val redirect = redirectOf(query) ?: return null
        if (Origins.classify(origin, redirect) != LinkTarget.SERVER) return null
        return query
    }

    /** Whether `target` is on the server Weaver says it runs at `weaverOrigin`. */
    fun isAt(weaverOrigin: String, target: String): Boolean =
        Origins.classify(weaverOrigin, target) == LinkTarget.SERVER

    /**
     * Whether `answer` is where the request in `query` said to come back to:
     * the same address on this app's server, whatever query Weaver gave it.
     */
    fun isAnswerTo(origin: String, query: String, answer: String): Boolean {
        val asked = redirectOf(query)?.let(::parse) ?: return false
        val given = parse(answer) ?: return false
        if (given.rawUserInfo != null || given.rawFragment != null) return false
        return Origins.classify(origin, answer) == LinkTarget.SERVER &&
            Origins.classify(asked.toString(), answer) == LinkTarget.SERVER &&
            given.rawPath.orEmpty().ifEmpty { "/" } == asked.rawPath.orEmpty().ifEmpty { "/" }
    }

    /** The one redirect address a request names. */
    private fun redirectOf(query: String): String? {
        val values = query.split('&').mapNotNull { field ->
            if (decode(field.substringBefore('=')) != REDIRECT_FIELD) return@mapNotNull null
            decode(field.substringAfter('=', "")) ?: return null
        }
        return values.singleOrNull()
    }

    private fun decode(text: String): String? = try {
        URLDecoder.decode(text, Charsets.UTF_8.name())
    } catch (_: IllegalArgumentException) {
        null
    }

    private fun parse(text: String): URI? = try {
        URI(text)
    } catch (_: URISyntaxException) {
        null
    }
}
