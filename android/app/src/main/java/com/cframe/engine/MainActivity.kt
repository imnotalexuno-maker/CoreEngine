package com.cframe.engine

import android.content.Intent
import android.net.Uri
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView

class MainActivity : ComponentActivity() {
    private val oauth by lazy { RobloxOAuthClient(this) }
    private var engineSurface: EngineSurfaceView? = null
    private var profile by mutableStateOf<RobloxProfile?>(null)
    private var busy by mutableStateOf(true)
    private var authMessage by mutableStateOf("Checking Roblox session…")
    private var status by mutableStateOf("Native engine is ready.")

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        System.loadLibrary("cframe_android")
        oauth.restoreSession { result ->
            busy = false
            result.onSuccess {
                profile = it
                authMessage = if (it == null) "Sign in to enter CFrame Baseplate." else ""
            }.onFailure { authMessage = "Saved session expired. Please sign in again." }
        }
        setContent {
            MaterialTheme {
                Surface(Modifier.fillMaxSize(), color = Color(0xFF0E1116)) {
                    val account = profile
                    if (account == null) {
                        Column(Modifier.fillMaxSize().padding(24.dp), verticalArrangement = Arrangement.Center,
                            horizontalAlignment = Alignment.CenterHorizontally) {
                            Text("CFrame Engine", color = Color(0xFFF59E0B), style = MaterialTheme.typography.displaySmall)
                            Spacer(Modifier.height(16.dp))
                            Text("Sign in through Roblox's official authorization page. CFrame Engine never asks for your Roblox password.",
                                color = Color.White, style = MaterialTheme.typography.bodyLarge)
                            Spacer(Modifier.height(12.dp))
                            Text(authMessage, color = Color(0xFF9CA3AF))
                            Spacer(Modifier.height(16.dp))
                            Button(enabled = !busy, onClick = {
                                busy = true
                                oauth.startLogin(this@MainActivity) { result ->
                                    busy = false
                                    result.onSuccess { profile = it; authMessage = "" }
                                        .onFailure { authMessage = it.message ?: "Roblox sign-in failed." }
                                }
                            }) { Text(if (busy) "Connecting…" else "Sign in with Roblox") }
                            TextButton(onClick = {
                                startActivity(Intent(Intent.ACTION_VIEW, Uri.parse("https://github.com/imnotalexuno-maker/CoreEngine/blob/migration/cframe-native-android/PRIVACY.md")))
                            }) { Text("Privacy policy") }
                        }
                    } else {
                        Column(Modifier.fillMaxSize().padding(horizontal = 12.dp, vertical = 8.dp)) {
                            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween,
                                verticalAlignment = Alignment.CenterVertically) {
                                Column {
                                    Text("CFrame Baseplate", color = Color(0xFFF59E0B), style = MaterialTheme.typography.titleLarge)
                                    Text(account.username, color = Color.White)
                                }
                                TextButton(onClick = {
                                    busy = true
                                    oauth.logout { result ->
                                        busy = false
                                        profile = null
                                        authMessage = result.fold({ "Signed out." }, { "Signed out locally; Roblox revocation could not be confirmed." })
                                    }
                                }) { Text("Sign out") }
                            }
                            Text(status, color = if (status.contains("error", true)) Color(0xFFFB7185) else Color(0xFF34D399),
                                style = MaterialTheme.typography.bodySmall)
                            AndroidView(Modifier.fillMaxWidth().weight(1f), factory = { context ->
                                EngineSurfaceView(context) { newStatus -> runOnUiThread { status = newStatus } }
                                    .also { engineSurface = it }
                            })
                            Text("Hold a direction to move. Drag across the viewport to look around.",
                                color = Color(0xFF9CA3AF), style = MaterialTheme.typography.bodySmall)
                            Row(Modifier.fillMaxWidth().padding(top = 8.dp), horizontalArrangement = Arrangement.SpaceEvenly,
                                verticalAlignment = Alignment.CenterVertically) {
                                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                                    Button(onClick = { engineSurface?.setMovement(0f, -1f) }) { Text("Forward") }
                                    Row {
                                        Button(onClick = { engineSurface?.setMovement(-1f, 0f) }) { Text("Left") }
                                        Button(onClick = { engineSurface?.setMovement(0f, 1f) }) { Text("Back") }
                                        Button(onClick = { engineSurface?.setMovement(1f, 0f) }) { Text("Right") }
                                    }
                                    OutlinedButton(onClick = { engineSurface?.setMovement(0f, 0f) }) { Text("Stop") }
                                }
                                Column {
                                    Button(onClick = { engineSurface?.jump() }) { Text("Jump") }
                                    OutlinedButton(onClick = { engineSurface?.reset() }) { Text("Reset") }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    override fun onResume() { super.onResume(); engineSurface?.resumeRenderer() }
    override fun onPause() { engineSurface?.pauseRenderer(); super.onPause() }
    override fun onDestroy() { engineSurface?.pauseRenderer(); engineSurface = null; super.onDestroy() }
}
