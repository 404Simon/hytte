import groovy.json.JsonSlurper
import java.util.Properties

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
}

val MIN_SDK = 26
val ABIS = listOf("arm64-v8a", "armeabi-v7a", "x86_64")

val repository: Directory = rootProject.layout.projectDirectory.dir("../..")

val keystore = Properties().apply {
    rootProject.file("keystore.properties").takeIf(File::exists)?.inputStream()?.use(::load)
}

val appVersion = providers.fileContents(repository.file("Cargo.toml")).asText.get()
    .lineSequence().first { it.startsWith("version = ") }.substringAfter('"').substringBefore('"')

val certificatesVersion = providers.fileContents(repository.file("Cargo.lock")).asText.get()
    .substringAfter("name = \"rustls-platform-verifier-android\"\nversion = \"").substringBefore('"')

val chosenAbis: List<String> = providers.gradleProperty("abis").map { it.split(",") }.getOrElse(ABIS)

android {
    namespace = "com.hytte.app"
    compileSdk {
        version = release(37) { minorApiLevel = 1 }
    }

    ndkVersion = "28.2.13676358"

    defaultConfig {
        applicationId = "com.hytte.app"
        minSdk = MIN_SDK
        targetSdk = 36
        versionCode = appVersion.split(".").fold(0) { code, part -> code * 1000 + part.toInt() }
        versionName = appVersion
    }

    signingConfigs {
        if (keystore.isNotEmpty()) {
            create("release") {
                storeFile = rootProject.file(keystore.getProperty("storeFile"))
                storePassword = keystore.getProperty("storePassword")
                keyAlias = keystore.getProperty("keyAlias")
                keyPassword = keystore.getProperty("keyPassword")
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
            signingConfig = signingConfigs.findByName("release") ?: signingConfigs.getByName("debug")
        }
    }

    splits.abi {
        isEnable = true
        reset()
        include(*chosenAbis.toTypedArray())
    }

    buildFeatures.compose = true

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_21
        targetCompatibility = JavaVersion.VERSION_21
    }

    testOptions.unitTests.isIncludeAndroidResources = true

    packaging.resources.excludes += "/META-INF/{AL2.0,LGPL2.1}"
}

val fonts = configurations.create("fonts") { isTransitive = false }
val robolectricAndroid = configurations.create("robolectricAndroid") { isTransitive = false }

abstract class FontResources : DefaultTask() {
    @get:InputFiles
    @get:PathSensitive(PathSensitivity.NAME_ONLY)
    abstract val fonts: ConfigurableFileCollection

    @get:OutputDirectory
    abstract val output: DirectoryProperty

    @TaskAction
    fun copy() {
        val directory = output.dir("font").get().asFile.apply { mkdirs() }
        fonts.forEach { font ->
            font.copyTo(directory.resolve("${font.name.substringBefore("[").lowercase()}.ttf"), overwrite = true)
        }
    }
}

abstract class TextResources : DefaultTask() {
    @get:InputFile
    @get:PathSensitive(PathSensitivity.NONE)
    abstract val english: RegularFileProperty

    @get:InputFile
    @get:PathSensitive(PathSensitivity.NONE)
    abstract val german: RegularFileProperty

    @get:OutputDirectory
    abstract val output: DirectoryProperty

    @TaskAction
    fun write() {
        val english = texts(english)
        val placeholders = english.mapValues { (_, text) -> PLACEHOLDER.findAll(text).map { it.groupValues[1] }.toList() }
        write("values", english, placeholders)
        write("values-de", texts(german), placeholders)
    }

    private fun texts(file: RegularFileProperty) =
        (JsonSlurper().parse(file.get().asFile) as Map<*, *>).filterKeys { it != "email" }.let(::flatten).toMap()

    private fun flatten(texts: Map<*, *>): List<Pair<String, String>> = texts.flatMap { (key, value) ->
        if (value is Map<*, *>) flatten(value).map { (name, text) -> "${key}_$name" to text }
        else listOf("$key" to "$value")
    }

    private fun write(folder: String, texts: Map<String, String>, placeholders: Map<String, List<String>>) {
        val strings = texts.map { (name, text) ->
            val numbered = text.replace("%", if (placeholders.getValue(name).isEmpty()) "%" else "%%")
                .replace(PLACEHOLDER) { "%${placeholders.getValue(name).indexOf(it.groupValues[1]) + 1}\$s" }
            "    <string name=\"$name\">${escaped(numbered)}</string>\n"
        }
        output.dir(folder).get().asFile.apply { mkdirs() }.resolve("strings.xml")
            .writeText(strings.joinToString("", "<resources>\n", "</resources>\n"))
    }

    private fun escaped(text: String) = text.replace("&", "&amp;").replace("<", "&lt;")
        .replace("\\", "\\\\").replace("'", "\\'").replace("\"", "\\\"").replace("\n", "\\n")

    private companion object {
        val PLACEHOLDER = Regex("""\{(\w+)}""")
    }
}

abstract class CargoTask @Inject constructor(private val process: ExecOperations) : DefaultTask() {
    @get:InputFiles
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val sources: ConfigurableFileCollection

    @get:Internal
    abstract val workspace: DirectoryProperty

    @get:OutputDirectory
    abstract val output: DirectoryProperty

    protected fun cargo(vararg arguments: String, environment: Map<String, String> = emptyMap()) {
        process.exec {
            workingDir(workspace)
            environment(environment)
            commandLine("cargo", *arguments)
        }
    }
}

abstract class NativeLibraries @Inject constructor(process: ExecOperations) : CargoTask(process) {
    @get:Internal
    abstract val ndk: DirectoryProperty

    @get:Input
    abstract val abis: ListProperty<String>

    @get:Input
    abstract val minSdk: Property<Int>

    @TaskAction
    fun build() = cargo(
        "ndk", "--platform", "${minSdk.get()}", "-o", output.get().asFile.path,
        *abis.get().flatMap { listOf("-t", it) }.toTypedArray(),
        "build", "--profile", "small", "--locked", "-p", "hytte-android",
        environment = mapOf(
            "ANDROID_NDK_HOME" to ndk.get().asFile.path,
            "CARGO_PROFILE_SMALL_STRIP" to "symbols",
        ),
    )
}

abstract class KotlinBindings @Inject constructor(process: ExecOperations) : CargoTask(process) {
    @TaskAction
    fun generate() {
        cargo("build", "--locked", "-p", "hytte-android")
        cargo(
            "run", "--locked", "-p", "hytte-android", "--features", "bindgen", "--bin", "uniffi-bindgen", "--",
            "generate", "target/debug/${System.mapLibraryName("hytte_android")}",
            "--language", "kotlin", "--no-format", "--out-dir", output.get().asFile.path,
        )
    }
}

tasks.withType<CargoTask>().configureEach {
    workspace = repository
    sources.from(
        listOf("Cargo.lock", "Cargo.toml", "rust-toolchain.toml").map(repository::file),
        listOf("android", "api", "client", "core", "ics", "texts").map { repository.dir("crates/hytte-$it") },
        repository.dir("locales"),
    )
}

val fontResources = tasks.register<FontResources>("fontResources") { fonts.from(configurations["fonts"]) }
val textResources = tasks.register<TextResources>("textResources") {
    english = repository.file("locales/en.json")
    german = repository.file("locales/de.json")
}
val kotlinBindings = tasks.register<KotlinBindings>("kotlinBindings")
val nativeLibraries = tasks.register<NativeLibraries>("nativeLibraries") {
    ndk = androidComponents.sdkComponents.ndkDirectory
    abis = chosenAbis
    minSdk = MIN_SDK
}

val robolectricImages = tasks.register<Sync>("robolectricImages") {
    from(robolectricAndroid)
    into(layout.buildDirectory.dir("robolectric"))
}

tasks.withType<Test>().configureEach {
    dependsOn(robolectricImages)
    systemProperty("robolectric.offline", true)
    systemProperty("robolectric.dependency.dir", layout.buildDirectory.dir("robolectric").get().asFile.path)
}

androidComponents.onVariants { variant ->
    variant.sources.res?.addGeneratedSourceDirectory(fontResources, FontResources::output)
    variant.sources.res?.addGeneratedSourceDirectory(textResources, TextResources::output)
    variant.sources.kotlin?.addGeneratedSourceDirectory(kotlinBindings, KotlinBindings::output)
    variant.sources.jniLibs?.addGeneratedSourceDirectory(nativeLibraries, NativeLibraries::output)
}

dependencies {
    fonts(variantOf(libs.font.figtree) { artifactType("ttf") })
    fonts(variantOf(libs.font.sofia) { artifactType("ttf") })

    robolectricAndroid(libs.robolectric.android)

    implementation(platform(libs.androidx.compose.bom))
    implementation(libs.androidx.activity.compose)
    implementation(libs.androidx.appcompat)
    implementation(libs.androidx.compose.foundation)
    implementation(libs.androidx.compose.material3)
    implementation(libs.androidx.core)
    implementation(libs.androidx.core.remoteviews)
    implementation(libs.androidx.core.splashscreen)
    implementation(libs.androidx.lifecycle.runtime.compose)
    implementation(variantOf(libs.jna) { artifactType("aar") })
    implementation(libs.kotlinx.coroutines.android)
    implementation(libs.lucide)
    implementation("org.rustls:rustls-platform-verifier:$certificatesVersion")

    debugImplementation(libs.androidx.compose.ui.test.manifest)

    testImplementation(platform(libs.androidx.compose.bom))
    testImplementation(libs.androidx.compose.ui.test.junit4)
    testImplementation(libs.junit)
    testImplementation(libs.robolectric)
}
