# 0021 Ship native installers and send nothing by default

## Context

The owner chose native installers for each system. The owner also chose that update checks and
crash reports are off by default, and that radium tells the user about them. The work computer
of the owner installs only through scoop, so an installer that needs admin rights fails there.

## Decision

- Windows gets an MSI or MSIX installer. macOS gets a signed DMG. Linux gets AppImage, RPM or
  Flatpak packages.
- Installers install for the current user where the system permits it.
- radium sends nothing over the network without a request from the user.
- The update check and the crash reports are off by default. The first start shows one notice
  that tells about them and how to turn them on.
- A crash report stays on the computer until the user reads it and sends it.

## Consequences

- Signed installers need certificates for Windows and macOS. The brief has a review item.
- radium uses the network only to solve and install packages, and for remote kernels later.
