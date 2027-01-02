package media.scryer.app.ui

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Canvas
import android.graphics.Paint
import android.view.View
import media.scryer.app.core.QrCode

/** A QR code on the light card a camera needs around it. Built in code only, never from a layout file. */
@SuppressLint("ViewConstructor")
class QrView(context: Context, private val code: QrCode, private val radius: Float) : View(context) {
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG)

    override fun onDraw(canvas: Canvas) {
        paint.color = LIGHT
        canvas.drawRoundRect(0f, 0f, width.toFloat(), height.toFloat(), radius, radius, paint)
        // Whole pixels for each module, so no edge is blurred.
        val cells = code.size + 2 * QUIET
        val module = minOf(width, height) / cells
        if (module == 0) return
        val left = (width - module * code.size) / 2
        val top = (height - module * code.size) / 2
        paint.color = DARK
        paint.isAntiAlias = false
        for (y in 0 until code.size) {
            for (x in 0 until code.size) {
                if (!code.dark(x, y)) continue
                canvas.drawRect(
                    (left + x * module).toFloat(),
                    (top + y * module).toFloat(),
                    (left + (x + 1) * module).toFloat(),
                    (top + (y + 1) * module).toFloat(),
                    paint,
                )
            }
        }
        paint.isAntiAlias = true
    }

    private companion object {
        const val LIGHT = 0xFFFFFFFF.toInt()
        const val DARK = 0xFF070D1C.toInt()

        /** The empty margin a reader needs, in modules. */
        const val QUIET = 3
    }
}
