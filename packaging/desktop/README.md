# Local desktop release publisher

The Mac build machine runs `publish-main.sh <dedicated-build-directory>` periodically via a user LaunchAgent. It uses the authenticated GitHub CLI, official Rust toolchain, Xcode command-line tools and Homebrew MinGW-w64. No GitHub Actions or cloud runner is invoked.

Every observed new main HEAD gets a draft release with three direct downloads and a checksum manifest. After the native Mac verification and Windows PE checks, the draft is published; GitHub's latest release pointer is updated only if the commit is still main HEAD. A failed build leaves the previous downloads intact. A subsequent interval retries. Multiple pushes while offline or building are coalesced to the current HEAD. The website links to stable latest-release asset URLs, and its changelog reads the versioned release feed. Published preview builds are intentionally marked as previews in the title and notes; they are published as ordinary GitHub releases to support the stable latest-download URLs. Existing app updater requires versioned notarized releases, so these previews are for manual installation.

Windows cross-builds are structurally verified but require separate physical Windows runtime testing. macOS is ad-hoc signed, not notarized. No credentials are stored in the project. The build machine must be online, logged in, authenticated with GitHub CLI and have sufficient free disk space. Leave at least 8 GiB available.

Use `launchctl print gui/$(id -u)/app.hooop.desktop-publisher` on the build Mac for status and inspect the configured log. Stop it with `launchctl bootout gui/$(id -u)/app.hooop.desktop-publisher` if needed.
