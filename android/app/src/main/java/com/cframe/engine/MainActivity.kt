package com.cframe.engine

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.*
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

class MainActivity : ComponentActivity() {
    external fun engineStatus(): String
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        System.loadLibrary("cframe_android")
        val status = engineStatus()
        setContent { CFrameHome(status) }
    }
}

@Composable private fun CFrameHome(status: String) {
    MaterialTheme {
        Surface(Modifier.fillMaxSize(), color = androidx.compose.ui.graphics.Color(0xFF0E1116)) {
            Column(Modifier.fillMaxSize().padding(24.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Text("CFrame Engine", color = androidx.compose.ui.graphics.Color(0xFFF59E0B), style = MaterialTheme.typography.headlineMedium)
                Text("Native Android ARM64 • Indev", color = androidx.compose.ui.graphics.Color.White)
                Text(status, color = androidx.compose.ui.graphics.Color(0xFF10B981))
                Text("Viewport renderer is not implemented in this phase.", color = androidx.compose.ui.graphics.Color.LightGray)
            }
        }
    }
}
