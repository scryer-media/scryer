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
import media.scryer.app.server.Phase
import media.scryer.app.server.ServerFault
import media.scryer.app.server.ServerState

/** The native screens. Each is built whole from the state it shows. */
object Screens {
    const val KEY_START = "start"
    const val KEY_OPEN = "open"
    const val KEY_SERVER = "server"
    const val KEY_BOOT = "boot"

    fun welcome(kit: Kit, onStart: () -> Unit): View {
        val c = kit.context
        val column = column(kit)
        column.addView(kit.brand())
        column.addView(kit.headline(c.getString(R.string.welcome_title), 44f), top(kit, 56))
        column.addView(kit.body(c.getString(R.string.welcome_body)), top(kit, 14))
        column.addView(kit.actions(kit.primaryButton(c.getString(R.string.action_start), KEY_START, onStart)), top(kit, 22))
        return page(kit, column)
    }

    fun status(
        kit: Kit,
        state: ServerState,
        startOnBoot: Boolean,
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
            column.addView(kit.text(text, 15f, if (state.phase == Phase.FAILED) Kit.BAD else Kit.WARNING), top(kit, 12))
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
                c.getString(R.string.row_start_on_boot),
                c.getString(if (startOnBoot) R.string.value_on else R.string.value_off),
                key = KEY_BOOT,
                onClick = onToggleBoot,
            ),
        )
        column.addView(rows, top(kit, 26))

        if (state.recentLog.isNotEmpty()) {
            column.addView(kit.text(c.getString(R.string.heading_recent_log), 13f, Kit.MUTED, weight = 600), top(kit, 26))
            column.addView(
                kit.text(state.recentLog.joinToString("\n"), 11f, Kit.TEXT, mono = true).apply { setLineSpacing(0f, 1.3f) },
                top(kit, 10),
            )
        }
        return page(kit, column)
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
    private fun page(kit: Kit, column: LinearLayout): View {
        val c = kit.context
        val width = c.resources.displayMetrics.widthPixels
        val side = kit.dp(if (width >= kit.dp(840)) 58 else 20)
        val frame = FrameLayout(c).apply {
            clipChildren = false
            clipToPadding = false
            setPadding(side, kit.dp(30), side, kit.dp(30))
            addView(
                column,
                FrameLayout.LayoutParams(kit.dp(520).coerceAtMost(width - 2 * side), ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.START or Gravity.TOP),
            )
        }
        return ScrollView(c).apply {
            isFillViewport = true
            clipChildren = false
            setBackgroundColor(Kit.GROUND)
            addView(frame, ViewGroup.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        }
    }
}
