# Native multipass GLSL

Screenshaver's shared frame render engine can open a single .glsl file that contains an Image shader and one to four ordered 2D buffer shaders. See [Multipass_Feedback_Trail.glsl](examples/Multipass_Feedback_Trail.glsl) for a self-contained two-buffer example.

A line comment beginning with `// Screenshaver-Multipass-v1: ` holds the manifest as single-line JSON. The rest of the file is a native GLSL Image shader. Each entry in `buffers` supplies a complete native fragment shader under `source`, including its GLSL version and `main`. Include shared GLSL functions in every pass that uses them. Both a buffer's `channels` and the manifest's `image` array have four entries ordered from iChannel0 through iChannel3.

| Channel entry | Meaning |
|---|---|
| `null` | Use the ordinary Screenshaver 2D texture binding for that channel, if configured. |
| `{"buffer":0}` | Read the first buffer's current frame. |
| `{"buffer":0,"previous":true}` | Read the first buffer's previous frame. Self-feedback uses this form. |

A current-frame entry must refer to a buffer that has already run. A previous-frame entry may refer to any buffer. The Image pass runs after every buffer. Each buffer has two RGBA32F textures and runs at the scene resolution. Feedback starts at zero and resets after a scene resize or backward time change. Buffer allocations have a combined limit of 256 MiB.

Passes may declare and use iResolution, iTime, iTimeDelta, iFrame, iChannel0 through iChannel3, iChannelResolution, and iChannelTime. The initial frame index is zero. Declare the channel uniforms as sampler2D. Channel time is the current simulation time in this first implementation.

Version 1 runs in Effects Manager's shader preview and in renderers using FrameRenderEngine. The separate Wayland rendering core still needs integration. Automated Shadertoy import, per-channel independent external assets, sound, and cubemap passes are outside version 1.

## Exporting Live Murmuration from Maker

Wire **Live Murmuration Field 2D → Flock Mask** into **Linear RGB Gradient → Value**, then connect the gradient to **Output Color**. Choose **Export GLSL File**. **Native** creates one .glsl file for Effects Manager and renderers that support the multipass executor. **Shadertoy** creates a ZIP containing Buffer A, Buffer B, Image, and the channel assignments. Each pass uses the same shader resolution. Buffer A requires at least twice the chosen member count in pixels to store position and velocity.

The export supports one connected flock per graph. Preview uses instanced drawing; the export uses a separate tile-index pass instead, so benchmark it independently. A Shadertoy project needs both buffers configured before the Image pass will show the flock.

The native export allocates two full-resolution RGBA32F buffer pairs. The 256 MiB allocation budget therefore requires a scene under 4,194,304 pixels for this export. On a 4K display, use a smaller preview or lower scene render scale. The separate Wayland rendering core remains outside the supported native playback paths for this version.

### Procedural flock member shapes

Connect **Harmonic Radial Curve Accumulation → Color** to **Live Murmuration Field 2D → Member Shape**. Any 2D color-producing Maker subgraph can define the silhouette. Connect **Flock Color → Output Color** to retain the shape’s RGB. **Flock Mask** provides scalar brightness for recoloring with a gradient. Overlapping members combine by taking the maximum of each channel. **Member Size** scales each shape. Removing the input restores the selected dot or sprite appearance.

The preview renders the connected shape to one square texture and reuses it for all members. Native exports add a third buffer, and Shadertoy archives include Buffer C with instructions for Image iChannel2. The sampled shape rotates with each member's direction of travel. The added native buffer counts toward the 256 MiB allocation limit. A shape subgraph cannot depend on another live flock.
