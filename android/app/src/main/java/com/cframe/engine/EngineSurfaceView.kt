package com.cframe.engine

import android.content.Context
import android.view.MotionEvent
import android.view.Surface
import android.view.SurfaceHolder
import android.view.SurfaceView

class EngineSurfaceView(
    context: Context,
    private val onStatus: (String) -> Unit,
) : SurfaceView(context), SurfaceHolder.Callback {
    private var lastTouchX = 0f
    private var lastTouchY = 0f
    @Volatile private var resumed = true
    @Volatile private var surfaceReady = false
    @Volatile private var rendering = false
    @Volatile private var nativeSurfaceActive = false
    private var renderThread: Thread? = null

    external fun nativeSurfaceCreated(surface: Surface, width: Int, height: Int): String
    external fun nativeSurfaceChanged(width: Int, height: Int)
    external fun nativeRenderFrame(): Boolean
    external fun nativeRendererStatus(): String
    external fun nativeSurfaceDestroyed()
    external fun nativeSetMovement(x: Float, z: Float)
    external fun nativeJump(): Boolean
    external fun nativeReset()
    external fun nativeLook(dx: Float, dy: Float)

    fun setMovement(x: Float, z: Float) = nativeSetMovement(x, z)
    fun jump(): Boolean = nativeJump()
    fun reset() = nativeReset()

    override fun onTouchEvent(event: MotionEvent): Boolean {
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> { lastTouchX = event.x; lastTouchY = event.y; return true }
            MotionEvent.ACTION_MOVE -> {
                val dx = event.x - lastTouchX
                val dy = event.y - lastTouchY
                lastTouchX = event.x
                lastTouchY = event.y
                if (nativeSurfaceActive) nativeLook(dx * 0.008f, dy * 0.008f)
                return true
            }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> return true
        }
        return true
    }

    init {
        holder.addCallback(this)
        setZOrderOnTop(false)
    }

    override fun surfaceCreated(holder: SurfaceHolder) {
        surfaceReady = true
        startRendererIfReady()
    }

    override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) {
        if (nativeSurfaceActive) nativeSurfaceChanged(width, height)
    }

    override fun surfaceDestroyed(holder: SurfaceHolder) {
        surfaceReady = false
        stopRendererAndReleaseSurface()
    }

    fun resumeRenderer() {
        resumed = true
        startRendererIfReady()
    }

    fun pauseRenderer() {
        resumed = false
        stopRendererAndReleaseSurface()
    }

    private fun startRendererIfReady() {
        if (!resumed || !surfaceReady || rendering || !holder.surface.isValid) return
        val surface = holder.surface
        onStatus("Android Surface ready; acquiring ANativeWindow…")
        val created = nativeSurfaceCreated(surface, width.coerceAtLeast(1), height.coerceAtLeast(1))
        nativeSurfaceActive = !created.startsWith("ERROR:")
        onStatus(created)
        if (!nativeSurfaceActive) return

        rendering = true
        renderThread = Thread({
            var lastStatus = created
            while (rendering && surfaceReady && resumed) {
                nativeRenderFrame()
                val currentStatus = nativeRendererStatus()
                if (currentStatus != lastStatus) {
                    lastStatus = currentStatus
                    post { onStatus(currentStatus) }
                }
                try {
                    Thread.sleep(16)
                } catch (_: InterruptedException) {
                    break
                }
            }
        }, "CFrame-wgpu-render")
        renderThread?.start()
    }

    private fun stopRendererAndReleaseSurface() {
        rendering = false
        renderThread?.interrupt()
        if (Thread.currentThread() !== renderThread) {
            try {
                renderThread?.join()
            } catch (_: InterruptedException) {
                Thread.currentThread().interrupt()
            }
        }
        renderThread = null
        if (nativeSurfaceActive) {
            nativeSurfaceDestroyed()
            nativeSurfaceActive = false
        }
    }
}
