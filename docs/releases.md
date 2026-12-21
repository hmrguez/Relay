# Publishing Relay for macOS

## One-time setup on the signing Mac

1. Confirm `security find-identity -v -p codesigning` lists a **Developer ID Application** identity. It must include its exportable private key. Use Xcode → Settings → Accounts → Manage Certificates to create one if needed.
2. Sign in to [account.apple.com](https://account.apple.com/) with the Apple Account on that developer team. Under **Sign-In and Security → App-Specific Passwords**, generate one for Relay notarization. Keep your regular account password out of CI.
3. Check `gh auth status` for access to manage Actions secrets in `hmrguez/Relay`. From the repository root in Terminal, run the following command and enter your Apple Account email and app-specific password. Approve access to the selected identity when macOS asks.

```sh
swift scripts/setup-release.swift
```

The helper sends one repository Actions secret, `RELAY_RELEASE`, directly to GitHub through `gh secret set`. It includes the selected certificate and private key in a password-protected PKCS#12, its generated password, the team ID, the notarization login and a separate Sparkle signing key pair. No personal access token or provisioning profile goes into the secret. Rerun the helper after certificate renewal or password rotation.

The helper generates the Sparkle key once and reuses the **dev.relay.ide.sparkle** password item for **hmrguez/Relay** in your login Keychain. Back up this key securely. Restore it on a replacement signing Mac before running the helper there. CI verifies the previous stable feed with the configured key to catch accidental key changes.

Treat access to the secret as access to your signing key. Limit repository write access and review workflow and script changes. For stronger protection, put the secret in a GitHub environment restricted to main and configure the release job to use that environment before switching away from the repository secret.

## Release and verification

Follow the [version instructions](../CONTRIBUTING.md#apple-silicon-builds-and-releases) and push to main. Only a new release version needs the secret. On a fresh macOS runner the release job imports the identity into a temporary keychain, signs with hardened runtime and a secure timestamp, and submits a ZIP to Apple. It requires an Accepted result, staples and validates the ticket on Relay.app, checks Gatekeeper and creates the final release ZIP. A signing or notarization failure stops publication. Correct the problem and rerun the failed job. For Apple rejections look up the submission ID with `xcrun notarytool log` using your local notarization credentials.

## In-app updates

CI embeds [Sparkle](https://sparkle-project.org/documentation/) from a checksum-pinned release and signs its helpers before signing Relay. After stapling, CI signs the final ZIP and publishes its signed `appcast.xml` beside it. Relay uses [GitHub’s latest release asset URL](https://docs.github.com/en/repositories/releasing-projects-on-github/linking-to-releases) for that feed. Keep the repository public and leave prereleases out of Latest. The app verifies the feed and archive before extraction. Local builds and intermediate Actions artifacts have no production signing key or updater framework and offer to open Releases instead.

To test the packaging and native updater locally, run `make build`, `bash .github/scripts/sparkle.sh` and `bash .github/scripts/updates.test.sh`. This uses a disposable copy and test key. To verify a full upgrade after publishing two stable versions, install the older signed version, choose **Relay → Check for Updates…**, accept the newer version and confirm the relaunched app reports it is up to date.

Download the release ZIP, expand it in Finder and move Relay.app into Applications. To inspect the result locally, run

```sh
codesign --verify --deep --strict --verbose=2 /Applications/Relay.app
xcrun stapler validate /Applications/Relay.app
spctl --assess --type execute --verbose=2 /Applications/Relay.app
```

See [Apple’s notarization guide](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution) and [GitHub’s macOS signing guide](https://docs.github.com/en/actions/how-tos/deploy/deploy-to-third-party-platforms/sign-xcode-applications).
