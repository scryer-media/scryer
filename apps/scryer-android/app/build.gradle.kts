plugins {
    alias(libs.plugins.android.application)
}

// The app ships the Scryer release it was built from, so it takes the server
// crate's version rather than keeping one of its own.
val cargoManifest = rootProject.file("../../crates/scryer/Cargo.toml")
val serverVersion: String = run {
    var inPackage = false
    var found: String? = null
    for (raw in cargoManifest.readLines()) {
        val line = raw.trim()
        if (line.startsWith("[")) {
            inPackage = line == "[package]"
            continue
        }
        if (inPackage) {
            val match = Regex("""^version\s*=\s*"([^"]+)"""").find(line)
            if (match != null) {
                found = match.groupValues[1]
                break
            }
        }
    }
    found ?: error("No [package] version in $cargoManifest")
}

// Version code, in decimal digits: (major * 1000 + minor) * 1000 + patch.
// 0.24.1 is 24001.
val serverVersionCode: Int = run {
    val core = Regex("""^(\d+)\.(\d+)\.(\d+)""").find(serverVersion)
        ?: error("Server version $serverVersion is not major.minor.patch")
    val (major, minor, patch) = core.destructured.toList().map { it.toInt() }
    require(major <= 2000) { "Major version above 2000 does not fit a version code: $serverVersion" }
    require(minor < 1000) { "Minor version 1000 or above does not fit a version code: $serverVersion" }
    require(patch < 1000) { "Patch version 1000 or above does not fit a version code: $serverVersion" }
    (major * 1000 + minor) * 1000 + patch
}

val abi = "arm64-v8a"

// The server binary is an input, never part of the source tree:
// -PscryerNativeDir=<dir> holding arm64-v8a/libscryer.so.
val scryerNativeDir: String? = providers.gradleProperty("scryerNativeDir").orNull
if (scryerNativeDir != null) {
    val dir = file(scryerNativeDir)
    require(dir.isDirectory) { "scryerNativeDir $dir is not a directory" }
    require(File(dir, "$abi/libscryer.so").isFile) { "scryerNativeDir $dir holds no $abi/libscryer.so" }
}

android {
    namespace = "media.scryer.app"
    compileSdk = 36
    buildToolsVersion = "36.0.0"

    defaultConfig {
        applicationId = "media.scryer.app"
        minSdk = 30
        targetSdk = 36
        versionName = serverVersion
        versionCode = serverVersionCode
        ndk {
            abiFilters += abi
        }
    }

    sourceSets {
        getByName("main") {
            if (scryerNativeDir != null) jniLibs.directories.add(scryerNativeDir)
        }
    }

    packaging {
        jniLibs {
            // The server runs as a process from nativeLibraryDir, so the
            // library is extracted at install time.
            useLegacyPackaging = true
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_21
        targetCompatibility = JavaVersion.VERSION_21
    }

    buildFeatures {
        buildConfig = true
    }

    lint {
        warningsAsErrors = true
        abortOnError = true
        checkReleaseBuilds = true
        lintConfig = file("lint.xml")
    }

    testOptions {
        unitTests.isReturnDefaultValues = false
    }
}

kotlin {
    jvmToolchain(21)
}

dependencies {
    implementation(libs.androidx.core)
    implementation(libs.androidx.activity)
    implementation(libs.androidx.webkit)
    constraints {
        implementation(libs.androidx.lifecycle.runtime)
    }
    testImplementation(libs.junit)
}
