package com.cframe.engine

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.weight
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView

class MainActivity : ComponentActivity() {
    external fun engineStatus(): String

    private var engineSurface: EngineSurfaceView? = null
    private var status by mutableStateOf("Starting native engine…")

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        System.loadLibrary("cframe_android")
        status = engineStatus()
        setContent {
            MaterialTheme {
                Surface(Modifier.fillMaxSize(), color = Color(0xFF0E1116)) {
                    Column(
                        Modifier.fillMaxSize().padding(18.dp),
                        verticalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        Text("CFrame Engine", color = Color(0xFFF59E0B), style = MaterialTheme.typography.headlineMedium)
                        Text("Native Android ARM64 • wgpu surface probe", color = Color.White)
                        Text(
                            status,
                            color = if (status.contains("error", ignoreCase = true)) Color(0xFFFB7185) else Color(0xFF34D399),
                        )
                        AndroidView(
                            modifier = Modifier.fillMaxWidth().weight(1f),
                            factory = { context ->
                                EngineSurfaceView(context) { newStatus -> runOnUiThread { status = newStatus } }
                                    .also { engineSurface = it }
                            },
                        )
                    }
                }
            }
        }
    }

    override fun onResume() {
        super.onResume()
        engineSurface?.resumeRenderer()
    }

    override fun onPause() {
        engineSurface?.pauseRenderer()
        super.onPause()
    }

    override fun onDestroy() {
        engineSurface?.pauseRenderer()
        engineSurface = null
        super.onDestroy()
    }
}
