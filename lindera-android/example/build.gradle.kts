// An app that shows what the Android library does, and uses it as an app does:
// R8 shrinks it, with the rules the AAR carries, and example-test/ runs what is
// left of it on a device.

plugins {
    id("com.android.application")
    // Of the version of Kotlin, which AGP brings.
    id("org.jetbrains.kotlin.plugin.compose") version "2.2.10"
}

android {
    namespace = "dev.lindera.example"
    // The libraries of Compose need 37.1. (The library is built with 37.0.)
    compileSdk { version = release(37) { minorApiLevel = 1 } }
    buildToolsVersion = "37.0.0"

    defaultConfig {
        applicationId = "dev.lindera.example"
        minSdk = 26
        targetSdk = 37
        versionCode = 1
        versionName = rootProject.version.toString()

        // Where IPADIC is: in the release of this version, or where `-Plindera.dictionaryUrl` says.
        val dictionaryUrl =
            providers
                .gradleProperty("lindera.dictionaryUrl")
                .getOrElse("https://github.com/lindera/lindera/releases/download/v$versionName")
        buildConfigField(
            "String",
            "DICTIONARY_URL",
            "\"$dictionaryUrl/lindera-ipadic-$versionName.zip\"",
        )
    }

    buildTypes {
        getByName("release") {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"))
            // The key of the debug builds: the app is not distributed.
            signingConfig = signingConfigs.getByName("debug")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        buildConfig = true
        compose = true
    }

    lint {
        warningsAsErrors = true
        // New versions of the dependencies are for Dependabot.
        disable += listOf("AndroidGradlePluginVersion", "GradleDependency", "NewerVersionAvailable")
    }
}

dependencies {
    implementation(rootProject)
    // Of the version of the compiler, which AGP brings.
    implementation(kotlin("stdlib"))
    implementation(platform("androidx.compose:compose-bom:2026.12.00"))
    implementation("androidx.compose.material3:material3")
    implementation("androidx.activity:activity-compose:1.13.1")
    implementation("androidx.lifecycle:lifecycle-viewmodel-compose:2.11.1")
    testImplementation("junit:junit:4.13.2")
}
