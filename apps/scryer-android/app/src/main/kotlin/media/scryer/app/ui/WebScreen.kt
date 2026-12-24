package media.scryer.app.ui

import android.annotation.SuppressLint
import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.webkit.CookieManager
import android.webkit.RenderProcessGoneDetail
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.Toast
import androidx.core.net.toUri
import media.scryer.app.BuildConfig
import media.scryer.app.R
import media.scryer.app.core.DeviceSecret
import media.scryer.app.core.LinkTarget
import media.scryer.app.core.Look
import media.scryer.app.core.Origins
import media.scryer.app.core.WeaverLink

/**
 * Scryer's own interface, served by the server on this device. The page
 * stays on that server; any other address goes to the app that opens it,
 * which is how a link into a media player's app leaves Scryer.
 */
class WebScreen(
    context: Context,
    private val origin: String,
    /** What the server was started with: this screen proves itself with it and never signs in. */
    deviceSecret: String?,
    isTv: Boolean,
    /** What the screen shows until the page has drawn. */
    ground: Int,
    /** The page could not be shown: its process ended, or the server stopped answering. */
    private val onLost: () -> Unit,
    /** The page asked to link with Weaver: the address it was going to, and the request in it. */
    private val onWeaverLink: (target: String, query: String) -> Unit,
    /** The page asked where the Weaver app on this device runs. */
    private val onWeaverAddress: () -> Unit,
    /** The page asked for the app's own screen about the server. */
    private val onStatusScreen: () -> Unit,
    /** The colours the page is in, each time it was asked and gave usable ones. */
    private val onLook: (Look) -> Unit,
    /** The page of this server to open at, when the screen comes back after the server restarted. */
    startAt: String? = null,
) {
    val view: WebView = WebView(context)
    private var lost = false

    init {
        view.setBackgroundColor(ground)
        configure(isTv)
        view.webViewClient = Client()
        if (deviceSecret != null) {
            val cookies = CookieManager.getInstance()
            cookies.setAcceptThirdPartyCookies(view, false)
            cookies.setCookie(origin, DeviceSecret.cookie(deviceSecret))
        }
        view.loadUrl(startAt?.takeIf { Origins.classify(origin, it) == LinkTarget.SERVER } ?: origin)
    }

    /** The page being shown, when it is one of this server's. */
    fun address(): String? = view.url?.takeIf { Origins.classify(origin, it) == LinkTarget.SERVER }

    // The page is Scryer's own interface and cannot work without scripts.
    @SuppressLint("SetJavaScriptEnabled")
    private fun configure(isTv: Boolean) {
        view.settings.apply {
            javaScriptEnabled = true
            domStorageEnabled = true
            allowFileAccess = false
            allowContentAccess = false
            setSupportMultipleWindows(false)
            userAgentString = "$userAgentString ScryerAndroid/${BuildConfig.VERSION_NAME}" + if (isTv) " TV" else ""
        }
        view.isFocusable = true
        view.isFocusableInTouchMode = true
    }

    /**
     * The remote's Back. The page is asked first, so a dialog or menu that is
     * open closes and the page stays. Otherwise goes one page back, and calls
     * [onNone] when there is none and the screen should close.
     */
    fun back(onNone: () -> Unit) {
        view.evaluateJavascript(ASK_PAGE_BACK) { used ->
            if (lost || used == "true") return@evaluateJavascript
            if (view.canGoBack()) view.goBack() else onNone()
        }
    }

    /**
     * Asks the page for the colours it is in, and then does [then]. The page
     * cannot tell the app that they changed, so it is asked whenever it has
     * moved to another address and before the app shows anything of its own.
     */
    fun askLook(then: () -> Unit = {}) {
        if (lost) return
        view.evaluateJavascript(ASK_PAGE_LOOK) { answer ->
            if (lost) return@evaluateJavascript
            Look.fromPage(answer)?.let(onLook)
            then()
        }
    }

    fun destroy() {
        lost = true
        view.stopLoading()
        view.destroy()
    }

    private fun lose() {
        if (lost) return
        lost = true
        onLost()
    }

    private inner class Client : WebViewClient() {
        override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
            val target = request.url
            return when (Origins.classify(origin, target.toString())) {
                LinkTarget.SERVER -> {
                    val asksForWeaver = WeaverLink.isAddressRequest(target.toString())
                    if (asksForWeaver) onWeaverAddress()
                    asksForWeaver
                }
                LinkTarget.STATUS_SCREEN -> {
                    onStatusScreen()
                    true
                }
                LinkTarget.OTHER_APP -> {
                    val query = WeaverLink.authorizeQuery(origin, target.toString())
                    if (query != null) onWeaverLink(target.toString(), query) else open(view.context, target)
                    true
                }
                LinkTarget.REFUSED -> true
            }
        }

        override fun onPageFinished(view: WebView, url: String?) = askLook()

        /** Also called when the page moves between its own addresses, which is how a changed look is left behind. */
        override fun doUpdateVisitedHistory(view: WebView, url: String?, isReload: Boolean) = askLook()

        override fun onReceivedError(view: WebView, request: WebResourceRequest, error: WebResourceError) {
            if (request.isForMainFrame) lose()
        }

        override fun onRenderProcessGone(view: WebView, detail: RenderProcessGoneDetail): Boolean {
            lose()
            return true
        }
    }

    /** Shows a page of this app's server. */
    fun show(url: String) {
        if (Origins.classify(origin, url) == LinkTarget.SERVER) view.loadUrl(url)
    }

    /** Hands an address to whichever app on the device opens it. */
    fun openElsewhere(target: String) = open(view.context, target.toUri())

    private fun open(context: Context, target: Uri) {
        val intent = Intent(Intent.ACTION_VIEW, target).addCategory(Intent.CATEGORY_BROWSABLE).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        try {
            context.startActivity(intent)
        } catch (_: ActivityNotFoundException) {
            Toast.makeText(context, R.string.link_no_app, Toast.LENGTH_LONG).show()
        }
    }

    private companion object {
        /** True when the page used the press; a page without the hook says no. */
        const val ASK_PAGE_BACK =
            "(function(){try{return window.scryerRemoteBack?window.scryerRemoteBack()===true:false}catch(e){return false}})()"

        /** The page's colours as [Look.fromPage] reads them; a page without the hook gives none. */
        const val ASK_PAGE_LOOK =
            "(function(){try{return window.scryerLook?window.scryerLook():null}catch(e){return null}})()"
    }
}
