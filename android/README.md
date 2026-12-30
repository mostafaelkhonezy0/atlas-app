# Freezer for Android

The phone side of Freezer: one folder, shared with the computer. This directory is the app; the
folder screen is here and the sync engine lands behind it.

## What is here

- `app/src/main/java/app/freezer/ui/Theme.kt` — the same greys, the same snowflake blue, IBM Plex Sans,
  the same 14 dp corners as the Windows build. No other colour.
- `app/src/main/java/app/freezer/ui/SharedFolderScreen.kt` — the shared folder: the header, the empty
  folder with the way to connect it, and the note about where the files travel.
- `app/src/main/res/drawable/ic_launcher_foreground.xml` — the app icon, drawn from the same mark.

## Building it

There is no Gradle wrapper checked in yet; the build uses Gradle 8.7 directly:

```
cd android
gradle :app:assembleDebug
```

`.github/workflows/android.yml` does that on every push that touches this directory, then installs
the APK on an emulator and uploads a picture of the screen as `android-screens`.

## What comes next

The sync itself: pairing with a code or a QR, a copy straight across when both devices are on the
same Wi-Fi, and an encrypted relay (Cloudflare Workers) for when they are not. The same Rust engine
serves both builds, so the rules for conflicts and retries are written once.
