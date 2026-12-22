plugins { id("com.android.application") }
android {
    namespace = "com.cframe.engine"
    compileSdk = 36
    ndkVersion = "28.2.13676358"
    defaultConfig { applicationId = "com.cframe.engine"; minSdk = 23; targetSdk = 36; versionCode = 1; versionName = "0.1.0-indev"; ndk { abiFilters += "arm64-v8a" } }
    buildFeatures { compose = true }
    composeOptions { kotlinCompilerExtensionVersion = "2.2.20" }
}
