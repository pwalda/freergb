# Releasing

1. Set `version` in the root `Cargo.toml` (the app takes its version from there;
   `tauri.conf.json` has none). Use `X.Y.Z-beta.N` for pre-releases.
2. Commit, then tag and push: `git tag vX.Y.Z && git push origin main vX.Y.Z`.
3. The `Release` workflow checks that the tag matches the version, builds the
   Windows installer and the Linux AppImage, .deb and .rpm, and opens a **draft**
   GitHub Release with them and `SHA256SUMS.txt`. A version with `-` is marked
   as a pre-release.
4. Fill in the draft's notes from `.github/release-notes.md`: what's new, measured
   tray numbers, known issues. Then publish it.
5. Publishing runs `Update feed`: the release's `latest.json` goes to the
   `updates` branch and running apps offer the update (checked at start and
   daily). Its "What's new" section is what the app shows, so write that before
   publishing. Pre-releases are offered too; drafts never.

## Updater key

Installers carry a `.sig` the app checks against `plugins.updater.pubkey` in
`crates/freergb-app/tauri.conf.json`. Keep the private key out of the repository:

    npx @tauri-apps/cli@2 signer generate -w ~/.tauri/freergb-updater.key

Put the public key (`.key.pub`) in `tauri.conf.json`, and the private key and its
password in the repository secrets `TAURI_SIGNING_PRIVATE_KEY` and
`TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. Without them releases build but offer no
update. Losing the key means installed apps can no longer update themselves.

## Signing

Windows builds ship unsigned. The workflow still has a SignPath step, off unless the
repository variable `SIGNPATH_ENABLED` is `true`.

## Microsoft Store package

Run the `Store package` workflow by hand. It gives two downloads:

- `store-upload`: the unsigned package for Partner Center. The Store signs it.
- `store-test`: the same package signed with a certificate made for that run, to try first.

To try it, uninstall the normal freeRGB (both want OpenRGB's port), then in PowerShell as
administrator, in the unpacked folder:

    Import-Certificate -FilePath freeRGB-test.cer -CertStoreLocation Cert:\LocalMachine\TrustedPeople
    Add-AppxPackage freeRGB-test.msix

Afterwards uninstall freeRGB in Settings > Apps and remove the certificate:

    Get-ChildItem Cert:\LocalMachine\TrustedPeople | Where-Object Subject -eq 'CN=78EF58C1-D40D-4214-AFEA-8F0315F75103' | Remove-Item

The Store's version number differs from ours, because it may not start with 0:
`tools/ci/msix-version.sh` turns 0.1.0-beta.3 into 1.1.3.0. The package keeps OpenRGB's
settings in the SYSTEM account's profile and cannot install PawnIO; users get that themselves.
