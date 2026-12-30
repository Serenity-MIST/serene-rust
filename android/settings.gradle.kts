// Serene for Android. It is built on GitHub (.github/workflows/build.yml); here: ./gradlew assembleStandardRelease
pluginManagement { repositories { google(); mavenCentral(); gradlePluginPortal() } }
dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories { google(); mavenCentral() }
}
rootProject.name = "Serene"
include(":app")
