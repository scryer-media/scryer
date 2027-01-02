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

    /** The address the page goes to when it wants to know where Weaver runs. */
    const val ADDRESS_PATH = "/device/weaver-address"

    /** Where the page is sent with the answer, and the fields that carry it. */
    private const val ADDRESS_ANSWER_PATH = "/setup"
    private const val ADDRESS_ANSWER_STEP = "tv=downloader"
    private const val ADDRESS_FIELD = "weaver_origin"
    private const val ADDRESS_PROBLEM_FIELD = "weaver_problem"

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

    /** Why the page was not told where Weaver runs. The names are what the page reads. */
    enum class AddressProblem {
        /** No Weaver app on this device. */
        NOT_INSTALLED,
        NOT_STARTED,
        NOT_RECOGNISED,

        /** Weaver answered without an address the page could use. */
        NO_ADDRESS,
    }

    /** Whether `target` is the page asking where Weaver runs. */
    fun isAddressRequest(target: String): Boolean {
        val uri = parse(target) ?: return false
        return uri.rawPath == ADDRESS_PATH
    }

    /**
     * The page of this app's server that carries the answer: Weaver's origin
     * when it gave an http or https one, the reason when it did not.
     */
    fun addressAnswer(origin: String, weaverOrigin: String?, problem: AddressProblem?): String {
        val base = "${origin.trimEnd('/')}$ADDRESS_ANSWER_PATH?$ADDRESS_ANSWER_STEP"
        val usable = weaverOrigin?.takeIf { problem == null && isHttpOrigin(it) }
        return if (usable != null) {
            "$base&$ADDRESS_FIELD=${java.net.URLEncoder.encode(usable, Charsets.UTF_8.name())}"
        } else {
            "$base&$ADDRESS_PROBLEM_FIELD=${(problem ?: AddressProblem.NO_ADDRESS).name}"
        }
    }

    /** The reason behind an answer that is not a yes; null for a yes. */
    fun addressProblem(answer: Answer): AddressProblem? = when (answer) {
        Answer.OK -> null
        Answer.NOT_STARTED -> AddressProblem.NOT_STARTED
        Answer.NOT_RECOGNISED -> AddressProblem.NOT_RECOGNISED
        Answer.BACKED_OUT -> AddressProblem.NO_ADDRESS
    }

    private fun isHttpOrigin(text: String): Boolean {
        val uri = parse(text) ?: return false
        val scheme = uri.scheme?.lowercase()
        return (scheme == "http" || scheme == "https") && !uri.host.isNullOrEmpty() &&
            uri.rawUserInfo == null && uri.rawQuery == null && uri.rawFragment == null &&
            uri.rawPath.orEmpty().trimEnd('/').isEmpty()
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
