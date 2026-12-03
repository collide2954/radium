# 0014 Draw plots through an own graphics device

## Context

R draws plots through graphics devices. A device that writes PNG files gives images that do not
scale. The kernel loads R as a library, so it can register its own device.

## Decision

- The kernel registers an R graphics device. The device sends drawing operations to the IDE
  through the protocol.
- radium draws the operations with Iced canvas and wgpu. Plots stay sharp when the user resizes
  or zooms them.
- When the plot window changes size, the kernel asks R to draw the plot again at the new size.
- radium keeps a plot history for each session and can export a plot to SVG and PNG.

## Consequences

- Plots are live and sharp at each size.
- The device must support the full R graphics engine: paths, clipping, raster images, fonts and
  text metrics.
- The device is part of the kernel and is a hole in the proofs. The codec of the drawing
  operations has a proof.
