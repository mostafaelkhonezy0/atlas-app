plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "app.freezer"
    compileSdk = 34

    defaultConfig {
        applicationId = "app.freezer"
        minSdk = 26
        targetSdk = 34
        versionCode = 4
        versionName = "0.1.4"
    }

    buildTypes {
        release {
            isMinifyEnabled = false
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = "17"
    }

    buildFeatures {
        compose = true
    }

    composeOptions {
        kotlinCompilerExtensionVersion = "1.5.14"
    }
}

dependencies {
    // Compose foundation only: the design system is Atlas's own (crates/rf-app/src/design), so no Material here.
    implementation(platform("androidx.compose:compose-bom:2024.06.00"))
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.foundation:foundation")
    implementation("androidx.compose.ui:ui-graphics")
    implementation("androidx.activity:activity-compose:1.9.0")
    // the Atlas icon set is SVG, drawn as it is on the desktop
    implementation("io.coil-kt:coil-compose:2.6.0")
    implementation("io.coil-kt:coil-svg:2.6.0")
    // reading the desktop page's QR: the phone's camera, the code from the picture (no typing)
    implementation("com.journeyapps:zxing-android-embedded:4.3.0")
    // the seal is checked against the bytes the desktop's own crate produces: app/src/test
    testImplementation("junit:junit:4.13.2")
}
