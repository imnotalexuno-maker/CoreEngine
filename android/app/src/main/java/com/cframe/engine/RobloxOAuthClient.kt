package com.cframe.engine

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Handler
import android.os.Looper
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import java.io.BufferedReader
import java.io.InputStreamReader
import java.net.HttpURLConnection
import java.net.InetSocketAddress
import java.net.ServerSocket
import java.net.URL
import java.net.URLDecoder
import java.net.URLEncoder
import java.security.KeyStore
import java.security.MessageDigest
import java.security.SecureRandom
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec
import org.json.JSONObject

data class RobloxProfile(val id: String, val username: String, val displayName: String)

class RobloxOAuthClient(context: Context) {
    private val appContext = context.applicationContext
    private val prefs = appContext.getSharedPreferences("roblox_session", Context.MODE_PRIVATE)
    private val main = Handler(Looper.getMainLooper())
    private val clientId = BuildConfig.ROBLOX_CLIENT_ID
    private val redirectUri = BuildConfig.ROBLOX_REDIRECT_URI

    fun startLogin(activity: Activity, callback: (Result<RobloxProfile>) -> Unit) {
        Thread({
            val result = runCatching {
                check(clientId.isNotBlank()) { "Roblox OAuth Client ID is not configured." }
                val verifier = randomUrlToken(32)
                val challenge = b64(MessageDigest.getInstance("SHA-256").digest(verifier.toByteArray(Charsets.US_ASCII)))
                val state = randomUrlToken(32)
                val registered = Uri.parse(redirectUri)
                require(registered.scheme == "http" && registered.host == "localhost" &&
                    registered.port == CALLBACK_PORT && registered.path == "/callback") {
                    "The registered Roblox redirect URI does not match the local callback."
                }
                ServerSocket().use { server ->
                    server.reuseAddress = true
                    server.soTimeout = 180_000
                    server.bind(InetSocketAddress(CALLBACK_PORT))
                    val authorize = Uri.parse("https://apis.roblox.com/oauth/v1/authorize").buildUpon()
                        .appendQueryParameter("client_id", clientId)
                        .appendQueryParameter("redirect_uri", redirectUri)
                        .appendQueryParameter("scope", "openid profile")
                        .appendQueryParameter("response_type", "code")
                        .appendQueryParameter("state", state)
                        .appendQueryParameter("code_challenge", challenge)
                        .appendQueryParameter("code_challenge_method", "S256")
                        .build()
                    main.post {
                        runCatching { activity.startActivity(Intent(Intent.ACTION_VIEW, authorize)) }
                            .onFailure { callback(Result.failure(it)) }
                    }
                    val code = awaitCallback(server, state)
                    val tokens = exchangeCode(code, verifier)
                    val profile = userInfo(tokens.accessToken)
                    saveRefreshToken(tokens.refreshToken)
                    profile
                }
            }
            main.post { callback(result) }
        }, "CFrame-Roblox-OAuth").start()
    }

    fun restoreSession(callback: (Result<RobloxProfile?>) -> Unit) {
        Thread({
            val result = runCatching {
                val stored = loadRefreshToken() ?: return@runCatching null
                val tokens = refresh(stored)
                val profile = userInfo(tokens.accessToken)
                saveRefreshToken(tokens.refreshToken)
                profile
            }
            main.post { callback(result) }
        }, "CFrame-Roblox-restore").start()
    }

    fun logout(callback: (Result<Unit>) -> Unit) {
        Thread({
            val stored = runCatching { loadRefreshToken() }.getOrNull()
            val revoked = runCatching { if (stored != null) revoke(stored) }
            prefs.edit().clear().apply()
            main.post {
                callback(revoked.fold({ Result.success(Unit) }, { Result.failure(it) }))
            }
        }, "CFrame-Roblox-logout").start()
    }

    private fun awaitCallback(server: ServerSocket, expectedState: String): String {
        server.accept().use { socket ->
            socket.soTimeout = 15_000
            val request = BufferedReader(InputStreamReader(socket.getInputStream(), Charsets.UTF_8)).readLine()
                ?: error("Roblox callback was empty.")
            val target = request.split(' ').getOrNull(1) ?: error("Invalid OAuth callback request.")
            val uri = java.net.URI("http://localhost$target")
            val values = parseQuery(uri.rawQuery.orEmpty())
            val body = "CFrame Engine authorization received. Return to the app."
            val bytes = body.toByteArray(Charsets.UTF_8)
            socket.getOutputStream().apply {
                write(("HTTP/1.1 200 OK\r\nContent-Type: text/plain; charset=utf-8\r\nConnection: close\r\nContent-Length: ${bytes.size}\r\n\r\n").toByteArray(Charsets.US_ASCII))
                write(bytes)
                flush()
            }
            require(uri.path == "/callback") { "Unexpected callback path." }
            values["error"]?.let { error("Roblox authorization failed: ${values["error_description"] ?: it}") }
            val receivedState = values["state"] ?: error("Roblox callback did not contain state.")
            require(MessageDigest.isEqual(expectedState.toByteArray(), receivedState.toByteArray())) {
                "OAuth state validation failed."
            }
            return values["code"] ?: error("Roblox callback did not contain an authorization code.")
        }
    }

    private data class Tokens(val accessToken: String, val refreshToken: String)

    private fun exchangeCode(code: String, verifier: String) = tokenRequest(mapOf(
        "grant_type" to "authorization_code", "client_id" to clientId,
        "redirect_uri" to redirectUri, "code" to code, "code_verifier" to verifier
    ))

    private fun refresh(refreshToken: String) = tokenRequest(mapOf(
        "grant_type" to "refresh_token", "client_id" to clientId, "refresh_token" to refreshToken
    ))

    private fun tokenRequest(fields: Map<String, String>): Tokens {
        val json = JSONObject(post("https://apis.roblox.com/oauth/v1/token", fields))
        val access = json.optString("access_token")
        val refresh = json.optString("refresh_token")
        require(access.isNotBlank() && refresh.isNotBlank()) { "Roblox returned an incomplete token response." }
        return Tokens(access, refresh)
    }

    private fun userInfo(accessToken: String): RobloxProfile {
        val connection = URL("https://apis.roblox.com/oauth/v1/userinfo").openConnection() as HttpURLConnection
        try {
            connection.connectTimeout = 15_000
            connection.readTimeout = 15_000
            connection.setRequestProperty("Authorization", "Bearer $accessToken")
            val json = JSONObject(readResponse(connection))
            val id = json.optString("sub")
            val username = json.optString("preferred_username")
            val displayName = json.optString("name", username)
            require(id.isNotBlank() && username.isNotBlank()) { "Roblox profile response was incomplete." }
            return RobloxProfile(id, username, displayName.ifBlank { username })
        } finally { connection.disconnect() }
    }

    private fun revoke(refreshToken: String) {
        post("https://apis.roblox.com/oauth/v1/token/revoke", mapOf(
            "client_id" to clientId, "token" to refreshToken, "token_type_hint" to "refresh_token"
        ))
    }

    private fun post(endpoint: String, fields: Map<String, String>): String {
        val connection = URL(endpoint).openConnection() as HttpURLConnection
        try {
            connection.requestMethod = "POST"
            connection.connectTimeout = 15_000
            connection.readTimeout = 15_000
            connection.doOutput = true
            connection.setRequestProperty("Content-Type", "application/x-www-form-urlencoded")
            val body = fields.entries.joinToString("&") { "${encode(it.key)}=${encode(it.value)}" }
            connection.outputStream.use { it.write(body.toByteArray(Charsets.UTF_8)) }
            return readResponse(connection)
        } finally { connection.disconnect() }
    }

    private fun readResponse(connection: HttpURLConnection): String {
        val code = connection.responseCode
        val body = (if (code in 200..299) connection.inputStream else connection.errorStream)
            ?.bufferedReader(Charsets.UTF_8)?.use { it.readText() }.orEmpty()
        check(code in 200..299) { "Roblox OAuth request failed (HTTP $code)." }
        return body
    }

    private fun saveRefreshToken(token: String) {
        prefs.edit().putString("refresh", encrypt(token)).apply()
    }

    private fun loadRefreshToken(): String? = prefs.getString("refresh", null)?.let(::decrypt)

    private fun keystoreKey(): SecretKey {
        val store = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        (store.getKey(KEY_ALIAS, null) as? SecretKey)?.let { return it }
        val generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore")
        generator.init(KeyGenParameterSpec.Builder(KEY_ALIAS,
            KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setRandomizedEncryptionRequired(true).build())
        return generator.generateKey()
    }

    private fun encrypt(value: String): String {
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.ENCRYPT_MODE, keystoreKey())
        return b64(cipher.iv) + "." + b64(cipher.doFinal(value.toByteArray(Charsets.UTF_8)))
    }

    private fun decrypt(value: String): String {
        val pair = value.split('.', limit = 2)
        require(pair.size == 2) { "Stored Roblox session is malformed." }
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.DECRYPT_MODE, keystoreKey(), GCMParameterSpec(128, decode64(pair[0])))
        return String(cipher.doFinal(decode64(pair[1])), Charsets.UTF_8)
    }

    private fun randomUrlToken(size: Int): String {
        val bytes = ByteArray(size); SecureRandom().nextBytes(bytes); return b64(bytes)
    }
    private fun b64(bytes: ByteArray) = android.util.Base64.encodeToString(
        bytes, android.util.Base64.URL_SAFE or android.util.Base64.NO_WRAP or android.util.Base64.NO_PADDING
    )
    private fun decode64(value: String) = android.util.Base64.decode(value, android.util.Base64.URL_SAFE or android.util.Base64.NO_WRAP)
    private fun encode(value: String) = URLEncoder.encode(value, "UTF-8")
    private fun parseQuery(query: String): Map<String, String> = query.split('&').mapNotNull { pair ->
        val values = pair.split('=', limit = 2)
        if (values.isEmpty()) null else URLDecoder.decode(values[0], "UTF-8") to URLDecoder.decode(values.getOrElse(1) { "" }, "UTF-8")
    }.toMap()

    companion object {
        private const val CALLBACK_PORT = 48291
        private const val KEY_ALIAS = "cframe.roblox.refresh"
    }
}
