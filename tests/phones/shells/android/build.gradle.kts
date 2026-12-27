plugins { id("com.android.application") version "9.5.3" }
android {
    namespace = "test.cookimote.shell"
    compileSdk = 36
    defaultConfig { applicationId = "test.cookimote.shell"; minSdk = 29; targetSdk = 36; versionCode = 1; versionName = "1" }
    compileOptions { sourceCompatibility = JavaVersion.VERSION_17; targetCompatibility = JavaVersion.VERSION_17 }
}
dependencies { implementation("androidx.webkit:webkit:1.14.0") }
