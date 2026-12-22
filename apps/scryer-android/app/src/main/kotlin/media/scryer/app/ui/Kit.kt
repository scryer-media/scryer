package media.scryer.app.ui

import android.content.Context
import android.content.res.ColorStateList
import android.graphics.Canvas
import android.graphics.ColorFilter
import android.graphics.Paint
import android.graphics.PixelFormat
import android.graphics.RectF
import android.graphics.Typeface
import android.graphics.drawable.Drawable
import android.graphics.drawable.StateListDrawable
import android.text.TextUtils
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView
import media.scryer.app.R

/**
 * Scryer's native parts for a screen read from the sofa: dark ground, large
 * type, pill buttons, and a focus that is a light fill inside a light ring.
 */
class Kit(val context: Context) {
    private val density = context.resources.displayMetrics.density

    fun dp(value: Float): Int = (value * density + 0.5f).toInt()
    fun dp(value: Int): Int = dp(value.toFloat())

    fun text(
        value: CharSequence,
        size: Float,
        color: Int,
        weight: Int = 400,
        mono: Boolean = false,
        tracking: Float = 0f,
        lines: Int = 0,
    ): TextView = TextView(context).apply {
        text = value
        setTextSize(TypedValue.COMPLEX_UNIT_SP, size)
        setTextColor(color)
        typeface = Typeface.create(if (mono) Typeface.MONOSPACE else Typeface.SANS_SERIF, weight, false)
        letterSpacing = tracking
        includeFontPadding = false
        if (lines > 0) {
            maxLines = lines
            ellipsize = TextUtils.TruncateAt.END
        }
    }

    /** The mark and the name, as at the top of every screen. */
    fun brand(): LinearLayout = LinearLayout(context).apply {
        orientation = LinearLayout.HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
        contentDescription = context.getString(R.string.app_name)
        addView(
            ImageView(context).apply {
                setImageResource(R.mipmap.ic_launcher)
                importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
            },
            LinearLayout.LayoutParams(dp(30), dp(30)),
        )
        addView(
            text(context.getString(R.string.app_name).uppercase(), 15f, HIGH, weight = 700, tracking = 0.14f).apply {
                importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
            },
            LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply {
                marginStart = dp(10)
            },
        )
    }

    fun headline(value: CharSequence, size: Float = 40f): TextView =
        text(value, size, HIGH, weight = 700, tracking = -0.02f).apply { isAccessibilityHeading = true }

    fun body(value: CharSequence): TextView = text(value, 15f, TEXT).apply { setLineSpacing(0f, 1.35f) }

    /** The button a screen leads with. */
    fun primaryButton(label: CharSequence, key: String, onClick: () -> Unit): TextView = button(label, key, ACCENT, HIGH, onClick)

    fun quietButton(label: CharSequence, key: String, onClick: () -> Unit): TextView = button(label, key, QUIET, HIGH, onClick)

    private fun button(label: CharSequence, key: String, fill: Int, ink: Int, onClick: () -> Unit): TextView =
        text(label, 14f, ink, weight = 600, lines = 1).apply {
            tag = key
            gravity = Gravity.CENTER
            minHeight = dp(BUTTON_HEIGHT)
            minimumHeight = dp(BUTTON_HEIGHT)
            setPadding(dp(26), 0, dp(26), 0)
            isFocusable = true
            isClickable = true
            background = focusable(Pill(fill, null, density), Pill(HIGH, HIGH, density))
            setTextColor(focusInk(ink))
            setOnClickListener { onClick() }
            lift(this)
        }

    /** A row of buttons that keep their own widths. */
    fun actions(vararg views: View): LinearLayout = LinearLayout(context).apply {
        orientation = LinearLayout.HORIZONTAL
        clipChildren = false
        clipToPadding = false
        for ((index, view) in views.withIndex()) {
            addView(view, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply {
                if (index > 0) marginStart = dp(6)
            })
        }
    }

    /** A panel of rows on a slightly lighter ground. */
    fun panel(): LinearLayout = LinearLayout(context).apply {
        orientation = LinearLayout.VERTICAL
        background = Pill(SURFACE, null, density, radiusDp = 16f, insetDp = 0f)
        setPadding(dp(6), dp(6), dp(6), dp(6))
    }

    /** A label on the left and what it stands at on the right. With [onClick] the whole row takes the press. */
    fun row(label: CharSequence, value: CharSequence, key: String? = null, mono: Boolean = false, onClick: (() -> Unit)? = null): LinearLayout =
        LinearLayout(context).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            minimumHeight = dp(46)
            setPadding(dp(16), dp(8), dp(16), dp(8))
            val name = text(label, 14f, MUTED)
            val shown = text(value, 14f, HIGH, weight = 600, mono = mono).apply { gravity = Gravity.END }
            addView(name, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT))
            addView(shown, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { marginStart = dp(16) })
            if (onClick != null) {
                tag = key
                isFocusable = true
                isClickable = true
                contentDescription = "$label, $value"
                background = focusable(
                    Pill(0, null, density, radiusDp = 12f, insetDp = 0f),
                    Pill(HIGH, null, density, radiusDp = 12f, insetDp = 0f),
                )
                name.setTextColor(focusInk(MUTED))
                shown.setTextColor(focusInk(HIGH))
                name.isDuplicateParentStateEnabled = true
                shown.isDuplicateParentStateEnabled = true
                setOnClickListener { onClick() }
            }
        }

    private fun focusable(normal: Drawable, focused: Drawable): StateListDrawable = StateListDrawable().apply {
        addState(intArrayOf(android.R.attr.state_focused), focused)
        addState(intArrayOf(), normal)
    }

    private fun focusInk(normal: Int) = ColorStateList(
        arrayOf(intArrayOf(android.R.attr.state_focused), intArrayOf()),
        intArrayOf(GROUND, normal),
    )

    /** The focused control comes a little toward the viewer. */
    private fun lift(view: View) {
        view.setOnFocusChangeListener { target, focused ->
            val scale = if (focused) 1.04f else 1f
            target.animate().scaleX(scale).scaleY(scale).setDuration(120).start()
        }
    }

    /**
     * A filled round shape drawn [insetDp] inside its bounds, so a ring can
     * sit around it without the control changing size when focus arrives.
     */
    private class Pill(
        private val fill: Int,
        private val ring: Int?,
        private val density: Float,
        private val radiusDp: Float? = null,
        private val insetDp: Float = RING_SPACE,
    ) : Drawable() {
        private val paint = Paint(Paint.ANTI_ALIAS_FLAG)
        private val box = RectF()

        override fun draw(canvas: Canvas) {
            val inset = insetDp * density
            box.set(bounds)
            box.inset(inset, inset)
            val radius = radiusDp?.let { it * density } ?: (box.height() / 2)
            if (fill != 0) {
                paint.style = Paint.Style.FILL
                paint.color = fill
                canvas.drawRoundRect(box, radius, radius, paint)
            }
            if (ring != null) {
                val width = RING_WIDTH * density
                paint.style = Paint.Style.STROKE
                paint.strokeWidth = width
                paint.color = ring
                box.set(bounds)
                box.inset(width / 2, width / 2)
                val outer = radiusDp?.let { it * density + inset } ?: (box.height() / 2)
                canvas.drawRoundRect(box, outer, outer, paint)
            }
        }

        override fun setAlpha(alpha: Int) = Unit
        override fun setColorFilter(colorFilter: ColorFilter?) = Unit

        @Deprecated("Deprecated in Java")
        override fun getOpacity(): Int = PixelFormat.TRANSLUCENT
    }

    companion object {
        const val GROUND = 0xFF070D1C.toInt()
        const val SURFACE = 0xFF0C1428.toInt()
        const val TEXT = 0xFFDBE5FF.toInt()
        const val HIGH = 0xFFF4F6FF.toInt()
        const val MUTED = 0xFF9AA6CB.toInt()
        const val ACCENT = 0xFF5B64FF.toInt()
        const val GOOD = 0xFF6EE7B7.toInt()
        const val WARNING = 0xFFFBBF24.toInt()
        const val BAD = 0xFFFCA5A5.toInt()
        private const val QUIET = 0x1ADBE5FF

        /** The gap and ring around a button's fill, in dp. */
        private const val RING_SPACE = 4.5f
        private const val RING_WIDTH = 2f

        /** The fill's height plus the ring's room above and below. */
        private const val BUTTON_HEIGHT = 49
    }
}
