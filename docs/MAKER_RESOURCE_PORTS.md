# Maker resource ports: released contracts and operating guide

The expanded port architecture supplements Maker's original float, vec2,
vec3, Field 2D and Field 3D connections. It does not replace those
connections or insert generic adapter nodes. New resource ports are
optional, are registered by the compiler for individually reviewed official
modules, and are appended after conventional and generated callable ports.
A same-width vector or scalar is not, by itself, a compatible resource.

## When to use which connection

| Contract | What travels on the wire | Use |
|---|---|---|
| Render Buffer 2D | Typed sampled planar data or image | Spatial filtering, displacement, sampled relief, image warp, reuse of a spatial result |
| Previous-frame Render Buffer 2D | The same exact buffer contract, read from a completed prior simulation tick | Deliberate feedback and accumulation |
| Material 3D | Linear RGB base color, bounded roughness and metallic fraction | Coherent surface appearance through a selection, blend or lighting operation |
| Curve Stream 2D / 3D | A bounded ordered sampled path | Rail connectors, spatial tubes, particles following a curve |
| Particle Stream 2D / 3D | Bounded current-frame particle records | Transform, modulate and render individually positioned particles |
| Density Volume 3D | Sampled scalar density in a bounded world-space grid | Share density evaluation between ray and shadow integrators |
| Mesh 3D | Explicit positions and indexed triangles in a fixed topology | Render and rotate parametric surfaces with visible triangles and surfaces |

Use the original callable-field port if exact continuous evaluation,
unbounded coordinates, very fine details or a single-pass analytic result
are more appropriate. An ordinary value or callable field doesn't
automatically become an image/mesh/stream; the module must offer the
corresponding reviewed resource port. Teal resource wires still have
distinct types and contracts; matching wire colors is not enough.

## Building and exploring graphs

- A resource connects directly from an appropriate producer to an
  appropriate consumer. Close a complete path to Output Color, generally
  with a downstream ordinary Color output; a compatible RGB Buffer
  can also feed the terminal's RGB Buffer input.
- Many resource inputs substitute for an original input. Disconnect the
  original wire (or an alternative resource wire) before connecting the
  new one. Disconnection restores the original fallback. Some dedicated
  processing modules require their structured inputs to produce that
  particular resource. Required paths are validated on compilation.
- Current-frame connections must form an acyclic dependency graph.
  A deliberately delayed, compatible Previous Buffer input is the only
  new feedback boundary.
- The Shader Discovery dock offers a **Connection scope** dropdown.
  **Conventional** retains the original conventional/callable index and
  its ordinary randomized or canonical search. **Explore Render Buffer 2D**
  retains the original deterministic spatial-only scope and checkpoint.
  **All current-frame resources** explores all six registered resource
  families with purposeful conventional/callable supporting connections
  (such as a scalar palette or distance-field renderer), in one shared
  deterministic enumeration. It requires at least one meaningful resource
  wire, not just an ordinary graph or a redundant same-pixel RGB capture.
  Resource contracts must match exactly; the ordinary support neighborhood
  is selective, so this is not an exhaustive Cartesian product of every
  ordinary and resource endpoint. Every scope has its own saved checkpoint.
- Material 3D, Curve Stream 2D/3D, Particle Stream 2D/3D, Density Volume 3D,
  Mesh 3D and current-frame Render Buffer 2D can be combined in this scope.
  Existing graph, fixed-size, source/runtime, pass and memory safety limits
  still apply; an enumerated shape is not automatically a valid shader.
  Previous-frame feedback and its potential cycles remain manual for now;
  a future increment must handle causal traversal, warm-up and cost
  estimation without weakening safety limits. The original conventional
  and spatial scopes preserve their existing behavior and checkpoints.
- Save the project as usual. Stable port IDs and contract tags accompany
  resource wiring; invalid or unresolved connections are retained for
  correction, not silently redirected. The shader is generated from the
  active reachable graph.

## Limits and export behavior

Render Buffer 2D stores typed FP32 values in RGBA32F textures. The
planner checks payload semantics, spatial domain and dimensions; e.g.,
a depth scalar is not a mask scalar. Normalized sampling coordinates use
the actual source dimensions. Height, mask, displacement, signed planar
gradients/normals, linear RGB and ray-depth values are not interchangeable.
The audited scene RGB/depth pair has a shared physical capture. It is not
a generic arbitrary RGBA input.

Texture-backed resources share the existing native multipass limits:
at most four auxiliary buffers, four channels per pass and 256 MiB of
ping-pong texture storage, with fixed dimensions no larger than 2048 pixels
per axis. These are admission ceilings, not performance guarantees.
Plans exceeding them fail explicitly. Shared consumers can reuse one
capture. Disconnected or unreachable resource paths don't create extra
passes in the legacy path.

Feedback starts with cleared textures, evolves on a 30-tick-per-shader-
second clock, and resets with a new runtime, resize or major discontinuity.
Catch-up is bounded; reverse time is not undoing simulation state.
There is no persistent state checkpoint.

Inline materials are evaluated as coherent records. Curves are one path
of up to 129 points, not arbitrary spline assets or multi-path collections.
Particle streams are bounded to 256 2D or 64 3D records and are
deterministic current-frame collections, not an unrestricted stateful
particle simulator. Stream and material records require no extra texture
passes themselves.

Density Volume 3D samples a 48³ grid covering [-2,+2] world units on each
axis, stored in a 384×288 density atlas. Outside the grid the sampled
density is zero; the atlas uses 3.375 MiB of ping-pong storage. Mesh 3D
uses a 13×13 parameter grid (169 vertices, up to 288 triangles), and
an orthographic rasterizer; the mesh is rebuilt for animated surfaces.
The implementation skips degenerate triangles and does not weld seams.
There is no general mesh import, adaptive tessellation, Boolean geometry,
arbitrary volume extent, persistent particle state or general-purpose
GPU compute API in these contracts.

Use native Screenshaver GLSL for active texture-backed resource graphs,
including sampled volume, mesh or feedback. Maker preview and the native
MP4 rendering path use the same resource execution architecture.
Shadertoy, GLSL Sandbox and ISF do not export the generalized native
texture-backed graph. Active curve and particle streams are also native-export-only in this
release, even where their records are inline. Material-only graphs
retain the established export pathways, subject to backend-specific
validation and any other active specialized features. Conventional graphs retain
their established export paths. Native runtime safety and per-policy
performance admission still apply outside Maker.

## Example workflows

These are examples of native wires on existing modules, not compulsory
adapter chains. The example projects from Batches 5–18 remain usable.

- **Spatial image:** an RGB Buffer producer → a coordinate warp's Source
  RGB Buffer; Warped RGB Buffer → Output Color / RGB Buffer.
- **Feedback trails:** an animated color source and Masked Color Blend,
  with the blend's RGB Buffer feeding Radial Vortex Warp / Previous RGB
  Buffer; return Warped RGB Buffer to the blend's RGB B Buffer input;
  feed the blend's RGB Buffer to the terminal. A fresh source plus mask
  near (not equal to) one injects new color into the history.
- **Material:** Surface Weathering and Patina Field 3D / Material 3D →
  GGX Microfacet Lighting / Material 3D; GGX Color → Output Color.
  Supply appropriate lighting geometry; original material controls
  resume when the record is disconnected.
- **3D curve and particles:** Viviani Curve Field 3D / Curve Stream 3D →
  Bézier Curve Particle System 3D / Curve Path 3D; Particle Stream 3D →
  a second Bézier particle system's corresponding port; Particle Color →
  Output Color. Coordinate Rotation 3D can transform the particle stream.
- **Sampled density:** Procedural Cloud Bank Density Field 3D / Density
  Volume 3D → Volume Density Ray Integrator / Density Volume 3D; Color →
  Output Color. Choose the analytic callable path instead when fine or
  unbounded density is required.
- **Indexed surface:** Enneper Surface Mapping 3D / Mesh 3D → Coordinate
  Rotation 3D / Mesh 3D → Indexed Mesh Rasterizer 3D / Mesh 3D; Color →
  Output Color. Rotation rates are signed degrees per second (60°/s =
  10 RPM). Leave the producer's ordinary Position input disconnected
  when sampling the fixed parametric mesh domain.

## Developer catalog audit

Run from a built executable (or the installed application):

```sh
screenshaver --audit-maker-ports > maker-port-audit.json
```

The report is JSON schema version 1. The command reads only the embedded
official definitions, excludes community modules, and bypasses normal
desktop, database, and GPU startup. Exit status 0 means the registered
catalog invariants and tested pairwise connection checks passed; a
reported error or nonzero exit means the report should be investigated.

The inventory contains every official module, legacy and generated port
slots, typed resource ports, their physical formats when applicable,
timing, bindings and mutually exclusive input slot pairs. The audit
checks each registered source against every registered resource input
using distinct blank graph nodes, including same-module combinations.
Wrong timing is also tested directly on the texture resource validator.
It reports endpoints with no compatible counterpart; an unpaired
endpoint is a finding for review, not automatic permission to connect
it to a different contract.

This is a wire-level, headless structural audit. It does **not** prove
that every admitted pair is a complete meaningful shader, that all
parameter values are valid under a given rendering budget, or that
every GPU will render it at the intended frame rate. The separate
regression, native OpenGL, export and Discovery suites cover those
paths with representative projects. Re-run them for changes to the
registry, compiler, project format or runtime. Treat new endpoints and
new discovery scopes as opt-in reviewed changes, not automatic
consequences of a matching data type.
