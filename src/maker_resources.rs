//! Shared Maker resource contracts and native v1 pass planning.
//!
//! Native current-frame scalar and height buffers. Other resource families remain
//! reserved until their contracts and runtime are implemented.
//! Discovery intentionally enumerates the legacy layout only.
#![allow(dead_code)] // Reserved contracts and explicit delayed planning are not activated yet.

use crate::compile_shader::multipass::{
    BUFFER_BUDGET, BYTES_PER_PASS_PIXEL, CHANNEL_COUNT, MAX_BUFFERS,
    MAX_FIXED_DIMENSION, MAX_MANIFEST_BYTES, MARKER, playback_size, validate_manifest_header,
};
use crate::maker_graph::{Node, NodeId};
use crate::maker_module::{Module, Trust};
use std::collections::{BTreeMap, BTreeSet};

/// Logical resource families, deliberately separate from GLSL value and
/// callable-field type strings. Temporal feedback is an edge timing, not a
/// seventh data format. Only RenderBuffer2D has a concrete contract today.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum ResourceKind {
    RenderBuffer2D,
    Material3D,
    CurveStream,
    ParticleStream,
    Volume3D,
    Mesh3D,
}

impl ResourceKind {
    pub(crate) const ALL: [Self; 6] = [
        Self::RenderBuffer2D, Self::Material3D, Self::CurveStream,
        Self::ParticleStream, Self::Volume3D, Self::Mesh3D,
    ];

    pub(crate) const fn identifier(self) -> &'static str {
        match self {
            Self::RenderBuffer2D => "render_buffer_2d",
            Self::Material3D => "material3d",
            Self::CurveStream => "curve_stream",
            Self::ParticleStream => "particle_stream",
            Self::Volume3D => "volume3d",
            Self::Mesh3D => "mesh3d",
        }
    }
}

/// Channel meaning, not just GLSL vector width. Equal component counts do
/// not make different physical quantities interchangeable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum BufferPayload {
    /// Dimensionless scalar; no implicit conversion to other meanings.
    Scalar,
    /// Height in the agreed spatial units of the domain.
    Height,
    /// Coverage/selection scalar (nominally 0..1).
    Mask,
    /// Signed distance in the domain's spatial units.
    SignedDistance2D,
    /// Spatial displacement in the domain's units.
    Offset2D,
    /// Spatial velocity in domain units per second.
    Velocity2D,
    /// Signed normal components in the agreed frame of reference.
    SignedNormal3D,
    /// Linear-light RGB, including HDR values.
    LinearRgb,
    /// Linear distance along the agreed ray. Camera and miss convention
    /// must be verified by a paired producer/consumer implementation.
    LinearDepth,
}

impl BufferPayload {
    pub(crate) const fn value_type(self) -> &'static str {
        match self {
            Self::Scalar | Self::Height | Self::Mask | Self::SignedDistance2D |
            Self::LinearDepth => "float",
            Self::Offset2D | Self::Velocity2D => "vec2",
            Self::SignedNormal3D | Self::LinearRgb => "vec3",
        }
    }
}

/// Spatial convention of the values in the stored image. Texture sampling
/// itself is normalized bottom-left UV; MakerUv uses the actual buffer
/// dimensions, not those of the consumer:
/// uv = p * height / vec2(width,height) + vec2(0.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum BufferDomain {
    NormalizedUv,
    MakerUv,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum BufferSize {
    /// Full native scene dimensions; runtime resize requires re-admission.
    Scene,
    Fixed { width: u32, height: u32 },
}

/// Native v1 representation: RGBA32F, payload in R/RG/RGB (unused components
/// zero, alpha one for ordinary capture), linear sampling, clamp-to-edge,
/// zero-initialized texture pair, owned by one graph runtime. No gamma,
/// normalization, tone mapping or Output Color clamp is allowed on a
/// capture. Data ranges and units are defined by the approved producer and
/// consumer together, not inferred from a float or vector output.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct BufferContract {
    pub(crate) payload: BufferPayload,
    pub(crate) domain: BufferDomain,
    pub(crate) size: BufferSize,
}

impl BufferContract {
    fn dimensions(self, scene: (u32, u32)) -> Result<(u32, u32), PlanError> {
        match self.size {
            BufferSize::Scene => Ok(scene),
            BufferSize::Fixed { width, height } => {
                if width == 0 || height == 0
                    || width > MAX_FIXED_DIMENSION as u32
                    || height > MAX_FIXED_DIMENSION as u32
                {
                    return Err(PlanError::InvalidDimensions);
                }
                Ok((width, height))
            }
        }
    }
}

/// No wildcard resource contracts for future families. Add a concrete
/// variant with validation and runtime support when each family is ready.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ResourceContract {
    RenderBuffer2D(BufferContract),
}

impl ResourceContract {
    pub(crate) const fn kind(self) -> ResourceKind {
        match self { Self::RenderBuffer2D(_) => ResourceKind::RenderBuffer2D }
    }

    fn buffer(self) -> BufferContract {
        match self { Self::RenderBuffer2D(buffer) => buffer }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum FrameRead {
    Current,
    Previous,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Direction {
    Input,
    Output,
}

/// Every port is optional. A consumer must explicitly identify the old
/// input whose behavior is retained when the new port is disconnected.
/// The module's original required-input rules still apply to that input.
/// A dedicated internal fallback may be added with its actual implementation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Binding {
    Capture { value_output: &'static str },
    Sample { legacy_input: &'static str, timing: FrameRead },
}

impl Binding {
    pub(crate) const fn direction(self) -> Direction {
        match self {
            Self::Capture { .. } => Direction::Output,
            Self::Sample { .. } => Direction::Input,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PortDeclaration {
    pub(crate) id: &'static str,
    pub(crate) contract: ResourceContract,
    pub(crate) binding: Binding,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RegisteredPort {
    pub(crate) declaration: PortDeclaration,
    /// Additive slot after all old value AND synthetic callable outputs.
    pub(crate) slot: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RegistryError {
    IneligibleModule,
    InvalidId,
    DuplicateId,
    UnknownLegacyPort,
    IncompatibleLegacyType,
    InvalidContract,
    UnknownResourcePort,
    ContractMismatch,
    TimingMismatch,
}

/// Compiler-owned registration, not user/community module JSON. Declaration
/// order is append-only per module/direction. ID is the stable persistence
/// identity; never sort or insert an existing layout's ports by name.
/// A registry is built once from explicitly reviewed official declarations,
/// not inferred from the Batch 1 audit or a matching value type.
#[derive(Default)]
pub(crate) struct ResourceRegistry {
    ports: BTreeMap<(String, Direction), Vec<RegisteredPort>>,
}

impl ResourceRegistry {
    pub(crate) fn register(
        &mut self, module: &Module, declaration: PortDeclaration,
    ) -> Result<RegisteredPort, RegistryError> {
        if module.trust != Trust::Official || module.terminal
            || module.id == "screenshaver.test.universal_test"
        {
            return Err(RegistryError::IneligibleModule);
        }
        let id = declaration.id;
        // Reserve the legacy generated field ID even when no field is present.
        let mut chars = id.chars();
        if !chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            || !chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
            || id == "callable_field"
        {
            return Err(RegistryError::InvalidId);
        }
        let contract = declaration.contract.buffer();
        contract.dimensions((1, 1)).map_err(|_| RegistryError::InvalidContract)?;
        let direction = declaration.binding.direction();
        let legacy = match direction {
            Direction::Input => &module.inputs,
            Direction::Output => &module.outputs,
        };
        let key = (module.id.clone(), direction);
        let existing = self.ports.get(&key);
        if legacy.iter().any(|p| p.id == id)
            || existing.is_some_and(|ports| ports.iter().any(|p| p.declaration.id == id))
        {
            return Err(RegistryError::DuplicateId);
        }
        let legacy_id = match declaration.binding {
            Binding::Capture { value_output } => value_output,
            Binding::Sample { legacy_input, .. } => legacy_input,
        };
        let port = legacy.iter().find(|p| p.id == legacy_id)
            .ok_or(RegistryError::UnknownLegacyPort)?;
        let value_type = contract.payload.value_type();
        // A field2d fallback is a scalar callable, never a stored 3D field.
        if port.ty != value_type
            && !(direction == Direction::Input && port.ty == "field2d" && value_type == "float")
        {
            return Err(RegistryError::IncompatibleLegacyType);
        }
        let base = legacy.len() + usize::from(direction == Direction::Output
            && Node::module_callable_output_index(module).is_some());
        let registered = RegisteredPort {
            declaration,
            slot: base + existing.map_or(0, Vec::len),
        };
        self.ports.entry(key).or_default().push(registered);
        Ok(registered)
    }

    pub(crate) fn by_id(
        &self, module: &str, direction: Direction, id: &str,
    ) -> Option<RegisteredPort> {
        self.ports.get(&(module.to_owned(), direction))?.iter()
            .find(|p| p.declaration.id == id).copied()
    }

    pub(crate) fn by_slot(
        &self, module: &str, direction: Direction, slot: usize,
    ) -> Option<RegisteredPort> {
        self.ports.get(&(module.to_owned(), direction))?.iter()
            .find(|p| p.slot == slot).copied()
    }

    /// Exact compatibility is conservative: no scalar/color/field adapters,
    /// resolution coercion, semantic conversion or implicit delayed edges.
    pub(crate) fn validate_wire(
        &self, source_module: &str, output: &str, target_module: &str, input: &str,
        timing: FrameRead,
    ) -> Result<BufferContract, RegistryError> {
        let source = self.by_id(source_module, Direction::Output, output)
            .ok_or(RegistryError::UnknownResourcePort)?;
        let target = self.by_id(target_module, Direction::Input, input)
            .ok_or(RegistryError::UnknownResourcePort)?;
        if source.declaration.contract != target.declaration.contract {
            return Err(RegistryError::ContractMismatch);
        }
        let Binding::Sample { timing: expected, .. } = target.declaration.binding
            else { return Err(RegistryError::UnknownResourcePort) };
        if timing != expected { return Err(RegistryError::TimingMismatch); }
        Ok(source.declaration.contract.buffer())
    }

    /// Build a planner read from an explicit native resource wire. The
    /// caller supplies the producer's node and evaluation context; the
    /// contract is resolved here rather than copied from unchecked metadata.
    pub(crate) fn read_for_wire(
        &self, source_module: &str, producer: CaptureKey, target_module: &str,
        input: &str, timing: FrameRead,
    ) -> Result<ResourceRead, RegistryError> {
        let expected = self.validate_wire(source_module, producer.port, target_module, input, timing)?;
        Ok(ResourceRead { key: ReadKey { producer, timing }, expected })
    }
}

/// Stable capture identity within one compiled graph. The compiler owns the
/// context ID and must use it to distinguish different coordinate/camera/
/// evaluation contexts of the same logical output. Never share merely
/// because two nodes use the same module definition. Identical keys are
/// materialized once; a duplicate request is an error rather than silently
/// accepting potentially conflicting shader bodies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct CaptureKey {
    pub(crate) node: NodeId,
    pub(crate) port: &'static str,
    pub(crate) context: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct ReadKey {
    pub(crate) producer: CaptureKey,
    pub(crate) timing: FrameRead,
}

/// Built by the graph compiler from validated, reachable resource edges in
/// a specific pass context, including dependencies reached via ordinary and
/// callable subgraphs. Consumers also describe their exact expected contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ResourceRead {
    pub(crate) key: ReadKey,
    pub(crate) expected: BufferContract,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct PassInputs {
    pub(crate) reads: Vec<ResourceRead>,
    /// Mark native iChannelN slots occupied by non-resource shader inputs.
    /// Do not steal them; null entries in the manifest preserve external inputs.
    pub(crate) external_channels: [bool; CHANNEL_COUNT],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CaptureRequest {
    pub(crate) key: CaptureKey,
    pub(crate) contract: BufferContract,
    pub(crate) inputs: PassInputs,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TimingPolicy {
    CurrentOnly,
    /// Allows explicit previous-frame dependencies in the CPU planner only.
    /// No general simulation/reset/undo/replay runtime is enabled by this.
    ExplicitPrevious,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PlanError {
    InvalidDimensions,
    DuplicateCapture(CaptureKey),
    MissingCapture(CaptureKey),
    ContractMismatch(ReadKey),
    DelayDisabled(ReadKey),
    CurrentFrameCycle,
    TooManyBuffers,
    TooManyChannels,
    AllocationBudget,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ChannelBinding {
    pub(crate) read: ReadKey,
    /// Index in the ordered native auxiliary pass array.
    pub(crate) buffer: usize,
}

pub(crate) type Channels = [Option<ChannelBinding>; CHANNEL_COUNT];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PlannedPass {
    pub(crate) key: CaptureKey,
    pub(crate) contract: BufferContract,
    pub(crate) size: (u32, u32),
    pub(crate) channels: Channels,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NativePassPlan {
    passes: Vec<PlannedPass>,
    image_channels: Channels,
    auxiliary_bytes: u64,
}

impl NativePassPlan {
    /// Plan only resource captures reachable from the Image reads. Ordinary
    /// graph reachability/validation remains the caller's responsibility.
    /// A pass with several consumers is scheduled once; dependencies and
    /// channel numbers are stable regardless of list/hash iteration order.
    /// Returns an empty plan for a conventional graph (no Image reads).
    pub(crate) fn build(
        captures: &[CaptureRequest], image: &PassInputs, scene: (u32, u32),
        timing: TimingPolicy,
    ) -> Result<Self, PlanError> {
        if image.reads.is_empty() {
            return Ok(Self { passes: Vec::new(), image_channels: [None; CHANNEL_COUNT], auxiliary_bytes: 0 });
        }
        // GLsizei must be positive and representable.
        if scene.0 == 0 || scene.1 == 0 || scene.0 > i32::MAX as u32 || scene.1 > i32::MAX as u32 {
            return Err(PlanError::InvalidDimensions);
        }

        let mut request_by_key = BTreeMap::new();
        for request in captures {
            if request_by_key.insert(request.key, request).is_some() {
                return Err(PlanError::DuplicateCapture(request.key));
            }
        }
        let unique_reads = |inputs: &PassInputs| -> Result<BTreeSet<ReadKey>, PlanError> {
            let mut keys = BTreeSet::new();
            for read in &inputs.reads {
                let source = request_by_key.get(&read.key.producer)
                    .ok_or(PlanError::MissingCapture(read.key.producer))?;
                if source.contract != read.expected {
                    return Err(PlanError::ContractMismatch(read.key));
                }
                if timing == TimingPolicy::CurrentOnly && read.key.timing == FrameRead::Previous {
                    return Err(PlanError::DelayDisabled(read.key));
                }
                keys.insert(read.key);
            }
            let available = inputs.external_channels.iter().filter(|reserved| !**reserved).count();
            if keys.len() > available { return Err(PlanError::TooManyChannels); }
            Ok(keys)
        };

        let mut reachable = BTreeSet::new();
        let mut pending: Vec<_> = unique_reads(image)?.into_iter().map(|read| read.producer).collect();
        while let Some(key) = pending.pop() {
            if !reachable.insert(key) { continue; }
            // Prune orphan captures before enforcing the native pass cap.
            if reachable.len() > MAX_BUFFERS { return Err(PlanError::TooManyBuffers); }
            pending.extend(unique_reads(&request_by_key[&key].inputs)?
                .into_iter().map(|read| read.producer));
        }

        // For this bounded set, select the lexically first pass whose
        // current-frame dependencies are satisfied. Previous edges read a
        // separate completed texture version and impose no current-frame order.
        let mut remaining = reachable;
        let mut order = Vec::with_capacity(remaining.len());
        let mut completed = BTreeMap::new();
        while !remaining.is_empty() {
            let next = remaining.iter().copied().find(|key| {
                request_by_key[key].inputs.reads.iter().all(|read| {
                    read.key.timing == FrameRead::Previous || completed.contains_key(&read.key.producer)
                })
            }).ok_or(PlanError::CurrentFrameCycle)?;
            remaining.remove(&next);
            completed.insert(next, order.len());
            order.push(next);
        }

        let channels = |inputs: &PassInputs| -> Result<Channels, PlanError> {
            let reads = unique_reads(inputs)?;
            let mut result = [None; CHANNEL_COUNT];
            let available = inputs.external_channels.iter().enumerate()
                .filter_map(|(i, &reserved)| (!reserved).then_some(i));
            for (slot, read) in available.zip(reads) {
                result[slot] = Some(ChannelBinding { read, buffer: completed[&read.producer] });
            }
            Ok(result)
        };

        let mut auxiliary_bytes = 0u64;
        let mut fixed_bytes = 0u64;
        let mut dynamic_passes = 0usize;
        let mut passes = Vec::with_capacity(order.len());
        for key in order {
            let request = request_by_key[&key];
            let size = request.contract.dimensions(scene)?;
            let bytes = u64::from(size.0).checked_mul(u64::from(size.1))
                .and_then(|pixels| pixels.checked_mul(BYTES_PER_PASS_PIXEL))
                .ok_or(PlanError::AllocationBudget)?;
            auxiliary_bytes = auxiliary_bytes.checked_add(bytes)
                .filter(|&bytes| bytes <= BUFFER_BUDGET)
                .ok_or(PlanError::AllocationBudget)?;
            match request.contract.size {
                BufferSize::Scene => dynamic_passes += 1,
                BufferSize::Fixed { .. } => fixed_bytes += bytes,
            }
            passes.push(PlannedPass {
                key, contract: request.contract, size, channels: channels(&request.inputs)?,
            });
        }
        // The v1 renderer may choose reduced scene resolution under memory
        // pressure. This planner promises the admitted dimensions, so reject
        // instead of silently accepting a plan the renderer would downscale.
        // This also checks the runtime's minimum space for a dynamic pass.
        let scene_i32 = (scene.0 as i32, scene.1 as i32);
        if playback_size(scene_i32, dynamic_passes, fixed_bytes)
            .map_err(|_| PlanError::AllocationBudget)? != scene_i32
        {
            return Err(PlanError::AllocationBudget);
        }
        Ok(Self { passes, image_channels: channels(image)?, auxiliary_bytes })
    }

    pub(crate) fn passes(&self) -> &[PlannedPass] { &self.passes }
    pub(crate) fn image_channels(&self) -> &Channels { &self.image_channels }
    pub(crate) fn auxiliary_bytes(&self) -> u64 { self.auxiliary_bytes }

    /// The shader emitter uses exactly this mapping for sampler uniform
    /// references. Duplicate reads share one channel, but current and
    /// previous reads of the same producer are distinct bindings.
    pub(crate) fn channel_for(channels: &Channels, read: ReadKey) -> Option<usize> {
        channels.iter().position(|binding| binding.is_some_and(|b| b.read == read))
    }

    /// Serialize the ordered, bounded plan into the EXISTING native v1
    /// manifest. Compiled stage sources must be supplied by capture key,
    /// not array position. Image GLSL stays separate; empty plans emit no
    /// manifest. Validate using the same parser as actual native playback.
    /// This is not a shader compiler and cannot verify the GLSL's arithmetic.
    pub(crate) fn native_manifest(
        &self, sources: &BTreeMap<CaptureKey, String>,
    ) -> Result<Option<String>, ManifestError> {
        if sources.len() != self.passes.len() {
            return Err(ManifestError::SourceSetMismatch);
        }
        if self.passes.is_empty() { return Ok(None); }
        let channels_json = |channels: &Channels| {
            channels.map(|binding| binding.map(|b| serde_json::json!({
                "buffer": b.buffer,
                "previous": b.read.timing == FrameRead::Previous,
            })))
        };
        let mut buffers = Vec::with_capacity(self.passes.len());
        for pass in &self.passes {
            let source = sources.get(&pass.key).ok_or(ManifestError::SourceSetMismatch)?;
            if source.trim().is_empty() { return Err(ManifestError::EmptySource(pass.key)); }
            // Bound large sources before cloning them into a JSON object.
            if source.len() > MAX_MANIFEST_BYTES { return Err(ManifestError::HeaderTooLarge); }
            let size = match pass.contract.size {
                BufferSize::Scene => None,
                BufferSize::Fixed { width, height } => Some((width,height)),
            };
            buffers.push(serde_json::json!({
                "source": source,
                "size": size,
                "channels": channels_json(&pass.channels),
            }));
        }
        let json = serde_json::json!({
            "buffers": buffers,
            "image": channels_json(&self.image_channels),
            "spatial": self.passes.iter().flat_map(|pass|pass.channels.iter()).chain(self.image_channels.iter())
                .flatten().all(|binding|binding.read.timing==FrameRead::Current),
        }).to_string();
        if json.len() > MAX_MANIFEST_BYTES { return Err(ManifestError::HeaderTooLarge); }
        let header = format!("{MARKER}{json}\n");
        validate_manifest_header(&header).map_err(ManifestError::NativeValidation)?;
        Ok(Some(header))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ManifestError {
    SourceSetMismatch,
    EmptySource(CaptureKey),
    HeaderTooLarge,
    NativeValidation(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCALAR: BufferContract = BufferContract {
        payload: BufferPayload::Scalar,
        domain: BufferDomain::MakerUv,
        size: BufferSize::Scene,
    };
    const SCENE: (u32, u32) = (1280, 720);

    fn flow() -> Module {
        let _=crate::maker_library::initialize();
        Module::parse(include_str!("../assets/maker/modules/noise/flow_modulated_fractal_noise_2d.smmod"), Trust::Official).unwrap()
    }

    fn filter() -> Module {
        Module::parse(include_str!("../assets/maker/modules/compositing/anisotropic_edge_preserving_filter_2d.smmod"), Trust::Official).unwrap()
    }

    fn height_normal() -> Module {
        Module::parse(include_str!("../assets/maker/modules/geometry/height_field_normal_2d.smmod"), Trust::Official).unwrap()
    }

    fn capture(id: &'static str, value_output: &'static str, contract: BufferContract) -> PortDeclaration {
        PortDeclaration { id, contract: ResourceContract::RenderBuffer2D(contract),
            binding: Binding::Capture { value_output } }
    }

    fn sample(id: &'static str, legacy_input: &'static str, contract: BufferContract, timing: FrameRead) -> PortDeclaration {
        PortDeclaration { id, contract: ResourceContract::RenderBuffer2D(contract),
            binding: Binding::Sample { legacy_input, timing } }
    }

    #[test]
    fn named_resource_families_are_not_legacy_glsl_types() {
        let kinds: BTreeSet<_> = ResourceKind::ALL.into_iter().map(ResourceKind::identifier).collect();
        assert_eq!(kinds.len(), 6);
        assert!(kinds.is_disjoint(&["float", "vec2", "vec3", "field2d", "field3d"].into_iter().collect()));
        assert_eq!(ResourceContract::RenderBuffer2D(SCALAR).kind(), ResourceKind::RenderBuffer2D);
    }

    #[test]
    fn registry_appends_after_real_callable_slot_and_resolves_ids() {
        let m = flow();
        let mut registry = ResourceRegistry::default();
        let callable_slot = Node::module_callable_output_index(&m).expect("pilot flow has field2d");
        assert_eq!(callable_slot, m.outputs.len());
        assert_eq!(Node::module_output_type(&m, callable_slot), Some("field2d"));
        let a = registry.register(&m, capture("noise_buffer", "noise", SCALAR)).unwrap();
        let b = registry.register(&m, capture("normalized_buffer", "normalized", SCALAR)).unwrap();
        assert_eq!((a.slot,b.slot), (callable_slot+1,callable_slot+2));
        assert_eq!(registry.by_id(&m.id, Direction::Output, "noise_buffer"), Some(a));
        assert_eq!(registry.by_slot(&m.id, Direction::Output, b.slot), Some(b));
        assert!(registry.by_slot(&m.id, Direction::Output, callable_slot).is_none());
        assert!(registry.by_id(&m.id, Direction::Input, "noise_buffer").is_none());
        // The test-local registry cannot extend the independently installed pilot.
        assert_eq!(Node::module_output_type(&m, a.slot), Some(PORT_TYPE));
        assert_eq!(Node::module_output_type(&m, b.slot), None);

        let consumer = filter();
        let first = registry.register(&consumer, sample("source_buffer", "source", SCALAR, FrameRead::Current)).unwrap();
        let second = registry.register(&consumer, sample("guide_buffer", "guide", SCALAR, FrameRead::Current)).unwrap();
        assert_eq!((first.slot,second.slot),(consumer.inputs.len(),consumer.inputs.len()+1));
        assert_eq!(registry.validate_wire(&m.id,"noise_buffer",&consumer.id,"source_buffer",FrameRead::Current), Ok(SCALAR));
        let producer = CaptureKey { node: 17, port: "noise_buffer", context: 3 };
        let read = registry.read_for_wire(&m.id, producer, &consumer.id, "source_buffer",FrameRead::Current).unwrap();
        assert_eq!(read, ResourceRead { key: ReadKey { producer, timing: FrameRead::Current }, expected: SCALAR });
        assert_eq!(registry.validate_wire(&m.id,"noise_buffer",&consumer.id,"guide_buffer",FrameRead::Previous), Err(RegistryError::TimingMismatch));
        assert_eq!(registry.validate_wire(&m.id,"noise",&consumer.id,"guide_buffer",FrameRead::Current), Err(RegistryError::UnknownResourcePort));
    }

    #[test]
    fn registry_rejects_collisions_wrong_type_and_untrusted_declarations() {
        let m = flow();
        let mut registry = ResourceRegistry::default();
        let good = capture("noise_buffer", "noise", SCALAR);
        registry.register(&m, good).unwrap();
        assert_eq!(registry.register(&m, good), Err(RegistryError::DuplicateId));
        assert_eq!(registry.register(&m, capture("noise", "noise", SCALAR)), Err(RegistryError::DuplicateId));
        assert_eq!(registry.register(&m, capture("callable_field", "noise", SCALAR)), Err(RegistryError::InvalidId));
        assert_eq!(registry.register(&m, capture("invalid-id", "noise", SCALAR)), Err(RegistryError::InvalidId));
        assert_eq!(registry.register(&m, capture("missing_buffer", "missing", SCALAR)), Err(RegistryError::UnknownLegacyPort));
        assert_eq!(registry.register(&m, capture("bad_buffer", "displacement", SCALAR)), Err(RegistryError::IncompatibleLegacyType));
        let fixed = BufferContract { size: BufferSize::Fixed { width: 2049, height: 2 }, ..SCALAR };
        assert_eq!(registry.register(&m, capture("oversize", "noise", fixed)), Err(RegistryError::InvalidContract));
        let mut untrusted = m.clone();
        untrusted.trust = Trust::Community;
        assert_eq!(registry.register(&untrusted, good), Err(RegistryError::IneligibleModule));
        let mut terminal = m.clone(); terminal.terminal = true;
        assert_eq!(registry.register(&terminal, good), Err(RegistryError::IneligibleModule));
        let mut test = m.clone(); test.id = "screenshaver.test.universal_test".into();
        assert_eq!(registry.register(&test, good), Err(RegistryError::IneligibleModule));
    }

    #[test]
    fn registry_requires_matching_semantics_domain_size_and_explicit_fallback() {
        let m = flow();
        let filter = filter();
        let normal = height_normal();
        let mut registry = ResourceRegistry::default();
        registry.register(&m, capture("noise_buffer", "noise", SCALAR)).unwrap();
        for (id, contract) in [
            ("height_buffer", BufferContract { payload: BufferPayload::Height, ..SCALAR }),
            ("uv_buffer", BufferContract { domain: BufferDomain::NormalizedUv, ..SCALAR }),
            ("fixed_buffer", BufferContract { size: BufferSize::Fixed { width: 32, height: 32 }, ..SCALAR }),
        ] {
            registry.register(&filter, sample(id, "source", contract, FrameRead::Current)).unwrap();
            assert_eq!(registry.validate_wire(&m.id,"noise_buffer",&filter.id,id,FrameRead::Current), Err(RegistryError::ContractMismatch));
        }
        let height = BufferContract { payload: BufferPayload::Height, ..SCALAR };
        registry.register(&normal, sample("height_buffer", "field", height, FrameRead::Current)).unwrap();
        let color = BufferContract { payload: BufferPayload::LinearRgb, ..SCALAR };
        assert_eq!(registry.register(&normal,sample("wrong_buffer","field",color,FrameRead::Current)), Err(RegistryError::IncompatibleLegacyType));
        assert_eq!(registry.register(&normal,sample("absent_buffer","absent",height,FrameRead::Current)), Err(RegistryError::UnknownLegacyPort));
    }

    fn key(node: NodeId) -> CaptureKey { CaptureKey { node, port: "map", context: 0 } }

    fn read(key: CaptureKey, expected: BufferContract, timing: FrameRead) -> ResourceRead {
        ResourceRead { key: ReadKey { producer: key, timing }, expected }
    }

    fn current(node: NodeId) -> ResourceRead { read(key(node), SCALAR, FrameRead::Current) }

    fn inputs(reads: &[ResourceRead]) -> PassInputs {
        PassInputs { reads: reads.to_vec(), ..PassInputs::default() }
    }

    fn request(node: NodeId, reads: &[ResourceRead]) -> CaptureRequest {
        CaptureRequest { key: key(node), contract: SCALAR, inputs: inputs(reads) }
    }

    fn plan(captures: &[CaptureRequest], reads: &[ResourceRead]) -> Result<NativePassPlan, PlanError> {
        NativePassPlan::build(captures, &inputs(reads), SCENE, TimingPolicy::CurrentOnly)
    }

    #[test]
    fn conventional_path_has_no_pass_no_memory_and_no_manifest() {
        let plan = plan(&[request(1, &[])], &[]).unwrap();
        assert!(plan.passes().is_empty());
        assert_eq!(plan.image_channels(), &[None; CHANNEL_COUNT]);
        assert_eq!(plan.auxiliary_bytes(), 0);
        assert_eq!(plan.native_manifest(&BTreeMap::new()), Ok(None));
    }

    #[test]
    fn fanout_reuse_deterministic_topology_and_orphan_pruning() {
        // Node 9's capture must be first. Nodes 2 and 3 both consume it;
        // 3 also reads 2. Nine orphan captures must not count toward the cap.
        let mut requests = vec![request(3, &[current(9),current(2)]), request(9, &[]), request(2, &[current(9),current(9)])];
        requests.extend((20..29).map(|id| request(id,&[])));
        let p = plan(&requests, &[current(3),current(2),current(9),current(9)]).unwrap();
        assert_eq!(p.passes().iter().map(|p| p.key.node).collect::<Vec<_>>(), [9,2,3]);
        assert_eq!(p.auxiliary_bytes(), 3*1280*720*BYTES_PER_PASS_PIXEL);
        assert_eq!(p.passes()[1].channels.iter().flatten().count(),1);
        assert_eq!(p.passes()[2].channels.iter().flatten().map(|b| b.buffer).collect::<BTreeSet<_>>(), [0,1].into_iter().collect());
        assert_eq!(p.image_channels().iter().flatten().count(),3);
        requests.reverse();
        for r in &mut requests { r.inputs.reads.reverse(); }
        assert_eq!(p, plan(&requests, &[current(9),current(2),current(3)]).unwrap());
    }

    #[test]
    fn different_capture_contexts_never_share_storage() {
        let same_node_other_context = CaptureKey { context: 7, ..key(1) };
        let a = request(1, &[]);
        let b = CaptureRequest { key: same_node_other_context, ..a.clone() };
        let p = plan(&[a,b], &[current(1),read(same_node_other_context,SCALAR,FrameRead::Current)]).unwrap();
        assert_eq!(p.passes().len(),2);
        assert_ne!(p.passes()[0].key,p.passes()[1].key);
        assert_eq!(p.auxiliary_bytes(),2*1280*720*BYTES_PER_PASS_PIXEL);
    }

    #[test]
    fn external_channels_are_preserved_and_duplicate_reads_share_binding() {
        let a = request(1,&[]);
        let b = request(2,&[]);
        let image = PassInputs { reads: vec![current(1),current(2),current(1)],
            external_channels: [true,false,true,false] };
        let p = NativePassPlan::build(&[b,a],&image,SCENE,TimingPolicy::CurrentOnly).unwrap();
        assert_eq!(*p.image_channels(), [None,
            Some(ChannelBinding { read: current(1).key, buffer: 0 }),None,
            Some(ChannelBinding { read: current(2).key, buffer: 1 })]);
        assert_eq!(NativePassPlan::channel_for(p.image_channels(), current(2).key),Some(3));
    }

    #[test]
    fn invalid_resources_rejected_before_manifest_generation() {
        let a = request(1,&[]);
        assert_eq!(plan(&[a.clone(),a.clone()],&[current(1)]), Err(PlanError::DuplicateCapture(key(1))));
        assert_eq!(plan(&[a.clone()],&[current(2)]), Err(PlanError::MissingCapture(key(2))));
        let missing = request(2, &[current(1)]);
        assert_eq!(plan(&[missing],&[current(2)]),Err(PlanError::MissingCapture(key(1))));
        let color = BufferContract{ payload: BufferPayload::LinearRgb, ..SCALAR };
        let wrong = read(key(1),color,FrameRead::Current);
        assert_eq!(plan(&[a.clone()],&[wrong]), Err(PlanError::ContractMismatch(wrong.key)));
        let oversized = CaptureRequest{contract: BufferContract{ size: BufferSize::Fixed { width: 0,height: 2 }, ..SCALAR },..a.clone()};
        let oversized_read = read(key(1),oversized.contract,FrameRead::Current);
        assert_eq!(plan(&[oversized],&[oversized_read]), Err(PlanError::InvalidDimensions));
        assert_eq!(NativePassPlan::build(&[a],&inputs(&[current(1)]),(0,1),TimingPolicy::CurrentOnly),Err(PlanError::InvalidDimensions));
    }

    #[test]
    fn current_self_and_mutual_cycles_are_rejected_even_with_feedback_policy() {
        let a = request(1,&[current(1)]);
        assert_eq!(plan(&[a],&[current(1)]),Err(PlanError::CurrentFrameCycle));
        let a = request(1,&[current(2)]);
        let b = request(2,&[current(1)]);
        assert_eq!(NativePassPlan::build(&[a,b],&inputs(&[current(1)]),SCENE,TimingPolicy::ExplicitPrevious),Err(PlanError::CurrentFrameCycle));
    }

    #[test]
    fn explicit_previous_edges_modeled_but_disabled_for_current_only_pilot() {
        let previous = read(key(2),SCALAR,FrameRead::Previous);
        let a = request(1,&[previous]);
        let b = request(2,&[current(1)]);
        assert_eq!(plan(&[a.clone(),b.clone()],&[current(2)]),Err(PlanError::DelayDisabled(previous.key)));
        let p = NativePassPlan::build(&[a,b],&inputs(&[current(2),previous]),SCENE,TimingPolicy::ExplicitPrevious).unwrap();
        assert_eq!(p.passes().iter().map(|p| p.key.node).collect::<Vec<_>>(),[1,2]);
        assert_eq!(p.passes()[0].channels[0].unwrap().buffer,1);
        assert_eq!(p.passes()[0].channels[0].unwrap().read.timing,FrameRead::Previous);
        assert_ne!(NativePassPlan::channel_for(p.image_channels(),current(2).key),NativePassPlan::channel_for(p.image_channels(),previous.key));
        // Self feedback is only valid when explicitly delayed.
        let self_previous = read(key(1),SCALAR,FrameRead::Previous);
        let self_pass = request(1,&[self_previous]);
        assert!(NativePassPlan::build(&[self_pass],&inputs(&[current(1)]),SCENE,TimingPolicy::ExplicitPrevious).is_ok());
    }

    #[test]
    fn native_count_channel_and_allocation_limits_are_enforced() {
        let requests = (1..=5).map(|id| request(id,&[])).collect::<Vec<_>>();
        // Five distinct channels already exceed the channel cap.
        assert_eq!(plan(&requests,&(1..=5).map(current).collect::<Vec<_>>()),Err(PlanError::TooManyChannels));
        let chain = (1..=5).map(|id| if id == 1 { request(id,&[]) } else { request(id,&[current(id-1)]) }).collect::<Vec<_>>();
        assert_eq!(plan(&chain,&[current(5)]),Err(PlanError::TooManyBuffers));
        let image = PassInputs { reads: vec![current(1)],external_channels:[true;CHANNEL_COUNT] };
        assert_eq!(NativePassPlan::build(&requests,&image,SCENE,TimingPolicy::CurrentOnly),Err(PlanError::TooManyChannels));

        let fixed = BufferContract{size:BufferSize::Fixed{width:2048,height:2048},..SCALAR};
        let requests = (1..=3).map(|id|CaptureRequest{contract:fixed,..request(id,&[])}).collect::<Vec<_>>();
        let read_fixed = |id| read(key(id),fixed,FrameRead::Current);
        let p = plan(&requests,&[read_fixed(1),read_fixed(2)]).unwrap();
        assert_eq!(p.auxiliary_bytes(),BUFFER_BUDGET);
        assert_eq!(plan(&requests,&[read_fixed(1),read_fixed(2),read_fixed(3)]),Err(PlanError::AllocationBudget));
        assert_eq!(NativePassPlan::build(&[request(1,&[])],&inputs(&[current(1)]),
            (i32::MAX as u32,i32::MAX as u32),TimingPolicy::CurrentOnly),Err(PlanError::AllocationBudget));
    }

    #[test]
    fn planner_respects_runtime_minimum_dynamic_reserve_and_fixed_dimensions() {
        // Fixed demands sum to 8,388,607 pixels (one short of 256 MiB).
        // A dynamic 1x1 pass uses the last 32 bytes, but the existing runtime
        // requires four additional bytes of room at its minimum.
        let sizes = [(2048,2048),(2048,2047),(2047,1)];
        let mut requests = Vec::new();
        let mut reads = Vec::new();
        for (i,(width,height)) in sizes.into_iter().enumerate() {
            let node = i as NodeId+1;
            let contract = BufferContract{size:BufferSize::Fixed{width,height},..SCALAR};
            requests.push(CaptureRequest{contract,..request(node,&[])});
            reads.push(read(key(node),contract,FrameRead::Current));
        }
        requests.push(request(4,&[]));
        reads.push(current(4));
        assert_eq!(NativePassPlan::build(&requests,&inputs(&reads),(1,1),TimingPolicy::CurrentOnly),
            Err(PlanError::AllocationBudget));
        reads.pop();
        let plan = NativePassPlan::build(&requests,&inputs(&reads),(1,1),TimingPolicy::CurrentOnly).unwrap();
        assert_eq!(plan.auxiliary_bytes(),BUFFER_BUDGET-BYTES_PER_PASS_PIXEL);
        assert_eq!(plan.passes()[2].size,(2047,1));
        let sources = plan.passes().iter().map(|pass|(pass.key,"void main(){}".into())).collect();
        let header = plan.native_manifest(&sources).unwrap().unwrap();
        let json: serde_json::Value = serde_json::from_str(header.trim_start_matches(MARKER)).unwrap();
        assert_eq!(json["buffers"][0]["size"],serde_json::json!([2048,2048]));
        assert_eq!(json["buffers"][2]["size"],serde_json::json!([2047,1]));
    }

    #[test]
    fn manifest_is_native_v1_deterministic_and_sources_are_keyed() {
        let p = plan(&[request(1,&[]),request(2,&[current(1)])],&[current(2)]).unwrap();
        let native = "#version 330 core\nout vec4 fragColor;\nvoid main(){fragColor=vec4(-2.0,4.0,0.0,1.0);}";
        let mut sources = BTreeMap::from([(key(2),native.to_owned()),(key(1),native.to_owned())]);
        let header = p.native_manifest(&sources).unwrap().unwrap();
        assert!(header.starts_with("// Screenshaver-Multipass-v1: "));
        validate_manifest_header(&header).unwrap();
        let json: serde_json::Value = serde_json::from_str(header.trim_start_matches("// Screenshaver-Multipass-v1: ")).unwrap();
        assert_eq!(json["buffers"][0]["source"],native); // no capture shader clamping
        assert!(json["buffers"][0]["size"].is_null());
        assert_eq!(json["buffers"][1]["channels"][0]["buffer"],0);
        assert_eq!(json["image"][0]["buffer"],1);
        assert_eq!(json["image"][0]["previous"],false);
        assert_eq!(p.native_manifest(&sources).unwrap(),Some(header));
        sources.remove(&key(1));
        assert_eq!(p.native_manifest(&sources),Err(ManifestError::SourceSetMismatch));
        sources.insert(key(1)," ".into());
        assert_eq!(p.native_manifest(&sources),Err(ManifestError::EmptySource(key(1))));
        sources.insert(key(1),"x".repeat(MAX_MANIFEST_BYTES+1));
        assert_eq!(p.native_manifest(&sources),Err(ManifestError::HeaderTooLarge));
        sources.insert(key(1),"x".repeat(MAX_MANIFEST_BYTES/2));
        sources.insert(key(2),"x".repeat(MAX_MANIFEST_BYTES/2));
        assert_eq!(p.native_manifest(&sources),Err(ManifestError::HeaderTooLarge));
    }
}

// First production-supported resource declarations and selective expansion. These are deliberately
// compiler-owned, and not inferred from matching output types. Registration
// is append-only and independent of the module JSON schema.
pub(crate) const PORT_TYPE: &str = "render_buffer_2d";
pub(crate) const FBM_ID: &str = "screenshaver.noise.fbm_2d";
pub(crate) const FLOW_ID: &str = "screenshaver.noise.flow_modulated_fractal_noise_2d";
pub(crate) const FILTER_ID: &str = "screenshaver.compositing.anisotropic_edge_preserving_filter_2d";
pub(crate) const PILOT_CONTRACT: BufferContract = BufferContract {
    payload: BufferPayload::Scalar, domain: BufferDomain::MakerUv, size: BufferSize::Scene,
};
const CONTRACT: ResourceContract = ResourceContract::RenderBuffer2D(PILOT_CONTRACT);
const FBM_PORTS: &[PortDeclaration] = &[
    PortDeclaration { id:"scalar_buffer", contract:CONTRACT, binding:Binding::Capture{value_output:"field"} },
];
const FLOW_PORTS: &[PortDeclaration] = &[
    PortDeclaration { id:"scalar_buffer", contract:CONTRACT, binding:Binding::Capture{value_output:"noise"} },
];
const FILTER_PORTS: &[PortDeclaration] = &[
    PortDeclaration { id:"source_buffer", contract:CONTRACT, binding:Binding::Sample{legacy_input:"source",timing:FrameRead::Current} },
    PortDeclaration { id:"guide_buffer", contract:CONTRACT, binding:Binding::Sample{legacy_input:"guide",timing:FrameRead::Current} },
    PortDeclaration { id:"filtered_buffer", contract:CONTRACT, binding:Binding::Capture{value_output:"filtered"} },
];
/// Explicitly audited scene-space producers. Store the ordinary rendered
/// output, never infer eligibility from its type alone. A height map is
/// distinct from generic dimensionless noise (even though both occupy R).
pub(crate) const HEIGHT_CONTRACT: BufferContract = BufferContract {
    payload: BufferPayload::Height, domain: BufferDomain::MakerUv, size: BufferSize::Scene,
};
const HEIGHT_RESOURCE: ResourceContract = ResourceContract::RenderBuffer2D(HEIGHT_CONTRACT);
const fn scalar_capture(output: &'static str) -> PortDeclaration {
    PortDeclaration { id:"scalar_buffer", contract:CONTRACT, binding:Binding::Capture{value_output:output} }
}
const HEIGHT_PORTS: &[PortDeclaration] = &[
    PortDeclaration { id:"height_buffer", contract:HEIGHT_RESOURCE, binding:Binding::Capture{value_output:"height"} },
];
const HEIGHT_INPUTS: &[PortDeclaration] = &[
    PortDeclaration { id:"height_buffer", contract:HEIGHT_RESOURCE, binding:Binding::Sample{legacy_input:"field",timing:FrameRead::Current} },
];
pub(crate) const HEIGHT_NORMAL_ID: &str = "screenshaver.geometry.height_field_normal_2d";
pub(crate) const GRID_ID: &str = "screenshaver.geometry.deformed_grid_surface_3d";
// Kept as explicit lists for registration and regression tests. The signed
// output is used instead of its normalized companion. No constant-coordinate
// defaults, world-space SDFs, masks or feedback outputs are included here.
const SCALAR_PRODUCERS: &[(&str, &[PortDeclaration])] = &[
    ("screenshaver.noise.fractal_triangle_wave_noise_2d", &[scalar_capture("signed_field")]),
    ("screenshaver.noise.gradient_attenuated_fractal_noise_2d", &[scalar_capture("signed_noise")]),
    ("screenshaver.noise.localized_directional_kernel_noise_2d", &[scalar_capture("signed_noise")]),
    ("screenshaver.noise.rotating_gradient_noise_2d", &[scalar_capture("signed_noise")]),
    ("screenshaver.noise.simplex_gradient_noise_2d", &[scalar_capture("signed_noise")]),
    ("screenshaver.noise.turbulent_ridged_fractal_noise_2d", &[scalar_capture("noise")]),
];
const HEIGHT_PRODUCERS: &[&str] = &[
    "screenshaver.dynamics.binary_merger_wave_field_2d",
    "screenshaver.fields.capillary_gravity_wave_field_2d",
    "screenshaver.fields.multioctave_directional_wave_height_field_2d",
    "screenshaver.fields.gerstner_wave_surface_mapping_3d",
    "screenshaver.geometry.interlaced_geometric_weave_field_2d",
    "screenshaver.fields.aeolian_ripple_field_2d",
    "screenshaver.procedural_textures.condensation_rivulet_lens_field_2d",
    "screenshaver.procedural_textures.woven_yarn_fiber_relief_field_2d",
];
fn pilot_declarations(m:&Module)->&'static [PortDeclaration] {
    if m.trust != Trust::Official { return &[]; }
    let ports: &'static [PortDeclaration]=match m.id.as_str() {
        FBM_ID=>FBM_PORTS, FLOW_ID=>FLOW_PORTS, FILTER_ID=>FILTER_PORTS,
        HEIGHT_NORMAL_ID|GRID_ID=>HEIGHT_INPUTS,
        id=> {
            if HEIGHT_PRODUCERS.contains(&id) { HEIGHT_PORTS }
            else { SCALAR_PRODUCERS.iter().find(|(name,_)|*name==id).map_or(&[] as &[PortDeclaration],|(_,ports)|*ports) }
        }
    };
    if !ports.is_empty() && (super::is_multipass_module(&m.id) || m.helpers.contains("iChannel")
        || m.glsl_outputs.iter().any(|s|s.contains("iChannel"))
        || m.inputs.iter().any(|p|p.default.contains("iChannel"))) {
        return &[];
    }
    ports
}
fn active_registry()->&'static ResourceRegistry {
    static REGISTRY:std::sync::OnceLock<ResourceRegistry>=std::sync::OnceLock::new();
    REGISTRY.get_or_init(||{
        let mut registry=ResourceRegistry::default();
        for id in [FBM_ID,FLOW_ID,FILTER_ID,HEIGHT_NORMAL_ID,GRID_ID].into_iter()
            .chain(SCALAR_PRODUCERS.iter().map(|(id,_)|*id))
            .chain(HEIGHT_PRODUCERS.iter().copied()) {
            let Some(m)=crate::maker_library::get().module(id) else {continue};
            for &declaration in pilot_declarations(m) {
                registry.register(m,declaration).expect("audited resource port declaration");
            }
        }
        registry
    })
}
pub(crate) fn port_count(m:&Module,direction:Direction)->usize {
    pilot_declarations(m).iter().filter(|p|p.binding.direction()==direction).count()
}
pub(crate) fn port_at(m:&Module,direction:Direction,slot:usize)->Option<RegisteredPort>{
    if pilot_declarations(m).is_empty(){return None}
    active_registry().by_slot(&m.id,direction,slot)
}
pub(crate) fn port_id(m:&Module,direction:Direction,id:&str)->Option<RegisteredPort>{
    if pilot_declarations(m).is_empty(){return None}
    active_registry().by_id(&m.id,direction,id)
}
pub(crate) fn descriptor(port:RegisteredPort)->crate::maker_module::Port{
    let id=port.declaration.id;
    let name=match id{
        "scalar_buffer"=>"Scalar Buffer",
        "source_buffer"=>"Source Buffer",
        "guide_buffer"=>"Guide Buffer",
        "filtered_buffer"=>"Filtered Buffer",
        "height_buffer"=>"Height Buffer",
        _=>id,
    };
    crate::maker_module::Port{id:id.into(),name:name.into(),ty:PORT_TYPE.into(),default:String::new(),semantic_role:String::new()}
}
pub(crate) fn legacy_input_for(m:&Module,slot:usize)->Option<usize>{
    let Binding::Sample{legacy_input,..}=port_at(m,Direction::Input,slot)?.declaration.binding else{return None};
    m.inputs.iter().position(|p|p.id==legacy_input)
}
pub(crate) fn resource_input_for(m:&Module,legacy:usize)->Option<usize>{
    let id=m.inputs.get(legacy)?.id.as_str();
    pilot_declarations(m).iter().find_map(|decl|{
        match decl.binding { Binding::Sample{legacy_input,..} if legacy_input==id =>port_id(m,Direction::Input,decl.id).map(|r|r.slot),_=>None }
    })
}
pub(crate) fn paired_input(m:&Module,slot:usize)->Option<usize>{
    if slot<m.inputs.len(){resource_input_for(m,slot)}else{legacy_input_for(m,slot)}
}
/// Return the resource wire taking the place of this ordinary/callable input.
pub(super) fn buffered_input(graph:&crate::maker_graph::Graph,id:NodeId,legacy:usize)->Option<crate::maker_graph::Connection>{
    let node=graph.node(id)?;
    graph.input_connection(id,resource_input_for(node.definition(),legacy)?)
}
pub(super) fn field_sampler_name(id:NodeId,legacy:usize)->String{
    format!("maker_buffer_field2d_{id}_{legacy}")
}

pub(crate) fn connection_read(graph:&crate::maker_graph::Graph,c:crate::maker_graph::Connection)->Result<ResourceRead,RegistryError>{
    let source=graph.node(c.from).and_then(Node::resolved_definition).ok_or(RegistryError::UnknownResourcePort)?;
    let target=graph.node(c.to).and_then(Node::resolved_definition).ok_or(RegistryError::UnknownResourcePort)?;
    let output=port_at(source,Direction::Output,c.from_port).ok_or(RegistryError::UnknownResourcePort)?;
    let input=port_at(target,Direction::Input,c.to_port).ok_or(RegistryError::UnknownResourcePort)?;
    let producer=CaptureKey{node:c.from,port:output.declaration.id,context:0};
    active_registry().read_for_wire(&source.id,producer,&target.id,input.declaration.id,FrameRead::Current)
}
pub(crate) fn is_resource_edge(graph:&crate::maker_graph::Graph,c:&crate::maker_graph::Connection)->bool{
    graph.node(c.to).and_then(Node::resolved_definition).is_some_and(|m|{
        c.to_port>=m.inputs.len() && port_at(m,Direction::Input,c.to_port).is_some()
    })
}
pub(crate) fn has_resource_edges(graph:&crate::maker_graph::Graph)->bool{
    graph.connections.iter().any(|c|is_resource_edge(graph,c))
}
pub(crate) fn active(graph:&crate::maker_graph::Graph)->bool{
    // Short circuit conventional graphs before doing any reachability work.
    if !has_resource_edges(graph){return false}
    let reachable=graph.output_reachable_ids();
    graph.connections.iter().any(|c|reachable.contains(&c.to)&&is_resource_edge(graph,c))
}

fn diagnostic(key:&str)->String{crate::manage_localization::runtime_text_or_factory_english(key)}

/// CPU stage projection. Traverse ordinary/callable dependencies, but stop
/// at a stored buffer boundary; the capture is planned exactly once.
#[derive(Clone)]
pub(super) struct ResourceStage {
    pub(super) reachable:std::collections::HashSet<NodeId>,
    pub(super) channels:Channels,
    pub(super) capture:Option<(NodeId,usize)>,
}
impl ResourceStage {
    pub(super) fn sample(&self,graph:&crate::maker_graph::Graph,id:NodeId,legacy:usize)->Result<Option<String>,String>{
        let Some(c)=buffered_input(graph,id,legacy) else{return Ok(None)};
        let read=connection_read(graph,c).map_err(|_|diagnostic("maker.resource.incompatible"))?;
        let channel=NativePassPlan::channel_for(&self.channels,read.key).ok_or_else(||diagnostic("maker.resource.plan"))?;
        // p is Maker's centered height-normalized coordinate. Use actual
        // source dimensions, so even textures of another aspect cannot
        // accidentally be sampled with consumer dimensions.
        // The finite grid's old local surface coordinates range over [-1,1]
        // in each axis. Project the *whole captured image* onto that square
        // surface. This opt-in normalized texture placement is not extrapolation
        // of an analytic height field outside the captured scene.
        if graph.node(id).is_some_and(|n|n.module_id==GRID_ID) {
            return Ok(Some(format!("texture(iChannel{channel}, p * 0.5 + vec2(0.5)).r")));
        }
        Ok(Some(format!("texture(iChannel{channel}, p * (float(textureSize(iChannel{channel},0).y) / vec2(textureSize(iChannel{channel},0))) + vec2(0.5)).r")))
    }
}

pub(super) struct GraphPlan {
    pub(super) plan:NativePassPlan,
    pub(super) stages:BTreeMap<CaptureKey,ResourceStage>,
    pub(super) image:ResourceStage,
}
fn stage_dependencies(graph:&crate::maker_graph::Graph,root:NodeId)->Result<(std::collections::HashSet<NodeId>,PassInputs),String>{
    let mut reachable=std::collections::HashSet::new();
    let mut reads=Vec::new();
    let mut pending=vec![root];
    while let Some(id)=pending.pop(){
        if !reachable.insert(id){continue}
        let node=graph.node(id).ok_or_else(||diagnostic("maker.resource.plan"))?;
        let m=node.resolved_definition().ok_or_else(||diagnostic("maker.resource.plan"))?;
        // Existing private multipass layouts own their channel assignments.
        // Reserve the pilot for purely spatial, official stage graphs until
        // external resource/channel and stateful integration is implemented.
        if super::is_multipass_module(&m.id) || m.trust!=Trust::Official
            || m.helpers.contains("iChannel") || m.glsl_outputs.iter().any(|s|s.contains("iChannel"))
            || m.inputs.iter().any(|p|p.default.contains("iChannel")){
            return Err(diagnostic("maker.resource.specialized_conflict"))
        }
        for c in graph.connections.iter().filter(|c|c.to==id){
            if is_resource_edge(graph,c){
                reads.push(connection_read(graph,*c).map_err(|_|diagnostic("maker.resource.incompatible"))?);
            }else{pending.push(c.from);}
        }
    }
    Ok((reachable,PassInputs{reads,external_channels:[false;CHANNEL_COUNT]}))
}
fn graph_plan(graph:&crate::maker_graph::Graph,scene:(u32,u32))->Result<GraphPlan,String>{
    let output=graph.nodes.iter().find(|n|n.definition().terminal).ok_or_else(||diagnostic("maker.resource.plan"))?.id;
    let (image_reachable,image_inputs)=stage_dependencies(graph,output)?;
    let mut pending=image_inputs.reads.clone();
    let mut requests=BTreeMap::new();
    let mut stage_info=BTreeMap::new();
    while let Some(read)=pending.pop(){
        let key=read.key.producer;
        if requests.contains_key(&key){continue}
        if requests.len()>=MAX_BUFFERS{return Err(diagnostic("maker.resource.pass_limit"))}
        let m=graph.node(key.node).and_then(Node::resolved_definition).ok_or_else(||diagnostic("maker.resource.plan"))?;
        let port=port_id(m,Direction::Output,key.port).ok_or_else(||diagnostic("maker.resource.plan"))?;
        let Binding::Capture{value_output}=port.declaration.binding else{return Err(diagnostic("maker.resource.plan"))};
        let backing=m.outputs.iter().position(|p|p.id==value_output).ok_or_else(||diagnostic("maker.resource.plan"))?;
        let (reachable,inputs)=stage_dependencies(graph,key.node)?;
        pending.extend(inputs.reads.iter().copied());
        stage_info.insert(key,(reachable,(key.node,backing)));
        requests.insert(key,CaptureRequest{key,contract:port.declaration.contract.buffer(),inputs});
    }
    let plan=NativePassPlan::build(&requests.into_values().collect::<Vec<_>>(),&image_inputs,scene,TimingPolicy::CurrentOnly)
        .map_err(|err|match err{
            PlanError::TooManyBuffers|PlanError::TooManyChannels=>diagnostic("maker.resource.pass_limit"),
            PlanError::AllocationBudget|PlanError::InvalidDimensions=>diagnostic("maker.resource.memory"),
            _=>diagnostic("maker.resource.plan"),
        })?;
    let stages=plan.passes().iter().map(|pass|{
        let (reachable,capture)=stage_info.remove(&pass.key).expect("planner's known capture");
        (pass.key,ResourceStage{reachable,channels:pass.channels,capture:Some(capture)})
    }).collect();
    let image=ResourceStage{reachable:image_reachable,channels:*plan.image_channels(),capture:None};
    Ok(GraphPlan{plan,stages,image})
}
pub(crate) fn validate_size(graph:&crate::maker_graph::Graph,w:i32,h:i32)->Result<(),String>{
    if !active(graph){return Ok(())}
    if w<=0||h<=0{return Err(diagnostic("maker.resource.memory"))}
    graph_plan(graph,(w as u32,h as u32)).map(|_|())
}
pub(crate) fn capture_roots(graph:&crate::maker_graph::Graph)->Result<Vec<NodeId>,String>{
    if !active(graph){return Ok(Vec::new())}
    Ok(graph_plan(graph,(1,1))?.plan.passes().iter().map(|p|p.key.node).collect())
}
pub(super) fn native_source(graph:&crate::maker_graph::Graph,curator:&str,watermark:bool)->Result<String,String>{
    graph.validate_renderable()?;
    let planned=graph_plan(graph,(1,1))?;
    let mut sources=BTreeMap::new();
    for pass in planned.plan.passes(){
        let stage=&planned.stages[&pass.key];
        let source=super::fragment_source_resource_stage(graph,"",false,stage)?;
        sources.insert(pass.key,source);
    }
    let mut image=super::fragment_source_resource_stage(graph,curator,watermark,&planned.image)?;
    let header=planned.plan.native_manifest(&sources).map_err(|_|diagnostic("maker.resource.plan"))?
        .ok_or_else(||diagnostic("maker.resource.plan"))?;
    image.push_str(&header);
    Ok(image)
}

#[cfg(test)]
mod pilot_tests {
    use super::*;
    use crate::maker_graph::Graph;
    use crate::maker_compiler::{fragment_source,fragment_source_for_export,fragment_source_for_file_export,ExportFormat};

    fn slot(g:&Graph,node:NodeId,dir:Direction,id:&str)->usize{
        let m=g.node(node).unwrap().definition();
        port_id(m,dir,id).unwrap().slot
    }
    fn connect(g:&mut Graph,source:NodeId,output:&str,target:NodeId,input:&str){
        let a=slot(g,source,Direction::Output,output);
        let b=slot(g,target,Direction::Input,input);
        g.connect(source,a,target,b).unwrap()
    }
    fn demo(buffered:bool)->(Graph,NodeId,NodeId){
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();let out=g.nodes[0].id;
        let flow=g.add(FLOW_ID,[0.,0.]).unwrap();
        let f=g.add(FILTER_ID,[200.,0.]).unwrap();
        let color=g.add("screenshaver.color.cosine_palette",[400.,0.]).unwrap();
        g.connect(f,0,color,0).unwrap();
        g.connect(color,0,out,0).unwrap();
        if buffered{
            connect(&mut g,flow,"scalar_buffer",f,"source_buffer");
        }else{
            g.connect(flow,0,f,0).unwrap();
        }
        (g,flow,f)
    }
    fn manifest(source:&str)->serde_json::Value{
        serde_json::from_str(source.lines().find_map(|s|s.strip_prefix(MARKER)).unwrap()).unwrap()
    }

    #[test]
    fn pilot_registered_ports_wire_with_unchanged_legacy_slots_and_fallbacks(){
        let (mut g,flow,f)=demo(false);
        let node=g.node(flow).unwrap();
        assert_eq!(node.output_port(3).unwrap().id,"callable_field");
        assert_eq!(node.output_port(4).unwrap().id,"scalar_buffer");
        assert_eq!(node.legacy_output_count(),4);
        assert_eq!(g.node(f).unwrap().input_count(),5);
        assert_eq!(g.node(f).unwrap().input_port(3).unwrap().id,"source_buffer");
        assert_eq!(g.node(f).unwrap().input_port(4).unwrap().id,"guide_buffer");
        assert_eq!(g.node(f).unwrap().output_port(6).unwrap().id,"filtered_buffer");
        let old=fragment_source_for_export(&g,"",ExportFormat::Native).unwrap();
        assert!(!old.contains(MARKER));
        assert!(g.connect(flow,4,f,3).is_err()); // legacy source remains connected
        assert!(g.connect(flow,0,f,3).is_err()); // scalar != resource
        assert_eq!(g.input_connection(f,0).unwrap().from,flow);
        g.disconnect_input(f,0);
        assert!(g.validate_renderable().is_err());
        g.connect(flow,4,f,3).unwrap();
        assert!(g.connect(flow,0,f,0).is_err());
        assert!(g.validate_renderable().is_ok());
        g.disconnect_input(f,3);
        g.connect(flow,0,f,0).unwrap();
        assert_eq!(fragment_source_for_export(&g,"",ExportFormat::Native).unwrap(),old);
    }

    #[test]
    fn pilot_end_to_end_capture_source_guide_reuse_and_native_only_exports(){
        let (mut g,flow,f)=demo(true);
        connect(&mut g,flow,"scalar_buffer",f,"guide_buffer");
        let src=fragment_source_for_export(&g,"",ExportFormat::Native).unwrap();
        assert_eq!(fragment_source(&g).unwrap(),src);
        let meta=manifest(&src);
        assert_eq!(meta["spatial"],true);
        let buffers=meta["buffers"].as_array().unwrap();
        assert_eq!(buffers.len(),1);
        let raw=buffers[0]["source"].as_str().unwrap();
        assert!(raw.contains(&format!("fragColor=vec4(v{flow}_p0,0.0,0.0,1.0);")));
        assert!(!raw.contains("fragColor=vec4(clamp"));
        let image=src.split_once(MARKER).unwrap().0;
        assert!(image.contains("uniform sampler2D iChannel0;"));
        assert!(image.contains("textureSize(iChannel0,0)"));
        assert!(!image.contains("float maker_fmfn_value("));
        assert!(image.contains(&format!("float maker_aef_{f}_source(vec2 p){{return texture(iChannel0")));
        assert!(image.contains(&format!("float maker_aef_{f}_guide(vec2 p){{return texture(iChannel0")));
        assert_eq!(meta["image"][0]["buffer"],0);
        assert!(meta["image"][1].is_null());
        let (_,rejections)=crate::preprocess_shader::analyze_native_shader(&src);
        assert!(rejections.is_empty(),"{rejections:?}");
        let (_,rejections)=crate::preprocess_shader::analyze_native_shader(raw);
        assert!(rejections.is_empty(),"{rejections:?}");
        validate_manifest_header(&src).unwrap();
        for format in [ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{
            assert!(fragment_source_for_export(&g,"",format).is_err());
            assert!(crate::maker_compiler::export_file(&g,"",format).is_err());
        }
        let file=fragment_source_for_file_export(&g,"curator",ExportFormat::Native).unwrap();
        assert_eq!(manifest(&file),meta); // only Image is watermarked
        let recorded=image.lines().find(|s|s.contains("scalar_buffer")&&s.starts_with("//")).unwrap();
        assert!(recorded.contains("render_buffer_2d"));
        if let Some(dir)=std::env::var_os("MAKER_RESOURCE_TEST_DIR"){
            std::fs::write(std::path::Path::new(&dir).join("pilot.glsl"),src).unwrap();
        }
    }

    #[test]
    fn pilot_two_stage_chain_distinct_guide_and_budget(){
        let (mut g,flow,first)=demo(true);
        let fbm=g.add(FBM_ID,[0.,100.]).unwrap();
        connect(&mut g,fbm,"scalar_buffer",first,"guide_buffer");
        let second=g.add(FILTER_ID,[400.,100.]).unwrap();
        connect(&mut g,first,"filtered_buffer",second,"source_buffer");
        connect(&mut g,flow,"scalar_buffer",second,"guide_buffer");
        let palette=g.nodes.iter().find(|n|n.module_id=="screenshaver.color.cosine_palette").unwrap().id;
        g.connect(second,0,palette,0).unwrap();
        let src=fragment_source(&g).unwrap();
        let plan=graph_plan(&g,(1280,720)).unwrap();
        assert_eq!(plan.plan.passes().len(),3);
        assert_eq!(plan.plan.passes()[2].key.node,first);
        let meta=manifest(&src);
        assert_eq!(meta["buffers"].as_array().unwrap().len(),3);
        assert!(meta["buffers"][2]["source"].as_str().unwrap().contains("texture(iChannel0"));
        assert!(meta["buffers"][2]["source"].as_str().unwrap().contains("texture(iChannel1"));
        assert_eq!(meta["image"][1]["buffer"],2);
        assert!(validate_size(&g,3840,2160).is_err());
        assert!(validate_size(&g,1280,720).is_ok());
        // The existing conservative source and admission limits remain in force.
        assert!(crate::maker_ui::adaptive_preview_work(&g).is_ok());
        crate::maker::candidate_complexity_gate(&src).unwrap();
        if let Some(dir)=std::env::var_os("MAKER_RESOURCE_TEST_DIR"){
            std::fs::write(std::path::Path::new(&dir).join("chain.glsl"),src).unwrap();
            std::fs::write(std::path::Path::new(&dir).join("chain_graph.json"),serde_json::to_string_pretty(&crate::maker::project_graph_to_wire(&g)).unwrap()).unwrap();
        }
        let mut root=second;
        for _ in 0..3{
            let next=g.add(FILTER_ID,[0.,0.]).unwrap();
            connect(&mut g,root,"filtered_buffer",next,"source_buffer");
            root=next;
        }
        g.connect(root,0,palette,0).unwrap();
        assert!(fragment_source(&g).is_err());
    }

    #[test]
    fn pilot_project_resource_ids_round_trip_and_numeric_legacy_does_not_infer(){
        let (g,flow,f)=demo(true);
        let wire=crate::maker::project_graph_to_wire(&g);
        let edge=wire["connections"].as_array().unwrap().iter().find(|v|v["from"].as_u64()==Some(flow)).unwrap();
        assert_eq!(edge["from_port_id"],"scalar_buffer");
        assert_eq!(edge["from_resource_type"],PORT_TYPE);
        assert_eq!(edge["to_port_id"],"source_buffer");
        assert_eq!(edge["to_resource_type"],PORT_TYPE);
        let restored=crate::maker::project_graph_from_wire(&wire).unwrap();
        assert_eq!(restored.connections,g.connections);
        assert_eq!(crate::maker::project_graph_to_wire(&restored),wire);
        assert_eq!(fragment_source(&restored).unwrap(),fragment_source(&g).unwrap());
        let worker=crate::maker::graph_from_wire(&crate::maker::graph_to_wire(&g)).unwrap();
        assert_eq!(worker.connections,g.connections);
        let mut outdated=wire.clone();
        for v in outdated["connections"].as_array_mut().unwrap(){
            if v["from"].as_u64()==Some(flow){
                let r=v.as_object_mut().unwrap();
                for k in ["from_port_id","from_resource_type","to_port_id","to_resource_type"]{r.remove(k);}
            }
        }
        let restored=crate::maker::project_graph_from_wire(&outdated).unwrap();
        assert!(restored.input_connection(f,3).is_none());
        assert_eq!(restored.unresolved_connections.len(),1);
        assert!(restored.validate_renderable().is_err());
        if let Some(dir)=std::env::var_os("MAKER_RESOURCE_TEST_DIR"){
            std::fs::write(std::path::Path::new(&dir).join("pilot_graph.json"),serde_json::to_string_pretty(&wire).unwrap()).unwrap();
        }
    }

    #[test]
    fn pilot_unreachable_wires_do_not_activate_and_specialized_graphs_rejected(){
        let (mut g,flow,f)=demo(false);
        let baseline=fragment_source_for_export(&g,"",ExportFormat::Native).unwrap();
        let orphan=g.add(FILTER_ID,[0.,0.]).unwrap();
        connect(&mut g,flow,"scalar_buffer",orphan,"source_buffer");
        assert!(!active(&g));
        assert_eq!(fragment_source_for_export(&g,"",ExportFormat::Native).unwrap(),baseline);
        g.disconnect_input(f,0);
        connect(&mut g,flow,"scalar_buffer",f,"source_buffer");
        let defocus=g.add(super::super::DEFOCUS_ID,[0.,0.]).unwrap();
        let pal=g.nodes.iter().find(|n|n.module_id=="screenshaver.color.cosine_palette").unwrap().id;
        let out=g.nodes[0].id;
        g.connect(pal,0,defocus,0).unwrap();g.connect(f,0,defocus,1).unwrap();
        g.connect(defocus,0,out,0).unwrap();
        assert!(g.validate_renderable().is_ok());
        assert!(fragment_source(&g).is_err());
    }

    // Expansion fixtures use actual official catalog definitions and graph wiring.
    fn batch4_scalar_graph(id:&str)->Graph {
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();
        let source=g.add(id,[0.,0.]).unwrap();
        let filter=g.add(FILTER_ID,[340.,0.]).unwrap();
        let palette=g.add("screenshaver.color.cosine_palette",[680.,0.]).unwrap();
        connect(&mut g,source,"scalar_buffer",filter,"source_buffer");
        g.connect(filter,0,palette,0).unwrap();
        g.connect(palette,0,g.nodes[0].id,0).unwrap();
        g
    }
    fn batch4_height_graph(id:&str,grid:bool)->Graph {
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();
        let source=g.add(id,[0.,0.]).unwrap();
        let consumer=g.add(if grid{GRID_ID}else{HEIGHT_NORMAL_ID},[340.,0.]).unwrap();
        connect(&mut g,source,"height_buffer",consumer,"height_buffer");
        let out=g.nodes[0].id;
        if grid{
            g.connect(consumer,0,out,0).unwrap();
        }else{
            let light=g.add("screenshaver.lighting.directional_light",[680.,0.]).unwrap();
            g.connect(consumer,0,light,1).unwrap();
            g.connect(light,0,out,0).unwrap();
        }
        g
    }
    fn batch4_check_export(g:&Graph,port:&str,backing:&str)->String {
        g.validate_renderable().unwrap();
        let n=&g.nodes[1];
        let output=n.definition().outputs.iter().position(|p|p.id==backing).unwrap();
        let resource=port_id(n.definition(),Direction::Output,port).unwrap();
        assert_eq!(resource.slot,n.legacy_output_count());
        assert_eq!(n.output_count(),n.legacy_output_count()+1);
        let src=fragment_source(g).unwrap();
        let mp=manifest(&src);
        let buffers=mp["buffers"].as_array().unwrap();
        assert_eq!(buffers.len(),1);
        let buffer=buffers[0]["source"].as_str().unwrap();
        assert!(buffer.contains(&format!("fragColor=vec4(v{}_p{},0.0,0.0,1.0);",n.id,output)));
        let (_,errors)=crate::preprocess_shader::analyze_native_shader(buffer);
        assert!(errors.is_empty(),"{}: {errors:?}",n.module_id);
        let (_,errors)=crate::preprocess_shader::analyze_native_shader(&src);
        assert!(errors.is_empty(),"{}: {errors:?}",n.module_id);
        crate::maker::candidate_complexity_gate(&src).unwrap();
        assert!(crate::maker_ui::adaptive_preview_work(g).is_ok(),"{}",n.module_id);
        let reopened=crate::maker::project_graph_from_wire(&crate::maker::project_graph_to_wire(g)).unwrap();
        assert_eq!(reopened.connections,g.connections);
        assert_eq!(fragment_source(&reopened).unwrap(),src);
        src
    }
    #[test]
    fn batch4_audited_scalar_producers_export_and_persist(){
        for &(id,ports) in SCALAR_PRODUCERS{
            let Binding::Capture{value_output}=ports[0].binding else{panic!("missing scalar output")};
            let g=batch4_scalar_graph(id);
            batch4_check_export(&g,"scalar_buffer",value_output);
        }
    }
    #[test]
    fn batch4_audited_height_producers_export_native_normals_and_grids(){
        for &id in HEIGHT_PRODUCERS{
            for grid in [false,true]{
                let g=batch4_height_graph(id,grid);
                let src=batch4_check_export(&g,"height_buffer","height");
                let consumer=&g.nodes[2];
                let input=port_id(consumer.definition(),Direction::Input,"height_buffer").unwrap();
                assert_eq!(input.slot,consumer.legacy_input_count());
                let image=src.split_once(MARKER).unwrap().0;
                assert!(image.contains(&format!("float maker_buffer_field2d_{}_0(vec2 p)",consumer.id)));
                if grid{
                    assert!(image.contains("p * 0.5 + vec2(0.5)"));
                    assert!(image.contains(&format!("clamp(maker_buffer_field2d_{}_0(uv), -1.0, 1.0)",consumer.id)));
                    assert!(image.contains("if (!true &&"));
                }else{
                    assert!(image.contains("float(textureSize(iChannel0,0).y)"));
                    assert!(image.contains(&format!("maker_buffer_field2d_{}_0(maker_uv+vec2(",consumer.id)));
                }
            }
        }
    }
    #[test]
    fn batch4_height_contract_is_distinct_and_original_ports_restore(){
        let mut g=batch4_height_graph("screenshaver.fields.gerstner_wave_surface_mapping_3d",false);
        for id in ["screenshaver.fields.damped_ripple_field_2d","screenshaver.fields.erosion_sediment_field_2d"]{
            let m=crate::maker_library::get().module(id).unwrap();
            assert!(super::super::is_multipass_module(id));
            assert_eq!(port_count(m,Direction::Output),0);
        }
        let (height,normal)=(g.nodes[1].id,g.nodes[2].id);
        let fbm=g.add(FBM_ID,[0.,0.]).unwrap();
        let filter=g.add(FILTER_ID,[0.,0.]).unwrap();
        let h=slot(&g,height,Direction::Output,"height_buffer");
        let v=slot(&g,fbm,Direction::Output,"scalar_buffer");
        let normal_input=slot(&g,normal,Direction::Input,"height_buffer");
        let source_input=slot(&g,filter,Direction::Input,"source_buffer");
        assert!(g.connect(fbm,v,normal,normal_input).is_err());
        assert!(g.connect(height,h,filter,source_input).is_err());
        let callable=g.node(height).unwrap().callable_output_index().unwrap();
        assert!(g.connect(height,callable,normal,0).is_err());
        g.disconnect_input(normal,normal_input);
        assert!(g.validate_renderable().is_err());
        g.connect(height,callable,normal,0).unwrap();
        let legacy=fragment_source(&g).unwrap();
        assert!(!legacy.contains(MARKER));
        assert!(legacy.contains(&format!("maker_field2d_{height}_{callable}")));
        assert!(g.connect(height,h,normal,normal_input).is_err());
        g.disconnect_input(normal,0);
        g.connect(height,h,normal,normal_input).unwrap();
        let new=fragment_source(&g).unwrap();
        assert!(new.contains(MARKER));
        // An older numeric endpoint cannot be misread as the height buffer.
        let mut wire=crate::maker::project_graph_to_wire(&g);
        let edge=wire["connections"].as_array_mut().unwrap().iter_mut()
            .find(|v|v["from"].as_u64()==Some(height)).unwrap().as_object_mut().unwrap();
        for k in ["from_port_id","from_resource_type","to_port_id","to_resource_type"]{edge.remove(k);}
        let migrated=crate::maker::project_graph_from_wire(&wire).unwrap();
        assert_eq!(migrated.unresolved_connections.len(),1);
        assert!(migrated.validate_renderable().is_err());
        // A grid remains usable with its original built-in presets.
        let mut grid=batch4_height_graph("screenshaver.fields.gerstner_wave_surface_mapping_3d",true);
        let id=grid.nodes[2].id;let input=slot(&grid,id,Direction::Input,"height_buffer");
        grid.disconnect_input(id,input);
        let preset=fragment_source(&grid).unwrap();
        assert!(!preset.contains(MARKER));
        assert!(preset.contains("if (!false &&"));
    }
    #[test]
    fn batch4_height_fanout_and_callable_reuse(){
        let mut g=batch4_height_graph("screenshaver.geometry.interlaced_geometric_weave_field_2d",false);
        let (height,normal,light,out)=(g.nodes[1].id,g.nodes[2].id,g.nodes[3].id,g.nodes[0].id);
        let grid=g.add(GRID_ID,[350.,250.]).unwrap();
        connect(&mut g,height,"height_buffer",grid,"height_buffer");
        let mix=g.add("screenshaver.compositing.screen_color_blend",[900.,0.]).unwrap();
        g.connect(light,0,mix,0).unwrap();
        g.connect(grid,0,mix,1).unwrap();
        g.connect(mix,0,out,0).unwrap();
        let src=fragment_source(&g).unwrap();
        assert_eq!(manifest(&src)["buffers"].as_array().unwrap().len(),1);
        let image=src.split_once(MARKER).unwrap().0;
        assert!(image.contains(&format!("float maker_buffer_field2d_{normal}_0")));
        assert!(image.contains(&format!("float maker_buffer_field2d_{grid}_0")));
        assert!(image.contains("texture(iChannel0"));
        assert!(!image.contains("uniform sampler2D iChannel1"));
        crate::maker::candidate_complexity_gate(&src).unwrap();
        // A legacy filter repeatedly calls the new buffered height normal's
        // gradient magnitude. Its field callback must resolve in the same stage.
        let filter=g.add(FILTER_ID,[0.,0.]).unwrap();
        let pal=g.add("screenshaver.color.cosine_palette",[0.,0.]).unwrap();
        g.connect(normal,2,filter,0).unwrap();g.connect(filter,0,pal,0).unwrap();g.connect(pal,0,out,0).unwrap();
        let src=fragment_source(&g).unwrap();
        assert!(src.contains(&format!("float maker_callable_{normal}_2(vec3 maker_position)")));
        assert_eq!(manifest(&src)["buffers"].as_array().unwrap().len(),1);
        crate::maker::candidate_complexity_gate(&src).unwrap();
    }
    #[test]
    fn batch4_write_examples_and_work_budget(){
        let scalar=batch4_scalar_graph("screenshaver.noise.rotating_gradient_noise_2d");
        let normal=batch4_height_graph("screenshaver.procedural_textures.woven_yarn_fiber_relief_field_2d",false);
        let grid=batch4_height_graph("screenshaver.fields.gerstner_wave_surface_mapping_3d",true);
        for (name,g) in [("scalar_filter",scalar),("woven_relief",normal),("ripple_grid",grid)]{
            assert!(validate_size(&g,1280,720).is_ok());
            let (work,_)=crate::maker_ui::adaptive_preview_work(&g).unwrap();
            assert!(work>0);
            let source=fragment_source(&g).unwrap();
            if let Some(dir)=std::env::var_os("MAKER_RESOURCE_TEST_DIR"){
                let path=std::path::Path::new(&dir);
                std::fs::write(path.join(format!("{name}.glsl")),source).unwrap();
                std::fs::write(path.join(format!("{name}.json")),serde_json::to_string_pretty(&crate::maker::project_graph_to_wire(&g)).unwrap()).unwrap();
            }
        }
    }
    #[test]
    #[ignore = "requires an OpenGL 3.3 context (SDL offscreen or desktop)"]
    fn batch4_native_gl_all_producers_and_both_height_consumers(){
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let a=video.gl_attr();a.set_context_profile(sdl2::video::GLProfile::Core);a.set_context_version(3,3);}
        let win=video.window("Maker height buffer test",16,16).hidden().opengl().build().unwrap();
        let _context=win.gl_create_context().unwrap();
        gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        // Use the same Preview and native multi-pass frame renderer as MP4.
        // Draw each producer; no mere source-string or mock GL validation.
        let mut cases:Vec<(&str,Graph)>=SCALAR_PRODUCERS.iter().map(|(id,_)|(*id,batch4_scalar_graph(id))).collect();
        for &id in HEIGHT_PRODUCERS{
            cases.push((id,batch4_height_graph(id,false)));
            cases.push((id,batch4_height_graph(id,true)));
        }
        // Exercise the nontrivial coexisting channels and the callable
        // wrapper in actual GL as well as the structural tests above.
        {
            let mut g=batch4_height_graph("screenshaver.geometry.interlaced_geometric_weave_field_2d",false);
            let (height,light,out)=(g.nodes[1].id,g.nodes[3].id,g.nodes[0].id);
            let grid=g.add(GRID_ID,[0.,0.]).unwrap();
            connect(&mut g,height,"height_buffer",grid,"height_buffer");
            let mix=g.add("screenshaver.compositing.screen_color_blend",[0.,0.]).unwrap();
            g.connect(light,0,mix,0).unwrap();g.connect(grid,0,mix,1).unwrap();
            let noise=g.add("screenshaver.noise.rotating_gradient_noise_2d",[0.,0.]).unwrap();
            let filter=g.add(FILTER_ID,[0.,0.]).unwrap();
            let pal=g.add("screenshaver.color.cosine_palette",[0.,0.]).unwrap();
            connect(&mut g,noise,"scalar_buffer",filter,"source_buffer");
            g.connect(filter,0,pal,0).unwrap();
            let second=g.add("screenshaver.compositing.screen_color_blend",[0.,0.]).unwrap();
            g.connect(mix,0,second,0).unwrap();g.connect(pal,0,second,1).unwrap();g.connect(second,0,out,0).unwrap();
            assert_eq!(manifest(&fragment_source(&g).unwrap())["buffers"].as_array().unwrap().len(),2);
            cases.push(("mixed_scalar_height_shared_fanout",g));
        }
        {
            let mut g=batch4_height_graph("screenshaver.geometry.interlaced_geometric_weave_field_2d",false);
            let (normal,out)=(g.nodes[2].id,g.nodes[0].id);
            let filter=g.add(FILTER_ID,[0.,0.]).unwrap();
            let pal=g.add("screenshaver.color.cosine_palette",[0.,0.]).unwrap();
            g.connect(normal,2,filter,0).unwrap();g.connect(filter,0,pal,0).unwrap();g.connect(pal,0,out,0).unwrap();
            cases.push(("buffered_height_repeated_legacy_callable",g));
        }
        for (id,g) in cases{
            let frames=if id=="screenshaver.fields.gerstner_wave_surface_mapping_3d"{3}else{1};
            let mut pixels=Vec::new();
            crate::maker_preview::render_mp4_frames(&g,96,72,frames,30,|_,p|{
                assert_eq!(p.len(),96*72*4);
                assert!(p.chunks_exact(4).all(|c|c[3]==255));
                pixels.push(p.to_vec());
                Ok(())
            }).unwrap_or_else(|e|panic!("{id} with {}: {e}",g.nodes[2].module_id));
            assert_eq!(pixels.len(),frames as usize);
            if frames==3{
                let range=pixels[1].chunks_exact(4).map(|p|p[0]).fold((255u8,0u8),|(lo,hi),v|(lo.min(v),hi.max(v)));
                assert!(range.1.saturating_sub(range.0)>8,"{id}: flat rendered image {range:?}");
                assert!(pixels[0]!=pixels[1]&&pixels[1]!=pixels[2],"{id}: stale capture");
            }
            eprintln!("BATCH4_NATIVE_GL {id} -> {}: {frames} frame(s)",g.nodes[2].module_id);
        }
    }

    // Opt-in native OpenGL integration test (SDL offscreen/Mesa is sufficient).
    // Test actual multipass runtime, not a second implementation of its renderer.
    #[test]
    #[ignore = "requires an OpenGL 3.3 context (SDL offscreen or desktop)"]
    fn pilot_native_gl_pixels_clock_and_resize(){
        let (mut g,flow,f)=demo(true);
        let (mut ordinary,old_flow,old_f)=demo(false);
        for (graph,noise,filter) in [(&mut g,flow,f),(&mut ordinary,old_flow,old_f)]{
            let n=graph.node_mut(noise).unwrap();
            n.parameters.insert("amplitude".into(),serde_json::json!(8.0));
            n.parameters.insert("speed".into(),serde_json::json!(1.0));
            graph.node_mut(filter).unwrap().parameters.insert("blend".into(),serde_json::json!(0.0));
        }
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let attr=video.gl_attr();attr.set_context_profile(sdl2::video::GLProfile::Core);attr.set_context_version(3,3);}
        let win=video.window("Maker resource test",16,16).hidden().opengl().build().unwrap();
        let _context=win.gl_create_context().unwrap();
        gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        const VERTEX:&str="#version 330 core\nvoid main(){const vec2 p[3]=vec2[3](vec2(-1,-1),vec2(3,-1),vec2(-1,3));gl_Position=vec4(p[gl_VertexID],0,1);}";
        let src=fragment_source(&g).unwrap();
        let legacy=fragment_source_for_export(&ordinary,"",ExportFormat::Native).unwrap();
        let (image,mut runtime)=crate::compile_shader::multipass::build(VERTEX,&src).unwrap();
        let rt=runtime.as_mut().unwrap();
        let legacy=crate::compile_shader::build_program(VERTEX,&legacy).unwrap();
        let raw_src=manifest(&src)["buffers"][0]["source"].as_str().unwrap().to_owned();
        let raw=crate::compile_shader::build_program(VERTEX,&raw_src).unwrap();
        unsafe{
            let(mut vao,mut fbo,mut tex)=(0,0,0);
            gl::GenVertexArrays(1,&mut vao);gl::BindVertexArray(vao);
            gl::GenFramebuffers(1,&mut fbo);gl::GenTextures(1,&mut tex);
            let setup=|w,h|{
                gl::ActiveTexture(gl::TEXTURE0);gl::BindTexture(gl::TEXTURE_2D,tex);
                gl::TexImage2D(gl::TEXTURE_2D,0,gl::RGBA32F as i32,w,h,0,gl::RGBA,gl::FLOAT,std::ptr::null());
                gl::BindFramebuffer(gl::FRAMEBUFFER,fbo);
                gl::FramebufferTexture2D(gl::FRAMEBUFFER,gl::COLOR_ATTACHMENT0,gl::TEXTURE_2D,tex,0);
                assert_eq!(gl::CheckFramebufferStatus(gl::FRAMEBUFFER),gl::FRAMEBUFFER_COMPLETE);
                gl::BindTexture(gl::TEXTURE_2D,0);gl::Viewport(0,0,w,h);
            };
            let pixels=|w:i32,h:i32|{
                let mut v=vec![0f32;(w*h*4) as usize];
                gl::ReadPixels(0,0,w,h,gl::RGBA,gl::FLOAT,v.as_mut_ptr().cast());
                assert!(v.iter().all(|v|v.is_finite()));v
            };
            let draw=|program,w,h,t|{
                gl::UseProgram(program);
                gl::Uniform3f(gl::GetUniformLocation(program,c"iResolution".as_ptr()),w as f32,h as f32,1.);
                gl::Uniform1f(gl::GetUniformLocation(program,c"iTime".as_ptr()),t);
                gl::DrawArrays(gl::TRIANGLES,0,3);
            };
            setup(96,72);
            draw(raw,96,72,0.);
            let p=pixels(96,72);
            let (min,max)=p.chunks_exact(4).map(|rgb|rgb[0]).fold((f32::INFINITY,f32::NEG_INFINITY),|(a,b),v|(a.min(v),b.max(v)));
            assert!(min< -0.2 && max>1.0,"raw signed/HDR range {min}..{max}");
            let mut prior:Option<Vec<f32>>=None;
            for (w,h,t,speed) in [(96,72,0.,0.25),(96,72,1.25,0.25),(96,72,2.3,0.),(96,72,-0.6,-0.5),(120,80,1.5,2.)]{
                setup(w,h);draw(legacy,w,h,t);let expected=pixels(w,h);
                gl::UseProgram(image);
                rt.draw_with_speed(image,(w,h),t,speed).unwrap();
                let actual=pixels(w,h);
                let mean=actual.iter().zip(&expected).map(|(a,b)|(a-b).abs()).sum::<f32>()/actual.len() as f32;
                assert!(mean<0.005,"{w}x{h} time {t} speed {speed}: mean error {mean}");
                if let Some(previous)=prior.as_ref().filter(|v|v.len()==actual.len()){
                    let delta=actual.iter().zip(previous).map(|(a,b)|(a-b).abs()).sum::<f32>()/actual.len() as f32;
                    assert!(delta>0.001,"stale current-frame buffer at time {t}: {delta}");
                }
                eprintln!("PILOT_NATIVE_GL {w}x{h} time={t} speed={speed} mean_error={mean:.6}");
                prior=Some(actual);
            }
            eprintln!("PILOT_NATIVE_GL raw_range={min:.3}..{max:.3}");
            gl::DeleteProgram(raw);gl::DeleteProgram(legacy);gl::DeleteProgram(image);
            gl::DeleteTextures(1,&tex);gl::DeleteFramebuffers(1,&fbo);gl::DeleteVertexArrays(1,&vao);
        }
        drop(runtime);
        // A real three-pass chain, with nonzero filter blend, rendered by the
        // production MP4 frame path (before the existing video encoder).
        let (mut chain,flow,first)=demo(true);
        chain.node_mut(flow).unwrap().parameters.insert("speed".into(),serde_json::json!(2.0));
        chain.node_mut(first).unwrap().parameters.insert("blend".into(),serde_json::json!(0.75));
        let fbm=chain.add(FBM_ID,[0.,200.]).unwrap();
        connect(&mut chain,fbm,"scalar_buffer",first,"guide_buffer");
        let second=chain.add(FILTER_ID,[400.,200.]).unwrap();
        chain.node_mut(second).unwrap().parameters.insert("blend".into(),serde_json::json!(0.75));
        connect(&mut chain,first,"filtered_buffer",second,"source_buffer");
        connect(&mut chain,flow,"scalar_buffer",second,"guide_buffer");
        let palette=chain.nodes.iter().find(|n|n.module_id=="screenshaver.color.cosine_palette").unwrap().id;
        chain.connect(second,0,palette,0).unwrap();
        let mut frames=Vec::<Vec<u8>>::new();
        crate::maker_preview::render_mp4_frames(&chain,96,72,3,30,|i,pixels|{
            assert_eq!(i as usize,frames.len());
            assert_eq!(pixels.len(),96*72*4);
            assert!(pixels.chunks_exact(4).all(|p|p[3]==255));
            let (min,max)=pixels.chunks_exact(4).map(|p|p[0]).fold((255u8,0u8),|(a,b),v|(a.min(v),b.max(v)));
            assert!(max.saturating_sub(min)>10,"frame {i} unexpectedly uniform: {min}..{max}");
            frames.push(pixels.to_vec());
            Ok(())
        }).unwrap();
        assert_eq!(frames.len(),3);
        assert!(frames[0]!=frames[1]&&frames[1]!=frames[2],"current-frame buffer did not update in MP4 frame path");
        eprintln!("PILOT_MP4_FRAME_PATH three buffers, three nonuniform animated RGBA8 frames");
    }
}
