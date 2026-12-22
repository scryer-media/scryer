package media.scryer.app.ui

import android.content.ActivityNotFoundException
import android.os.Bundle
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import androidx.activity.ComponentActivity
import androidx.activity.OnBackPressedCallback
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.updatePadding
import media.scryer.app.ScryerApplication
import media.scryer.app.server.ScryerService
import media.scryer.app.server.ServerModel
import media.scryer.app.server.ServerState
import media.scryer.app.server.Storage
import media.scryer.app.server.StorageAccess

/**
 * The app's one window. It shows the welcome screen once, then the server's
 * status, and Scryer's own interface on top of that while the server answers.
 */
class MainActivity : ComponentActivity() {
    private lateinit var app: ScryerApplication
    private lateinit var kit: Kit
    private lateinit var root: FrameLayout
    private var web: WebScreen? = null

    /** Scryer's interface opens by itself the first time the server answers, and not again after the person leaves it. */
    private var openedOnce = false
    private var reopenWhenReady = false

    /** The storage screen, opened again from the status screen. */
    private var storageOpen = false

    /** Set when the device turned out to have no screen that grants the access. */
    private var noStorageSetting = false

    private val listener = ServerModel.Listener(::render)
    private val leaveStorage = object : OnBackPressedCallback(false) {
        override fun handleOnBackPressed() = closeStorage()
    }
    private val leaveWeb = object : OnBackPressedCallback(false) {
        override fun handleOnBackPressed() {
            if (web?.back() != true) closeWeb()
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        app = ScryerApplication.of(this)
        kit = Kit(this)
        root = FrameLayout(this).apply { setBackgroundColor(Kit.GROUND) }
        ViewCompat.setOnApplyWindowInsetsListener(root) { view, insets ->
            val bars = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout() or WindowInsetsCompat.Type.ime())
            view.updatePadding(left = bars.left, top = bars.top, right = bars.right, bottom = bars.bottom)
            WindowInsetsCompat.CONSUMED
        }
        setContentView(root)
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

    override fun onStop() {
        app.model.forget(listener)
        super.onStop()
    }

    override fun onDestroy() {
        web?.destroy()
        web = null
        super.onDestroy()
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
        if (web != null) {
            if (state.ready) return
            // The server went away under the page; show the page again when it is back.
            reopenWhenReady = true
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
                onOpen = { openWeb(app.model.state) },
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
        val screen = WebScreen(this, origin, app.model.deviceSecret, app.isTv, onLost = ::closeWeb)
        web = screen
        leaveWeb.isEnabled = true
        root.removeAllViews()
        root.addView(screen.view, ViewGroup.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        screen.view.requestFocus()
    }

    private fun closeWeb() {
        val screen = web ?: return
        web = null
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
