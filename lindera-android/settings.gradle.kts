// The Android library of Lindera (dev.lindera:lindera-android), an app that
// uses it (example/), and the tests of that app (example-test/).

pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}

dependencyResolutionManagement {
    repositoriesMode = RepositoriesMode.FAIL_ON_PROJECT_REPOS
    repositories {
        google()
        mavenCentral()
    }
}

rootProject.name = "lindera-android"

include(":example", ":example-test")
