// The Android library (AAR) of Lindera, built from lindera-java: its Java
// sources (lindera-java/src/main/java), and its crate, which cargo-ndk builds
// for each ABI. What differs on Android is in src/main/java.

import javax.inject.Inject
import org.gradle.process.ExecOperations

plugins {
    id("com.android.library") version "9.5.3"
    id("com.diffplug.spotless") version "8.12.0"
    `maven-publish`
}

/** The root of the repository. */
val repository: Directory = layout.projectDirectory.dir("..")

/** The version of the workspace: the native library and the Java library compare theirs. */
val linderaVersion: String =
    providers
        .fileContents(repository.file("Cargo.toml"))
        .asText
        .map { Regex("""(?m)^version = "(.*)"$""").find(it)!!.groupValues[1] }
        .get()

/** The ABIs to build, which `-Plindera.abis=x86_64` narrows for the tests on an emulator. */
val linderaAbis: List<String> =
    providers
        .gradleProperty("lindera.abis")
        .getOrElse("arm64-v8a,armeabi-v7a,x86_64,x86")
        .split(",")

/** What the library of a release is built with besides the default features of the crate. */
val linderaFeatures: List<String> =
    providers
        .gradleProperty("lindera.features")
        .map { listOf("--features", it) }
        .getOrElse(listOf())

val linderaMinSdk = 26

group = "dev.lindera"

version = linderaVersion

android {
    namespace = "dev.lindera"
    compileSdk = 37
    buildToolsVersion = "37.0.0"
    ndkVersion = "30.0.16248370"

    defaultConfig {
        minSdk = linderaMinSdk
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        consumerProguardFiles("consumer-rules.pro")
        // What an app has to be compiled with, which is ours unless it is said: the library has
        // nothing of a newer Android in its API.
        aarMetadata { minCompileSdk = linderaMinSdk }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    sourceSets {
        getByName("main") { java.directories.add("../lindera-java/src/main/java") }
        // The files the tests on a device read, which are those of the
        // tests of the other bindings.
        getByName("androidTest") {
            assets.directories.add("../resources/dependency")
            assets.directories.add("../resources/training")
            assets.directories.add("../resources/user_dict")
        }
    }

    lint {
        warningsAsErrors = true
        // New versions of the dependencies are for Dependabot.
        disable += listOf("AndroidGradlePluginVersion", "GradleDependency", "NewerVersionAvailable")
    }

    publishing { singleVariant("release") { withSourcesJar() } }
}

dependencies {
    // The nullness annotations (@NullMarked, @Nullable).
    api("org.jspecify:jspecify:1.0.1")
    testImplementation("junit:junit:4.13.2")
    androidTestImplementation("androidx.test:runner:1.7.0")
    androidTestImplementation("androidx.test.ext:junit:1.3.0")
    // The Kotlin code of the docs, of the version of the compiler, which AGP brings.
    androidTestImplementation(kotlin("stdlib"))
}

tasks.withType<JavaCompile>().configureEach {
    // `options` warns that the Java of the compiler is newer than 17.
    options.compilerArgs.addAll(listOf("-Xlint:all,-options", "-Werror"))
}

/** Builds the crate lindera-java for each ABI, in the layout of jniLibs. */
abstract class CargoNdkTask @Inject constructor(private val processes: ExecOperations) :
    DefaultTask() {
    @get:Input abstract val abis: ListProperty<String>

    @get:Input abstract val minSdk: Property<Int>

    @get:Input abstract val cargoArguments: ListProperty<String>

    @get:Internal abstract val workspace: DirectoryProperty

    @get:Internal abstract val dictionaryCache: Property<String>

    @get:Internal abstract val ndk: DirectoryProperty

    @get:OutputDirectory abstract val outputDirectory: DirectoryProperty

    init {
        // Cargo knows what has changed.
        outputs.upToDateWhen { false }
    }

    @TaskAction
    fun build() {
        val output = outputDirectory.get().asFile
        output.deleteRecursively()
        output.mkdirs()
        processes.exec {
            workingDir = workspace.get().asFile
            environment("ANDROID_NDK_HOME", ndk.get().asFile.path)
            environment("LINDERA_BUILD_DICTIONARY_CACHE_DIR", dictionaryCache.get())
            commandLine(
                listOf("cargo", "ndk", "-P", minSdk.get().toString(), "-o", output.path) +
                    abis.get().flatMap { listOf("-t", it) } +
                    listOf("build", "--locked", "-p", "lindera-java") +
                    cargoArguments.get(),
            )
        }
    }
}

/** Writes Version.java, from the template of lindera-java, which Maven fills in there. */
abstract class VersionTask : DefaultTask() {
    @get:Input abstract val version: Property<String>

    @get:InputDirectory
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val templates: DirectoryProperty

    @get:OutputDirectory abstract val outputDirectory: DirectoryProperty

    @TaskAction
    fun write() {
        val file = "dev/lindera/Version.java"
        val template = templates.file(file).get().asFile.readText()
        val source = template.replace("\${project.version}", version.get())
        check(source != template) { "$file has no \${project.version} to fill in" }
        outputDirectory.file(file).get().asFile.apply { parentFile.mkdirs() }.writeText(source)
    }
}

/**
 * Builds IPADIC on this machine, with the files that lindera-ipadic-<version>.zip of a release has,
 * in the same directory.
 */
abstract class DictionaryTask @Inject constructor(private val processes: ExecOperations) :
    DefaultTask() {
    @get:Input abstract val version: Property<String>

    @get:Internal abstract val workspace: DirectoryProperty

    @get:Internal abstract val dictionaryCache: Property<String>

    @get:OutputDirectory abstract val outputDirectory: DirectoryProperty

    init {
        // Cargo knows what has changed.
        outputs.upToDateWhen { false }
    }

    @TaskAction
    fun build() {
        val root = workspace.get().asFile
        processes.exec {
            workingDir = root
            environment("LINDERA_BUILD_DICTIONARY_CACHE_DIR", dictionaryCache.get())
            commandLine(
                listOf("cargo", "build", "--locked", "-p", NAME, "--features", "embed-ipadic"),
            )
        }
        // The cache has a directory for each version and format of the dictionaries.
        val metadata = root.resolve("lindera-dictionary/src/dictionary/metadata.rs").readText()
        val format =
            Regex("""DICTIONARY_FORMAT_VERSION: u32 = (\d+)""").find(metadata)!!.groupValues[1]
        val built = File(dictionaryCache.get()).resolve("${version.get()}-fmt$format/$NAME")
        val output = outputDirectory.get().asFile
        output.deleteRecursively()
        built.copyRecursively(output.resolve(NAME))
        // The record of the cache is not a part of the dictionary (release.yml).
        output.resolve("$NAME/build_inputs.json").delete()
        root.resolve("$NAME/NOTICE.txt").copyTo(output.resolve("$NAME/NOTICE.txt"))
    }

    private companion object {
        const val NAME = "lindera-ipadic"
    }
}

/** Where the builds keep IPADIC, which the tests need: the place the environment says, or ours. */
val linderaDictionaryCache: String =
    providers
        .environmentVariable("LINDERA_BUILD_DICTIONARY_CACHE_DIR")
        .getOrElse(repository.dir("target/dictionary-cache").asFile.path)

val dictionary =
    tasks.register<DictionaryTask>("dictionary") {
        version = linderaVersion
        workspace = repository
        dictionaryCache = linderaDictionaryCache
    }

val dictionaryArchive =
    tasks.register<Zip>("dictionaryArchive") {
        from(dictionary.flatMap { it.outputDirectory })
        archiveFileName = "lindera-ipadic-$linderaVersion.zip"
        destinationDirectory = layout.buildDirectory.dir("dictionary")
    }

// For the tests of the example, which serve it as the release page does.
configurations.consumable("dictionary")

artifacts.add("dictionary", dictionaryArchive)

val generateVersion =
    tasks.register<VersionTask>("generateVersion") {
        version = linderaVersion
        templates = repository.dir("lindera-java/src/main/java-templates")
    }

androidComponents {
    onVariants { variant ->
        variant.sources.java?.addGeneratedSourceDirectory(
            generateVersion,
            VersionTask::outputDirectory,
        )
        // The library of the tests (debug) has the hooks they call, and IPADIC;
        // that of the release has the default features, as the jar.
        val name = variant.name.replaceFirstChar { it.uppercase() }
        val cargo =
            tasks.register<CargoNdkTask>("cargoNdk$name") {
                abis = linderaAbis
                minSdk = linderaMinSdk
                cargoArguments =
                    if (variant.buildType == "debug")
                        listOf("--features", "test-hooks,embed-ipadic")
                    else listOf("--release") + linderaFeatures
                workspace = repository
                dictionaryCache = linderaDictionaryCache
                ndk = sdkComponents.ndkDirectory
            }
        variant.sources.jniLibs?.addGeneratedSourceDirectory(cargo, CargoNdkTask::outputDirectory)
        // The dictionary the tests copy to the files of their app, and load by its path.
        variant.androidTest
            ?.sources
            ?.assets
            ?.addGeneratedSourceDirectory(dictionary, DictionaryTask::outputDirectory)
    }
}

// The Javadoc of the public API, whose warnings fail the build, as that of
// lindera-java.
val javadoc =
    tasks.register<Javadoc>("javadoc") {
        source(
            "src/main/java",
            "../lindera-java/src/main/java",
            generateVersion.flatMap { it.outputDirectory },
        )
        classpath = configurations["releaseCompileClasspath"]
        title = "Lindera $linderaVersion for Android"
        (options as StandardJavadocDocletOptions).apply {
            addBooleanOption("Xdoclint:all", true)
            addBooleanOption("Werror", true)
            encoding = "UTF-8"
            source = "17"
        }
    }

val javadocJar =
    tasks.register<Jar>("javadocJar") {
        archiveClassifier = "javadoc"
        from(javadoc)
    }

publishing {
    publications {
        register<MavenPublication>("release") {
            artifactId = "lindera-android"
            afterEvaluate { from(components["release"]) }
            artifact(javadocJar)
            pom {
                name = "Lindera for Android"
                description =
                    "Android binding for Lindera, a morphological analysis engine for CJK text."
                url = "https://github.com/lindera/lindera"
                licenses {
                    license {
                        name = "MIT License"
                        url = "https://opensource.org/license/mit"
                    }
                }
                developers {
                    developer {
                        name = "Minoru Osuka"
                        url = "https://github.com/mosuka"
                    }
                }
                scm {
                    connection = "scm:git:https://github.com/lindera/lindera.git"
                    developerConnection = "scm:git:git@github.com:lindera/lindera.git"
                    url = "https://github.com/lindera/lindera"
                }
            }
        }
    }
    // Where a release takes the files from (scripts/package_lindera_android.sh).
    repositories {
        maven {
            name = "build"
            url = uri(layout.buildDirectory.dir("maven"))
        }
    }
}

// The pom says all there is to say of the library.
tasks.withType<GenerateModuleMetadata>().configureEach { enabled = false }

tasks.withType<Test>().configureEach {
    // The pages the test reads.
    inputs.files(
        repository.dir("docs/src/lindera-android"),
        repository.dir("docs/ja/src/lindera-android"),
        fileTree("example/src"),
        fileTree("src/androidTest"),
        "README.md",
        "README_ja.md",
    )
    systemProperty("lindera.repository", repository.asFile.path)
}

spotless {
    kotlin {
        target("src/*/kotlin/**/*.kt", "example/src/*/kotlin/**/*.kt")
        ktfmt().kotlinlangStyle()
    }
    kotlinGradle {
        target("*.gradle.kts", "example/*.gradle.kts", "example-test/*.gradle.kts")
        ktfmt().kotlinlangStyle()
    }
    java {
        target("src/*/java/**/*.java", "example-test/src/*/java/**/*.java")
        googleJavaFormat("2.0.0")
    }
}
