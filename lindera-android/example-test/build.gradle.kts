// The tests of the example (example/), in an app of their own: they drive the
// app from outside, as one who uses it does, so that it is tested as R8 left
// it. (Tests in the process of an app share its libraries, and would need rules
// that keep what R8 removes.)

plugins { id("com.android.test") }

android {
    namespace = "dev.lindera.example.test"
    compileSdk = 37
    buildToolsVersion = "37.0.0"
    targetProjectPath = ":example"
    experimentalProperties["android.experimental.self-instrumenting"] = true

    defaultConfig {
        minSdk = 26
        targetSdk = 37
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }

    // The release build of the app is the one that R8 shrinks.
    buildTypes { create("release") { signingConfig = signingConfigs.getByName("debug") } }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

dependencies {
    implementation("androidx.test:runner:1.7.0")
    implementation("androidx.test.ext:junit:1.3.0")
    implementation("androidx.test.uiautomator:uiautomator:2.4.1")
}

/** The archive of IPADIC that the tests serve to the example, which the library builds. */
abstract class DictionaryTask : DefaultTask() {
    @get:InputFiles
    @get:PathSensitive(PathSensitivity.NAME_ONLY)
    abstract val archive: ConfigurableFileCollection

    @get:OutputDirectory abstract val outputDirectory: DirectoryProperty

    @TaskAction
    fun copy() {
        val output = outputDirectory.get().asFile
        output.deleteRecursively()
        archive.singleFile.copyTo(output.resolve("lindera-ipadic.zip"))
    }
}

val dictionary = configurations.dependencyScope("dictionary")
val dictionaryFiles = configurations.resolvable("dictionaryFiles") { extendsFrom(dictionary.get()) }

dependencies { dictionary(project(mapOf("path" to ":", "configuration" to "dictionary"))) }

val copyDictionary =
    tasks.register<DictionaryTask>("copyDictionary") { archive.from(dictionaryFiles) }

androidComponents {
    onVariants { variant ->
        variant.sources.assets?.addGeneratedSourceDirectory(
            copyDictionary,
            DictionaryTask::outputDirectory,
        )
    }
}
