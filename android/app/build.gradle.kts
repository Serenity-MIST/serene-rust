plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
}

// one version for everything: the one in the root Cargo.toml
val version = Regex("(?m)^version = \"(\\d+)\\.(\\d+)\\.(\\d+)\"").find(rootDir.resolve("../Cargo.toml").readText())!!.groupValues

android {
    namespace = "dev.serene.phone"
    compileSdk = 36
    defaultConfig {
        applicationId = "dev.serene.phone"
        minSdk = 29 // TLS 1.3
        targetSdk = 36
        versionCode = version[1].toInt() * 10000 + version[2].toInt() * 100 + version[3].toInt()
        versionName = version.drop(1).joinToString(".")
    }
    // The same app twice, one installs over the other. Play Protect may refuse an app from a website that asks to read notifications, so
    // the usual one cannot; the full one can, for messages and calls on the computer.
    flavorDimensions += "reads"
    productFlavors {
        create("standard") { dimension = "reads"; buildConfigField("boolean", "NOTICES", "false") }
        create("full") { dimension = "reads"; buildConfigField("boolean", "NOTICES", "true") }
    }
    signingConfigs {
        // the owner's key from the repository's secrets; without it a key for this one build
        System.getenv("SERENE_KEYSTORE")?.takeIf { it.isNotEmpty() }?.let { file ->
            create("own") {
                storeFile = file(file); storePassword = System.getenv("SERENE_KEYSTORE_PASSWORD"); keyAlias = "serene"; keyPassword = System.getenv("SERENE_KEYSTORE_PASSWORD")
            }
        }
    }
    buildTypes { release { isMinifyEnabled = false; signingConfig = signingConfigs.findByName("own") ?: signingConfigs.getByName("debug") } }
    lint { checkReleaseBuilds = false }
    buildFeatures { compose = true; buildConfig = true }
    compileOptions { sourceCompatibility = JavaVersion.VERSION_17; targetCompatibility = JavaVersion.VERSION_17 }
    testOptions { unitTests.isReturnDefaultValues = true }
}

dependencies {
    implementation(platform("androidx.compose:compose-bom:2026.09.00"))
    implementation("androidx.compose.material3:material3")
    implementation("androidx.compose.ui:ui")
    implementation("androidx.activity:activity-compose:1.13.0")
    implementation("com.google.android.gms:play-services-code-scanner:16.1.0") // reads the code on the screen; no camera permission needed
    testImplementation("junit:junit:4.13.2")
    testImplementation("org.json:json:20240303") // Android's own, for tests without a phone
}
