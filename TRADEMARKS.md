# CueFloat and DevPicon marks

DevPicon uses the CueFloat name and app icon to identify official releases. The code license grants no trademark rights in CueFloat, its icon, or the DevPicon name and branding.

You may identify and redistribute an unchanged official release under its original name and icon. You may refer to CueFloat and DevPicon accurately in a review, tutorial, compatibility statement or attribution. Use of the original icon to identify the official app in such material is permitted.

## Distributing a fork

Choose a distinct product name and create your own icon. Apply them to the macOS bundle, Dock, reader window, menus, About window and distribution listing. Avoid names and artwork that could make users mistake your release for an official one. Do not imply DevPicon endorsement.

Keep **Based on CueFloat by devpicon** visible in the About window. The bundled About implementation reads the product name from Info.plist and displays the credit for a renamed product. If you replace the About implementation, carry the exact line into your new window.

For this source tree, update the bundle name in macos/Info.plist, the package name used by macos/package.sh, and the window title and icon in src/main.rs. Supply your own PNG and ICNS artwork and review user-facing strings for the new name. A distinct bundle identifier also helps macOS distinguish installations.

Contact [DevPicon](https://picon.dev/) for permission to use official branding beyond these uses. See the [licensing and attribution notice](NOTICE.md).
