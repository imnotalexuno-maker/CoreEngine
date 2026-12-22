plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
}
android {
    namespace = "com.cframe.engine"
    compileSdk = 36
    ndkVersion = "28.2.13676358"
    defaultConfig {
        applicationId = "com.cframe.engine"
        minSdk = 26
        targetSdk = 36
        versionCode = 3
        versionName = "0.0.3-indev"
        ndk { abiFilters += "arm64-v8a" }
        buildConfigField("String", "ROBLOX_CLIENT_ID", "\"7084150431457058731\"")
        buildConfigField("String", "ROBLOX_REDIRECT_URI", "\"http://localhost:48291/callback\"")
    }
    buildFeatures { compose = true; buildConfig = true }
}

dependencies {
    val composeBom = platform("androidx.compose:compose-bom:2026.06.00")
    implementation(composeBom)
    implementation("androidx.activity:activity-compose:1.12.4")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.compose.ui:ui")
}