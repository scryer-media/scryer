package media.scryer.app.ui

import android.content.Context
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ScrollView
import media.scryer.app.BuildConfig
import media.scryer.app.R
import media.scryer.app.core.QrCode
import media.scryer.app.server.Phase
import media.scryer.app.server.ServerFault
import media.scryer.app.server.ServerState
import media.scryer.app.server.StorageAccess

/** The native screens. Each is built whole from the state it shows. */
object Screens {
    const val KEY_START = "start"
    const val KEY_OPEN = "open"
    const val KEY_SERVER = "server"
    const val KEY_BOOT = "boot"
    const val KEY_STORAGE = "storage"
    const val KEY_ALLOW = "allow"
    const val KEY_SKIP = "skip"
    const val KEY_CONTINUE = "continue"

    fun welcome(kit: Kit, onStart: () -> Unit): View {
        val c = kit.context
        val column = column(kit)
        column.addView(kit.brand())
        column.addView(kit.headline(c.getString(R.string.welcome_title), 44f), top(kit, 56))
        column.addView(kit.body(c.getString(R.string.welcome_body)), top(kit, 14))
        column.addView(kit.actions(kit.primaryButton(c.getString(R.string.action_start), KEY_START, onStart)), top(kit, 22))
        return page(kit, column)
    }

    /**
     * Asks for the access a library on this device needs, and says what is
     * lost without it. With the access already given it only confirms it.
     */
    fun storage(
        kit: Kit,
        access: StorageAccess,
        canAsk: Boolean,
        onAllow: () -> Unit,
        onDone: () -> Unit,
    ): View {
        val c = kit.context
        val column = column(kit)
        column.addView(kit.brand())
        when (access) {
            StorageAccess.ALL_FILES -> {
                column.addView(kit.headline(c.getString(R.string.storage_on_title)), top(kit, 56))
                column.addView(kit.body(c.getString(R.string.storage_on_body)), top(kit, 14))
                column.addView(kit.actions(kit.primaryButton(c.getString(R.string.action_continue), KEY_CONTINUE, onDone)), top(kit, 22))
            }
            StorageAccess.OWN_FOLDER -> {
                column.addView(kit.headline(c.getString(R.string.storage_title)), top(kit, 56))
                column.addView(kit.body(c.getString(R.string.storage_body)), top(kit, 14))
                column.addView(kit.text(c.getString(R.string.storage_without), 15f, kit.warning).apply { setLineSpacing(0f, 1.35f) }, top(kit, 12))
                val buttons = ArrayList<View>()
                if (canAsk) buttons += kit.primaryButton(c.getString(R.string.action_allow_storage), KEY_ALLOW, onAllow)
                buttons += kit.quietButton(c.getString(R.string.action_skip_storage), KEY_SKIP, onDone)
                column.addView(kit.actions(*buttons.toTypedArray()), top(kit, 22))
                if (!canAsk) column.addView(kit.text(c.getString(R.string.storage_no_setting), 13f, kit.look.muted), top(kit, 14))
            }
        }
        return page(kit, column)
    }

    fun status(
        kit: Kit,
        state: ServerState,
        startOnBoot: Boolean,
        access: StorageAccess,
        onStorage: () -> Unit,
        onOpen: () -> Unit,
        onStart: () -> Unit,
        onStop: () -> Unit,
        onToggleBoot: () -> Unit,
    ): View {
        val c = kit.context
        val column = column(kit)
        column.addView(kit.brand())
        column.addView(kit.headline(c.getString(title(state.phase))), top(kit, 44))
        fault(c, state.fault)?.let { text ->
            column.addView(kit.text(text, 15f, if (state.phase == Phase.FAILED) kit.bad else kit.warning), top(kit, 12))
        }

        val buttons = ArrayList<View>()
        if (state.ready) buttons += kit.primaryButton(c.getString(R.string.action_open), KEY_OPEN, onOpen)
        buttons += when (state.phase) {
            Phase.STOPPED, Phase.FAILED -> kit.primaryButton(c.getString(R.string.action_start_server), KEY_SERVER, onStart)
            Phase.STARTING, Phase.RUNNING, Phase.RESTARTING -> kit.quietButton(c.getString(R.string.action_stop_server), KEY_SERVER, onStop)
            Phase.STOPPING -> null
        } ?: return page(kit, column)
        column.addView(kit.actions(*buttons.toTypedArray()), top(kit, 22))

        val rows = kit.panel()
        state.origin?.let { rows.addView(kit.row(c.getString(R.string.row_this_device), it.removePrefix("http://"), mono = true)) }
        if (state.ready) {
            rows.addView(
                kit.row(
                    c.getString(R.string.row_network),
                    state.networkOrigin?.removePrefix("http://") ?: c.getString(R.string.row_network_off),
                    mono = state.networkOrigin != null,
                ),
            )
        }
        rows.addView(kit.row(c.getString(R.string.row_version), BuildConfig.VERSION_NAME, mono = true))
        rows.addView(
            kit.row(
                c.getString(R.string.row_storage),
                c.getString(
                    when (access) {
                        StorageAccess.ALL_FILES -> R.string.value_storage_all
                        StorageAccess.OWN_FOLDER -> R.string.value_storage_own
                    },
                ),
                key = KEY_STORAGE,
                onClick = onStorage,
            ),
        )
        rows.addView(
            kit.row(
                c.getString(R.string.row_start_on_boot),
                c.getString(if (startOnBoot) R.string.value_on else R.string.value_off),
                key = KEY_BOOT,
                onClick = onToggleBoot,
            ),
        )
        column.addView(rows, top(kit, 26))

        if (state.recentLog.isNotEmpty()) {
            column.addView(kit.text(c.getString(R.string.heading_recent_log), 13f, kit.look.muted, weight = 600), top(kit, 26))
            column.addView(
                kit.text(state.recentLog.joinToString("\n"), 11f, kit.look.text, mono = true).apply { setLineSpacing(0f, 1.3f) },
                top(kit, 10),
            )
        }
        return page(kit, column, state.networkOrigin?.let { scan(kit, it) })
    }

    /** The address as a code a phone's camera opens, for the screens a remote is slow on. */
    private fun scan(kit: Kit, address: String): View? {
        val code = QrCode.encode(address) ?: return null
        val c = kit.context
        return LinearLayout(c).apply {
            orientation = LinearLayout.VERTICAL
            addView(
                QrView(c, code, kit.dp(14).toFloat()).apply { contentDescription = address },
                LinearLayout.LayoutParams(kit.dp(150), kit.dp(150)),
            )
            addView(
                kit.text(c.getString(R.string.qr_caption), 13f, kit.look.muted).apply { setLineSpacing(0f, 1.3f) },
                LinearLayout.LayoutParams(kit.dp(150), ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = kit.dp(12) },
            )
        }
    }

    private fun title(phase: Phase): Int = when (phase) {
        Phase.STARTING -> R.string.status_starting
        Phase.RUNNING -> R.string.status_running
        Phase.STOPPING -> R.string.status_stopping
        Phase.RESTARTING -> R.string.status_restarting
        Phase.STOPPED -> R.string.status_stopped
        Phase.FAILED -> R.string.status_failed
    }

    private fun fault(context: Context, fault: ServerFault?): String? = when (fault) {
        null -> null
        ServerFault.MissingBinary -> context.getString(R.string.fault_missing_binary)
        ServerFault.Certificates -> context.getString(R.string.fault_certificates)
        ServerFault.StartFailed -> context.getString(R.string.fault_start_failed)
        is ServerFault.Exited -> context.getString(R.string.fault_exited, fault.status)
        is ServerFault.GaveUp -> context.getString(R.string.fault_gave_up, fault.status)
    }

    private fun column(kit: Kit) = LinearLayout(kit.context).apply {
        orientation = LinearLayout.VERTICAL
        clipChildren = false
        clipToPadding = false
    }

    private fun top(kit: Kit, margin: Int) =
        LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply {
            topMargin = kit.dp(margin)
        }

    /** One column from the start edge, as wide as a paragraph reads well, that scrolls when the screen is short. */
    private fun page(kit: Kit, column: LinearLayout, aside: View? = null): View {
        val c = kit.context
        val width = c.resources.displayMetrics.widthPixels
        val wide = width >= kit.dp(840)
        val side = kit.dp(if (wide) 58 else 20)
        // Beside the column where there is room, under it where there is not.
        if (aside != null && !wide) column.addView(aside, top(kit, 26))
        val frame = FrameLayout(c).apply {
            clipChildren = false
            clipToPadding = false
            setPadding(side, kit.dp(30), side, kit.dp(30))
            addView(
                column,
                FrameLayout.LayoutParams(kit.dp(520).coerceAtMost(width - 2 * side), ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.START or Gravity.TOP),
            )
            if (aside != null && wide) {
                addView(
                    aside,
                    FrameLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.END or Gravity.TOP).apply {
                        topMargin = kit.dp(74)
                        marginEnd = kit.dp(60)
                    },
                )
            }
        }
        return ScrollView(c).apply {
            isFillViewport = true
            clipChildren = false
            setBackgroundColor(kit.look.ground)
            addView(frame, ViewGroup.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        }
    }
}
