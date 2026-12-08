/*
 * chrono-protocol
 * build.gradle.kts
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

import java.security.MessageDigest
import java.nio.file.Files
import java.util.zip.ZipFile

plugins { `java-library`; `maven-publish`; signing }
group = "jp.co.chrono"
version = "1.0.0-rc.1"
java { sourceCompatibility = JavaVersion.VERSION_17; targetCompatibility = JavaVersion.VERSION_17 }
sourceSets.main { java.setSrcDirs(listOf("java")) }
tasks.withType<JavaCompile>().configureEach { options.compilerArgs.addAll(listOf("-Xlint:all", "-Werror")) }

// The native builder supplies a complete, hash-pinned AAR including notices.
// A release must verify the signed source AAR outside Gradle with a pinned key.
val candidate = providers.gradleProperty("chronoCandidateAar")
val expected = providers.gradleProperty("chronoCandidateSHA256")
val libraryAar = tasks.register<Zip>("libraryAar") {
    dependsOn(tasks.jar)
    inputs.property("candidateSHA256", expected)
    archiveBaseName.set("chrono-protocol-android")
    archiveExtension.set("aar")
    destinationDirectory.set(layout.buildDirectory.dir("outputs/aar"))
    doFirst {
        require(candidate.isPresent && expected.isPresent) { "explicit AAR and SHA256 required" }
        val input = file(candidate.get())
        require(input.isFile && !Files.isSymbolicLink(input.toPath())) { "regular candidate required" }
        val digest = input.inputStream().use { stream ->
            val hasher = MessageDigest.getInstance("SHA-256")
            val buffer = ByteArray(65536)
            while (true) { val count = stream.read(buffer); if (count < 0) break; hasher.update(buffer, 0, count) }
            hasher.digest().joinToString("") { "%02x".format(it) }
        }
        require(digest == expected.get() && digest.matches(Regex("[a-f0-9]{64}"))) { "candidate digest mismatch" }
        ZipFile(input).use { zip ->
            val names = zip.entries().asSequence().map { it.name }.toList()
            require(names.size == names.toSet().size && names.none { it.startsWith("/") || ".." in it.split('/') || '\\' in it })
            require(listOf("AndroidManifest.xml", "classes.jar", "jni/arm64-v8a/libchrono_protocol_jni.so").all { it in names })
            require(names.any { it.startsWith("assets/chrono-protocol-notices/") })
        }
    }
    from(provider { zipTree(file(candidate.get())) }) { exclude("classes.jar") }
    from(tasks.jar.flatMap { it.archiveFile }) { rename { "classes.jar" } }
    isPreserveFileTimestamps = false
    isReproducibleFileOrder = true
    duplicatesStrategy = DuplicatesStrategy.FAIL
}
tasks.assemble { dependsOn(libraryAar) }
publishing {
    publications {
        create<MavenPublication>("chrono") {
            artifactId = "chrono-protocol-android"
            artifact(libraryAar)
            pom {
                name.set("chrono-protocol Android")
                description.set("Pre-release arm64-v8a JNI/Java binding; minSdk 26")
                licenses { license { name.set("MIT (own code); dependencies retain their terms"); url.set("https://opensource.org/license/mit") } }
            }
        }
    }
    repositories { maven { name = "LocalCandidate"; url = layout.buildDirectory.dir("maven").get().asFile.toURI() } }
}

// Central-compatible detached PGP signing, with keys supplied externally.
// Unsigned local tests must opt in; absent release keys fail closed.
signing {
    isRequired = !providers.gradleProperty("chronoUnsignedLocalCandidate").map { it == "true" }.getOrElse(false)
    val key = providers.environmentVariable("CHRONO_MAVEN_SIGNING_KEY").orNull
    if (key != null) {
        useInMemoryPgpKeys(key, providers.environmentVariable("CHRONO_MAVEN_SIGNING_PASSWORD").orNull)
    }
    sign(publishing.publications["chrono"])
}
