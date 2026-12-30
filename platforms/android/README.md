# Android AppBrowser

**Status:** Active

The Android host is a Kotlin/Jetpack Compose app in this Gradle project. Its
APL/APF/APS interpreter and AppView are the Kotlin implementation of the shared
APEX semantics.

The gallery assets come from
[`../../gallery/`](../../gallery/) via the Gradle source set.

From the repository root:

```sh
cd platforms/android
./gradlew testDebugUnitTest
./gradlew assembleDebug
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

The debug APK is written to
`platforms/android/app/build/outputs/apk/debug/app-debug.apk`.
