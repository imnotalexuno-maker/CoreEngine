plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
}
android {
    namespace = "com.cframe.engine"
    compileSdk = 36
    ndkVersion = "28.2.13676358"
    defaultConfig { applicationId = "com.cframe.engine"; minSdk = 26; targetSdk = 36; versionCode = 1; versionName = "0.1.0-indev"; ndk { abiFilters += "arm64-v8a" } }
    buildFeatures { compose = true }
}

dependencies {
    val composeBom = platform("androidx.compose:compose-bom:2026.06.00")
    implementation(composeBom)
    implementation("androidx.activity:activity-compose:1.12.4")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.compose.ui:ui")
}
