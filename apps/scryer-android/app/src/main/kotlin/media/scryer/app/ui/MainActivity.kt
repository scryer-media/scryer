package media.scryer.app.ui

import android.content.ActivityNotFoundException
import android.content.Intent
import android.os.Bundle
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.Toast
import androidx.activity.ComponentActivity
import androidx.activity.OnBackPressedCallback
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.graphics.drawable.toDrawable
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.updatePadding
import media.scryer.app.R
import media.scryer.app.ScryerApplication
import media.scryer.app.core.Look
import media.scryer.app.core.WeaverLink
import media.scryer.app.server.ScryerService
import media.scryer.app.server.ServerModel
import media.scryer.app.server.ServerState
import media.scryer.app.server.Storage
import media.scryer.app.server.StorageAccess

/**
 * The app's one window. It shows the welcome screen once, then the server's
 * status, and Scryer's own interface on top of that while the server answers.
 * On a television the interface is the app: Back at its first page leaves for
 * the launcher, and the status is opened from the interface's settings.
 */
class MainActivity : ComponentActivity() {
    private lateinit var app: ScryerApplication
    private lateinit var kit: Kit
    private lateinit var root: FrameLayout
    private var web: WebScreen? = null

    /** Scryer's interface opens by itself the first time the server answers, and not again after the person leaves it. */
    private var openedOnce = false
    private var reopenWhenReady = false

    /** The page that was open when the server went away, so that a restart returns to it. */
    private var reopenAt: String? = null

    /** The status screen, opened from the page; the page is kept as it was behind it. */
    private var statusOpen = false

    /** The storage screen, opened again from the status screen. */
    private var storageOpen = false

    /** Set when the device turned out to have no screen that grants the access. */
    private var noStorageSetting = false

    /** A link with Weaver the page asked for, until the Weaver app has answered. */
    private var weaverLink: PendingWeaverLink? = null
    private val weaverOrigin = registerForActivityResult(ActivityResultContracts.StartActivityForResult()) { result ->
        weaverSaidWhereItRuns(WeaverLink.Answer.of(result.resultCode), result.data?.getStringExtra(WeaverLink.EXTRA_ORIGIN))
    }
    private val weaverAddress = registerForActivityResult(ActivityResultContracts.StartActivityForResult()) { result ->
        val answer = WeaverLink.Answer.of(result.resultCode)
        tellPageWhereWeaverRuns(result.data?.getStringExtra(WeaverLink.EXTRA_ORIGIN), WeaverLink.addressProblem(answer))
    }
    private val weaverConsent = registerForActivityResult(ActivityResultContracts.StartActivityForResult()) { result ->
        weaverAnswered(WeaverLink.Answer.of(result.resultCode), result.data?.getStringExtra(WeaverLink.EXTRA_REDIRECT_URL))
    }

    private val listener = ServerModel.Listener(::render)
    private val leaveStorage = object : OnBackPressedCallback(false) {
        override fun handleOnBackPressed() = closeStorage()
    }
    private val leaveWeb = object : OnBackPressedCallback(false) {
        override fun handleOnBackPressed() {
            val page = web
            when {
                page == null -> isEnabled = false
                statusOpen -> returnToPage(page)
                else -> page.back(::leavePage)
            }
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        app = ScryerApplication.of(this)
        root = FrameLayout(this)
        ViewCompat.setOnApplyWindowInsetsListener(root) { view, insets ->
            val bars = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout() or WindowInsetsCompat.Type.ime())
            view.updatePadding(left = bars.left, top = bars.top, right = bars.right, bottom = bars.bottom)
            WindowInsetsCompat.CONSUMED
        }
        setContentView(root)
        paint(app.settings.look)
        onBackPressedDispatcher.addCallback(this, leaveWeb)
        onBackPressedDispatcher.addCallback(this, leaveStorage)
    }

    override fun onStart() {
        super.onStart()
        val state = app.model.state
        if (app.settings.firstRunDone && app.settings.wantsRunning && !state.running) ScryerService.start(this)
        if (state.ready) ScryerService.probe(this)
        app.model.observe(listener)
    }

    override fun onResume() {
        super.onResume()
        // The system's access panel only covers this window, so the answer
        // given there is read here and not when the window starts.
        if (!app.settings.storageDecided || storageOpen) render(app.model.state)
    }

    override fun onPause() {
        // The last look the page had is the one the app opens in next time.
        web?.askLook()
        super.onPause()
    }

    override fun onStop() {
        app.model.forget(listener)
        super.onStop()
    }

    override fun onDestroy() {
        web?.destroy()
        web = null
        super.onDestroy()
    }

    /** Puts the window and the parts for the app's own screens in these colours. */
    private fun paint(look: Look) {
        kit = Kit(this, look)
        root.setBackgroundColor(look.ground)
        window.setBackgroundDrawable(look.ground.toDrawable())
        WindowCompat.getInsetsController(window, root).apply {
            isAppearanceLightStatusBars = look.isLight
            isAppearanceLightNavigationBars = look.isLight
        }
    }

    /** The page is in these colours now. */
    private fun follow(look: Look) {
        if (look == kit.look) return
        app.settings.look = look
        paint(look)
        web?.view?.setBackgroundColor(look.ground)
        if (statusOpen) render(app.model.state)
    }

    private fun render(state: ServerState) {
        if (!app.settings.firstRunDone) {
            show(Screens.welcome(kit, ::finishWelcome), Screens.KEY_START)
            return
        }
        if (!app.settings.storageDecided || storageOpen) {
            val access = Storage.access()
            show(
                Screens.storage(
                    kit,
                    access,
                    canAsk = !noStorageSetting,
                    onAllow = ::askForStorage,
                    onDone = ::closeStorage,
                ),
                when (access) {
                    StorageAccess.ALL_FILES -> Screens.KEY_CONTINUE
                    StorageAccess.OWN_FOLDER -> Screens.KEY_ALLOW
                },
            )
            return
        }
        val page = web
        if (page != null && !(state.ready && statusOpen)) {
            if (state.ready) return
            // The server went away under the page; show the page again when it is back.
            reopenWhenReady = true
            reopenAt = page.address()
            closeWeb()
            return
        }
        if (state.ready && (!openedOnce || reopenWhenReady)) {
            openWeb(state)
            return
        }
        val focused = root.findFocus()?.tag as? String
        show(
            Screens.status(
                kit,
                state,
                startOnBoot = app.settings.startOnBoot,
                access = Storage.access(),
                onStorage = {
                    storageOpen = true
                    leaveStorage.isEnabled = true
                    render(app.model.state)
                },
                onOpen = { web?.let(::returnToPage) ?: openWeb(app.model.state) },
                onStart = { ScryerService.start(this) },
                onStop = { ScryerService.stop(this) },
                onToggleBoot = {
                    app.settings.startOnBoot = !app.settings.startOnBoot
                    render(app.model.state)
                },
            ),
            focused ?: Screens.KEY_OPEN,
        )
    }

    private fun finishWelcome() {
        app.settings.firstRunDone = true
        ScryerService.start(this)
        render(app.model.state)
    }

    /** Opens the system screen that grants the access. The answer is read when this window comes back. */
    private fun askForStorage() {
        for (intent in Storage.settingsIntents(this)) {
            try {
                startActivity(intent)
                return
            } catch (_: ActivityNotFoundException) {
                // Try the next screen.
            }
        }
        noStorageSetting = true
        render(app.model.state)
    }

    private fun closeStorage() {
        app.settings.storageDecided = true
        storageOpen = false
        leaveStorage.isEnabled = false
        render(app.model.state)
    }

    private fun openWeb(state: ServerState) {
        val origin = state.origin ?: return
        if (!state.ready) return
        openedOnce = true
        reopenWhenReady = false
        val screen = WebScreen(this, origin, app.model.deviceSecret, app.isTv, kit.look.ground, onLost = ::closeWeb, onWeaverLink = ::linkWeaver, onWeaverAddress = ::askWeaverWhereItRuns, onStatusScreen = ::openStatus, onLook = ::follow, startAt = reopenAt)
        reopenAt = null
        web = screen
        leaveWeb.isEnabled = true
        returnToPage(screen)
    }

    /** Puts the page in the window, as it was left. */
    private fun returnToPage(screen: WebScreen) {
        statusOpen = false
        root.removeAllViews()
        root.addView(screen.view, ViewGroup.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        screen.view.requestFocus()
    }

    /** The page asked for the server's status: shown over it until Back or Open. */
    private fun openStatus() {
        val page = web ?: return
        page.askLook {
            if (web !== page) return@askLook
            statusOpen = true
            render(app.model.state)
        }
    }

    /** Back at the page's first screen. On a television that leaves the app; the server and the page stay. */
    private fun leavePage() {
        if (app.isTv) moveTaskToBack(true) else closeWeb()
    }

    /** The page wants Weaver's address, so that nobody has to type it. */
    private fun askWeaverWhereItRuns() {
        try {
            weaverAddress.launch(Intent(WeaverLink.ACTION).setPackage(WeaverLink.PACKAGE))
        } catch (_: ActivityNotFoundException) {
            tellPageWhereWeaverRuns(null, WeaverLink.AddressProblem.NOT_INSTALLED)
        }
    }

    private fun tellPageWhereWeaverRuns(weaverOrigin: String?, problem: WeaverLink.AddressProblem?) {
        val origin = app.model.state.origin ?: return
        web?.show(WeaverLink.addressAnswer(origin, weaverOrigin, problem))
    }

    /**
     * The page is on its way to an authorize address. Weaver is first asked
     * where its server runs: only a request for that server is handed to it.
     */
    private fun linkWeaver(target: String, query: String) {
        val origin = app.model.state.origin ?: return
        weaverLink = PendingWeaverLink(origin, target, query)
        try {
            weaverOrigin.launch(Intent(WeaverLink.ACTION).setPackage(WeaverLink.PACKAGE))
        } catch (_: ActivityNotFoundException) {
            // No Weaver app here: the address is for a Weaver somewhere else.
            weaverLink = null
            web?.openElsewhere(target)
        }
    }

    private fun weaverSaidWhereItRuns(answer: WeaverLink.Answer, origin: String?) {
        val link = weaverLink ?: return
        if (answer == WeaverLink.Answer.OK && origin != null && WeaverLink.isAt(origin, link.target)) {
            try {
                weaverConsent.launch(
                    Intent(WeaverLink.ACTION).setPackage(WeaverLink.PACKAGE).putExtra(WeaverLink.EXTRA_AUTHORIZE_QUERY, link.query),
                )
                return
            } catch (_: ActivityNotFoundException) {
                // Weaver went away between the two questions.
            }
        }
        weaverLink = null
        when (answer) {
            // Weaver runs, at another address than the page asked for.
            WeaverLink.Answer.OK -> web?.openElsewhere(link.target)
            else -> explain(answer)
        }
    }

    private fun weaverAnswered(answer: WeaverLink.Answer, redirectUrl: String?) {
        val link = weaverLink ?: return
        weaverLink = null
        if (answer != WeaverLink.Answer.OK) {
            explain(answer)
            return
        }
        if (redirectUrl == null || !WeaverLink.isAnswerTo(link.origin, link.query, redirectUrl)) return
        if (app.model.state.origin == link.origin) web?.show(redirectUrl)
    }

    private fun explain(answer: WeaverLink.Answer) {
        val text = when (answer) {
            WeaverLink.Answer.NOT_RECOGNISED -> R.string.weaver_link_not_recognised
            WeaverLink.Answer.NOT_STARTED -> R.string.weaver_link_not_started
            WeaverLink.Answer.OK, WeaverLink.Answer.BACKED_OUT -> return
        }
        Toast.makeText(this, text, Toast.LENGTH_LONG).show()
    }

    private class PendingWeaverLink(val origin: String, val target: String, val query: String)

    private fun closeWeb() {
        val screen = web ?: return
        web = null
        statusOpen = false
        weaverLink = null
        leaveWeb.isEnabled = false
        root.removeAllViews()
        screen.destroy()
        render(app.model.state)
    }

    /** Puts a native screen up and gives the focus to the named control, or to the first one that takes it. */
    private fun show(screen: View, focusKey: String) {
        root.removeAllViews()
        root.addView(screen, ViewGroup.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        // The platform returns null for a tag no view carries, whatever its signature says.
        val target = listOf(focusKey, Screens.KEY_OPEN, Screens.KEY_SKIP, Screens.KEY_SERVER, Screens.KEY_BOOT)
            .firstNotNullOfOrNull { screen.findViewWithTag<View?>(it) }
        target?.requestFocus()
    }
}
