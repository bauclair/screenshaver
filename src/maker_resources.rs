//! Shared Maker resource contracts and native v1 pass planning.
//!
//! Native spatial buffers, explicit delayed feedback and inline opaque materials.
//! Discovery currently explores only current-frame spatial buffers.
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
/// seventh data format. Material3D is an inline typed surface record.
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
    VolumeDensity,
    IndexedMesh,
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
    /// Signed partial derivatives of a scalar relief along planar X/Y.
    SurfaceGradient2D,
    /// Signed +Z-facing normal of a planar relief, not a world-space hit normal.
    SignedNormal3D,
    /// Linear-light RGB, including HDR values.
    LinearRgb,
    /// Linear distance along the agreed ray. Camera and miss convention
    /// must be verified by a paired producer/consumer implementation.
    LinearDepth,
    /// Internal physical capture only: unclamped RGB with positive distance in A.
    PackedSceneRgbDepth,
}

impl BufferPayload {
    pub(crate) const fn value_type(self) -> &'static str {
        match self {
            Self::Scalar | Self::Height | Self::Mask | Self::SignedDistance2D |
            Self::LinearDepth | Self::VolumeDensity => "float",
            Self::Offset2D | Self::Velocity2D | Self::SurfaceGradient2D => "vec2",
            Self::SignedNormal3D | Self::LinearRgb => "vec3",
            Self::PackedSceneRgbDepth|Self::IndexedMesh => "vec4",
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
    VolumeAtlas,
    MeshAtlas,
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
    /// Opaque linear RGB, perceptual roughness and metallic fraction.
    Material3D,
    /// One ordered 2D polyline, at most 129 points, with explicit closure.
    CurveStream2D,
    /// One ordered 3D polyline, at most 129 points.
    CurveStream3D,
    /// Up to 256 deterministic planar particle records, with explicit lifetime and periodic span.
    ParticleStream2D,
    /// Up to 64 explicit spatial records with local velocity and lifetime.
    ParticleStream3D,
    Volume3D,
    Mesh3D,
}

impl ResourceContract {
    pub(crate) const fn kind(self) -> ResourceKind {
        match self { Self::RenderBuffer2D(_) => ResourceKind::RenderBuffer2D, Self::Material3D=>ResourceKind::Material3D, Self::CurveStream2D|Self::CurveStream3D=>ResourceKind::CurveStream,Self::ParticleStream2D|Self::ParticleStream3D=>ResourceKind::ParticleStream,Self::Volume3D=>ResourceKind::Volume3D,Self::Mesh3D=>ResourceKind::Mesh3D }
    }

    pub(crate) const fn type_identifier(self)->&'static str {
        match self{Self::CurveStream3D=>super::curves3d::PORT_TYPE,Self::ParticleStream2D=>super::particles2d::PORT_TYPE,Self::ParticleStream3D=>super::particles3d::PORT_TYPE,_=>self.kind().identifier()}
    }

    fn buffer(self) -> BufferContract {
        match self { Self::RenderBuffer2D(buffer) => buffer, Self::Volume3D=>super::volumes::PHYSICAL,Self::Mesh3D=>super::meshes::PHYSICAL, Self::Material3D|Self::CurveStream2D|Self::CurveStream3D|Self::ParticleStream2D|Self::ParticleStream3D=>unreachable!("inline records are not captured textures") }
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
    /// Dedicated RGB image input consumed only by a WarpedRgb capture.
    ImageSource { timing: FrameRead },
    /// Store RGB sampled at an existing planar coordinate output.
    WarpedRgb { coordinate_output: &'static str },
    MaterialInput,
    MaterialOutput,
    CurveInput,
    CurveOutput,
    ParticleInput,
    ParticleOutput,
    VolumeCapture{value_output:&'static str},
    MeshCapture,
    MeshSample,
    VolumeSample{legacy_input:&'static str},
}

impl Binding {
    pub(crate) const fn direction(self) -> Direction {
        match self {
            Self::Capture { .. } | Self::WarpedRgb { .. } | Self::MaterialOutput | Self::CurveOutput | Self::ParticleOutput | Self::VolumeCapture{..}|Self::MeshCapture => Direction::Output,
            Self::Sample { .. } | Self::ImageSource { .. } | Self::MaterialInput | Self::CurveInput | Self::ParticleInput | Self::VolumeSample{..}|Self::MeshSample => Direction::Input,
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
        if module.trust != Trust::Official || (module.terminal && !(module.id==OUTPUT_ID && declaration==OUTPUT_RGB))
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
        if matches!(declaration.binding,Binding::MeshCapture|Binding::MeshSample)!=(declaration.contract==ResourceContract::Mesh3D){return Err(RegistryError::InvalidContract)}
        let is_volume=matches!(declaration.binding,Binding::VolumeCapture{..}|Binding::VolumeSample{..});
        if is_volume!=(declaration.contract==ResourceContract::Volume3D){return Err(RegistryError::InvalidContract)}
        let is_material=matches!(declaration.binding,Binding::MaterialInput|Binding::MaterialOutput);
        if is_material!=(declaration.contract==ResourceContract::Material3D){return Err(RegistryError::InvalidContract)}
        let is_particle=matches!(declaration.binding,Binding::ParticleInput|Binding::ParticleOutput);
        if is_particle!=matches!(declaration.contract,ResourceContract::ParticleStream2D|ResourceContract::ParticleStream3D){return Err(RegistryError::InvalidContract)}
        let is_curve=matches!(declaration.binding,Binding::CurveInput|Binding::CurveOutput);
        if is_curve!=matches!(declaration.contract,ResourceContract::CurveStream2D|ResourceContract::CurveStream3D){return Err(RegistryError::InvalidContract)}
        if let ResourceContract::RenderBuffer2D(contract)=declaration.contract{
            if matches!(contract.payload,BufferPayload::VolumeDensity|BufferPayload::IndexedMesh)||matches!(contract.domain,BufferDomain::VolumeAtlas|BufferDomain::MeshAtlas){return Err(RegistryError::InvalidContract)}
            contract.dimensions((1, 1)).map_err(|_| RegistryError::InvalidContract)?;
        }
        let direction = declaration.binding.direction();
        let legacy = match direction {
            Direction::Input => &module.inputs,
            Direction::Output => &module.outputs,
        };
        let key = (module.id.clone(), direction);
        let existing = self.ports.get(&key);
        let reserved = if direction==Direction::Output {
            crate::maker_module::reserved_resource_slot(&module.id,id,declaration.contract.type_identifier())
                .filter(|&slot| legacy.get(slot).is_some_and(|p|p.id==id&&p.ty==declaration.contract.type_identifier()))
        }else{None};
        if (reserved.is_none() && legacy.iter().any(|p| p.id == id))
            || existing.is_some_and(|ports| ports.iter().any(|p| p.declaration.id == id))
        {
            return Err(RegistryError::DuplicateId);
        }
        match declaration.binding {
            Binding::MeshCapture|Binding::MeshSample=>{if !super::meshes::declarations(module).contains(&declaration){return Err(RegistryError::InvalidContract)}},
            Binding::VolumeCapture{value_output:legacy_id}|Binding::VolumeSample{legacy_input:legacy_id}=>{
                if !pilot_declarations(module).contains(&declaration){return Err(RegistryError::InvalidContract)}
                if !legacy.iter().any(|p|p.id==legacy_id&&p.ty=="float"){return Err(RegistryError::IncompatibleLegacyType)}
            },
            Binding::ParticleInput|Binding::ParticleOutput=>{
                if !super::particles2d::declarations(module).contains(&declaration)&&!super::particles3d::declarations(module).contains(&declaration){return Err(RegistryError::InvalidContract)}
            },
            Binding::CurveInput|Binding::CurveOutput=>{
                if !super::curves::declarations(module).contains(&declaration)&&!super::curves3d::declarations(module).contains(&declaration){return Err(RegistryError::InvalidContract)}
            },
            Binding::MaterialInput|Binding::MaterialOutput=>{
                if !super::materials::declarations(module).contains(&declaration){return Err(RegistryError::InvalidContract)}
            },
            Binding::ImageSource{timing}=>{
                if declaration.contract!=RGB || (timing==FrameRead::Previous && declaration.id!=PREVIOUS_SOURCE_PORT)
                    || !pilot_declarations(module).contains(&declaration){
                    return Err(RegistryError::InvalidContract);
                }
            },
            Binding::WarpedRgb{coordinate_output}=>{
                if declaration.contract!=RGB || !pilot_declarations(module).contains(&declaration)
                    || self.by_id(&module.id,Direction::Input,WARP_SOURCE_PORT).is_none(){
                    return Err(RegistryError::InvalidContract);
                }
                let port=legacy.iter().find(|p|p.id==coordinate_output).ok_or(RegistryError::UnknownLegacyPort)?;
                if port.ty!="vec2"{return Err(RegistryError::IncompatibleLegacyType)}
            },
            Binding::Sample{legacy_input,timing:FrameRead::Previous}=>{
                // Delayed ordinary-input substitutes are explicit audited
                // alternatives to a current resource binding of the same
                // logical input and contract, never based on GLSL type alone.
                if !pilot_declarations(module).contains(&declaration)
                    || !existing.is_some_and(|ports|ports.iter().any(|p|
                        p.declaration.contract==declaration.contract &&
                        p.declaration.binding==(Binding::Sample{legacy_input,timing:FrameRead::Current}))) {
                    return Err(RegistryError::InvalidContract);
                }
            },
            Binding::Capture { value_output:legacy_id } | Binding::Sample { legacy_input:legacy_id, .. }=>{
                let port=legacy.iter().find(|p|p.id==legacy_id).ok_or(RegistryError::UnknownLegacyPort)?;
                let value_type=declaration.contract.buffer().payload.value_type();
                // A field2d fallback is a scalar callable, never a stored 3D field.
                if port.ty!=value_type && !(direction==Direction::Input && port.ty=="field2d" && value_type=="float"){
                    return Err(RegistryError::IncompatibleLegacyType);
                }
            },
        }
        let base = if direction==Direction::Output {Node::module_legacy_output_count(module)} else {legacy.len()};
        let registered = RegisteredPort {
            declaration,
            slot: reserved.unwrap_or_else(||base + existing.map_or(0,|ports|ports.iter().filter(|p|p.slot>=base).count())),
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
        let expected=match target.declaration.binding{
            Binding::Sample{timing,..}|Binding::ImageSource{timing}=>timing,
            Binding::VolumeSample{..}|Binding::MeshSample=>FrameRead::Current,
            _=>return Err(RegistryError::UnknownResourcePort),
        };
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
    /// Allows explicit previous-tick dependencies in bounded native graphs.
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
        let mut manifest = serde_json::json!({
            "buffers": buffers,
            "image": channels_json(&self.image_channels),
            "spatial": self.passes.iter().flat_map(|pass|pass.channels.iter()).chain(self.image_channels.iter())
                .flatten().all(|binding|binding.read.timing==FrameRead::Current),
        });
        if manifest["spatial"]==false {manifest["temporal"]=serde_json::json!(true);}
        let json=manifest.to_string();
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
const fn previous_sample(id:&'static str,legacy_input:&'static str,contract:ResourceContract)->PortDeclaration{
    PortDeclaration{id,contract,binding:Binding::Sample{legacy_input,timing:FrameRead::Previous}}
}
const fn scalar_sample(id:&'static str,legacy_input:&'static str)->PortDeclaration{
    PortDeclaration{id,contract:CONTRACT,binding:Binding::Sample{legacy_input,timing:FrameRead::Current}}
}
pub(super) const SCALAR_COMP_ID:&str="screenshaver.compositing.scalar_field_compositor";
const SCALAR_COMP_PORTS:&[PortDeclaration]=&[
    scalar_sample("scalar_a_buffer","field_a"),scalar_sample("scalar_b_buffer","field_b"),
    scalar_capture("field"),
    previous_sample("previous_scalar_a_buffer","field_a",CONTRACT),
    previous_sample("previous_scalar_b_buffer","field_b",CONTRACT),
];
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
    previous_sample("previous_source_buffer","source",CONTRACT),
    previous_sample("previous_guide_buffer","guide",CONTRACT),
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
pub(super) const HEIGHT_PORTS: &[PortDeclaration] = &[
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
const RGB_CONTRACT: BufferContract = BufferContract {payload:BufferPayload::LinearRgb,..PILOT_CONTRACT};
const DEPTH_CONTRACT: BufferContract = BufferContract {payload:BufferPayload::LinearDepth,..PILOT_CONTRACT};
const PACKED_CONTRACT: BufferContract = BufferContract {payload:BufferPayload::PackedSceneRgbDepth,..PILOT_CONTRACT};
const RGB: ResourceContract = ResourceContract::RenderBuffer2D(RGB_CONTRACT);
const DEPTH: ResourceContract = ResourceContract::RenderBuffer2D(DEPTH_CONTRACT);
const RGB_CAPTURE: PortDeclaration = PortDeclaration {id:"rgb_buffer",contract:RGB,binding:Binding::Capture{value_output:"color"}};
const fn depth_capture(output:&'static str)->PortDeclaration {
    PortDeclaration {id:"depth_buffer",contract:DEPTH,binding:Binding::Capture{value_output:output}}
}
const fn rgb_sample(id:&'static str,legacy_input:&'static str)->PortDeclaration {
    PortDeclaration {id,contract:RGB,binding:Binding::Sample{legacy_input,timing:FrameRead::Current}}
}
const STOP_DEPTH: PortDeclaration = PortDeclaration {id:"stop_depth_buffer",contract:DEPTH,binding:Binding::Sample{legacy_input:"stop_distance",timing:FrameRead::Current}};
const RGB_PRODUCERS:&[&str]=&[
    "screenshaver.fields.sequential_pigment_drop_field_2d",
    "screenshaver.geometry.modular_cardioid_web_2d",
    "screenshaver.geometry.spirographic_gear_curve_field_2d",
    "screenshaver.geometry.axially_modulated_oblique_lattice_field_3d",
    "screenshaver.dynamics.geodesic_surface_wave_field_3d",
];
const ENCLOSURE_ID:&str="screenshaver.lighting.procedural_enclosure_environment_3d";
const PLANE_ID:&str="screenshaver.lighting.directional_environment_plane_response_3d";
pub(super) const TONAL_ID:&str="screenshaver.artistic_rendition.tonal_crosshatching_stippling_2d";
// Batch 6 introduces two distinct planar semantics, not a generic vec2
// buffer or arbitrary float buffer. Offsets are in MakerUv spatial units;
// masks are authored coverage values, stored without display normalization.
const MASK:ResourceContract=ResourceContract::RenderBuffer2D(BufferContract{payload:BufferPayload::Mask,..PILOT_CONTRACT});
const OFFSET:ResourceContract=ResourceContract::RenderBuffer2D(BufferContract{payload:BufferPayload::Offset2D,..PILOT_CONTRACT});
const fn mask_capture(output:&'static str)->PortDeclaration{
    PortDeclaration{id:"mask_buffer",contract:MASK,binding:Binding::Capture{value_output:output}}
}
const fn mask_sample(id:&'static str,input:&'static str)->PortDeclaration{
    PortDeclaration{id,contract:MASK,binding:Binding::Sample{legacy_input:input,timing:FrameRead::Current}}
}
const OFFSET_CAPTURE:PortDeclaration=PortDeclaration{id:"offset_buffer",contract:OFFSET,binding:Binding::Capture{value_output:"displacement"}};
const OFFSET_PORTS:&[PortDeclaration]=&[OFFSET_CAPTURE];
const OFFSET_PRODUCERS:&[&str]=&[
    "screenshaver.coordinates.axially_modulated_coordinate_warp_2d",
    "screenshaver.coordinates.iterative_polar_feedback_warp_2d",
    "screenshaver.coordinates.iterative_vector_reflection_field_2d",
    "screenshaver.coordinates.marbling_tine_and_comb_warp_2d",
    "screenshaver.coordinates.product_harmonic_coordinate_warp_2d",
    "screenshaver.coordinates.vortex_street_advection_2d",
];
const CARDIOID_ID:&str="screenshaver.geometry.modular_cardioid_web_2d";
const HONEYCOMB_ID:&str="screenshaver.geometry.hyperbolic_honeycomb_field_3d";
const PINWHEEL_ID:&str="screenshaver.geometry.pinwheel_substitution_tiling_2d";
const CONSTANT_WIDTH_ID:&str="screenshaver.geometry.constant_width_curve_accumulation_2d";
const PONCELET_ID:&str="screenshaver.geometry.poncelet_billiard_accumulation_2d";
const HOPF_FIBERS_ID:&str="screenshaver.geometry.hopf_fibration_fiber_field_3d";
const SPIRO_ID:&str="screenshaver.geometry.spirographic_gear_curve_field_2d";
const BRANCH_ID:&str="screenshaver.geometry.branching_nested_contour_accumulation_2d";
const TANGENT_ID:&str="screenshaver.geometry.tangent_normal_envelope_accumulation_2d";
const SECTOR_ID:&str="screenshaver.geometry.animated_polygon_sector_mask";
pub(super) const RGB_VECTOR_ID:&str="screenshaver.coordinates.rgb_to_vector_transformation_2d";
pub(super) const VECTOR_DISPLACE_ID:&str="screenshaver.coordinates.vector_coordinate_displacement_2d";
pub(super) const MASK_BLEND_ID:&str="screenshaver.compositing.masked_color_blend";
pub(super) const MASK_EDGE_ID:&str="screenshaver.lighting.luminous_edge_extraction";
const RGB_VECTOR_PORTS:&[PortDeclaration]=&[rgb_sample("source_rgb_buffer","color"),OFFSET_CAPTURE,
    previous_sample("previous_source_rgb_buffer","color",RGB)];
const VECTOR_DISPLACE_PORTS:&[PortDeclaration]=&[PortDeclaration{id:"offset_buffer",contract:OFFSET,binding:Binding::Sample{legacy_input:"displacement",timing:FrameRead::Current}},IMAGE_SOURCE,warped_rgb_capture("warped_position"),PREVIOUS_IMAGE_SOURCE,
    previous_sample("previous_offset_buffer","displacement",OFFSET)];
const MASK_BLEND_PORTS:&[PortDeclaration]=&[
    rgb_sample("rgb_a_buffer","color_a"),rgb_sample("rgb_b_buffer","color_b"),
    mask_sample("mask_buffer","mask"),RGB_CAPTURE,
    previous_sample("previous_rgb_a_buffer","color_a",RGB),
    previous_sample("previous_rgb_b_buffer","color_b",RGB),
];
const COSINE_PALETTE_ID:&str="screenshaver.color.cosine_palette";
const COSINE_PALETTE_PORTS:&[PortDeclaration]=&[scalar_sample("scalar_buffer","value"),RGB_CAPTURE];
const MASK_EDGE_PORTS:&[PortDeclaration]=&[mask_sample("mask_buffer","mask"),mask_capture("edge")];
const TEXT_PORTS:&[PortDeclaration]=&[
    rgb_sample("surface_rgb_buffer","surface_color"),mask_sample("surface_mask_buffer","surface_mask"),
    RGB_CAPTURE,mask_capture("mask")
];
const CARDIOID_PORTS:&[PortDeclaration]=&[RGB_CAPTURE,mask_capture("line_mask")];
const SPIRO_PORTS:&[PortDeclaration]=&[RGB_CAPTURE,mask_capture("mask")];
const CURVE_VIEW_PORTS:&[PortDeclaration]=&[RGB_CAPTURE,mask_capture("coverage_mask")];
const CRYSTAL_VIEW_PORTS:&[PortDeclaration]=&[rgb_capture("view_color"),mask_capture("coverage_mask")];
const VIVIANI_VIEW_PORTS:&[PortDeclaration]=&[super::curves3d::OUT,RGB_CAPTURE,mask_capture("coverage_mask")];
const BRIDGE_VIEW_PORTS:&[PortDeclaration]=&[super::curves3d::IN,super::curves3d::OUT,RGB_CAPTURE,mask_capture("coverage_mask")];
const STITCH_VIEW_PORTS:&[PortDeclaration]=&[super::curves3d::RAILS[0],super::curves3d::RAILS[1],RGB_CAPTURE,mask_capture("coverage_mask")];
const JITTERBUG_PORTS:&[PortDeclaration]=&[super::meshes::OUT,RGB_CAPTURE,mask_capture("mask")];
const WAVE_RETROFIT_PORTS:&[PortDeclaration]=&[HEIGHT_PORTS[0],super::meshes::OUT,RGB_CAPTURE,mask_capture("mask")];
const CONTOUR_MASK_PORTS:&[PortDeclaration]=&[mask_capture("line_mask")];
const SECTOR_MASK_PORTS:&[PortDeclaration]=&[mask_capture("mask")];
// Batch 7: signed derivatives of a scalar surface in planar position
// units and +Z-facing surface normals, both captured in the centered MakerUv
// image. No conversion between gradients, offsets, RGB or world-space normals.
const GRADIENT:ResourceContract=ResourceContract::RenderBuffer2D(BufferContract{payload:BufferPayload::SurfaceGradient2D,..PILOT_CONTRACT});
const NORMAL:ResourceContract=ResourceContract::RenderBuffer2D(BufferContract{payload:BufferPayload::SignedNormal3D,..PILOT_CONTRACT});
const fn gradient_capture(output:&'static str)->PortDeclaration{
    PortDeclaration{id:"gradient_buffer",contract:GRADIENT,binding:Binding::Capture{value_output:output}}
}
const fn normal_capture(output:&'static str)->PortDeclaration{
    PortDeclaration{id:"normal_buffer",contract:NORMAL,binding:Binding::Capture{value_output:output}}
}
const fn normal_sample(input:&'static str)->PortDeclaration{
    PortDeclaration{id:"normal_buffer",contract:NORMAL,binding:Binding::Sample{legacy_input:input,timing:FrameRead::Current}}
}
const fn rgb_capture(output:&'static str)->PortDeclaration{
    PortDeclaration{id:"rgb_buffer",contract:RGB,binding:Binding::Capture{value_output:output}}
}
pub(super) const OPTICAL_GRADIENT_ID:&str="screenshaver.fields.surface_gradient_optical_response_2d";
const METABALL_ID:&str="screenshaver.fields.animated_metaball_field_2d";
const RADIAL_GRADIENT_ID:&str="screenshaver.fields.radial_wave_interference_field_2d";
const HEIGHT_NORMAL_PORTS:&[PortDeclaration]=&[HEIGHT_INPUTS[0],gradient_capture("gradient"),normal_capture("normal")];
const CAPILLARY_PORTS:&[PortDeclaration]=&[HEIGHT_PORTS[0],gradient_capture("gradient")];
const METABALL_PORTS:&[PortDeclaration]=&[gradient_capture("gradient"),normal_capture("normal")];
const RADIAL_GRADIENT_PORTS:&[PortDeclaration]=&[gradient_capture("wave_gradient")];
const OPTICAL_GRADIENT_PORTS:&[PortDeclaration]=&[
    PortDeclaration{id:"gradient_buffer",contract:GRADIENT,binding:Binding::Sample{legacy_input:"surface_gradient",timing:FrameRead::Current}},
    OFFSET_CAPTURE,normal_capture("surface_normal"),mask_capture("highlight_mask"),IMAGE_SOURCE,warped_rgb_capture("displaced_coordinates")
];
const DIRECTIONAL_ID:&str="screenshaver.lighting.directional_light";
const DIRECTIONAL_ID_PORTS:&[PortDeclaration]=&[normal_sample("normal"),rgb_sample("source_rgb_buffer","albedo"),rgb_capture("color")];
const FRESNEL_ID:&str="screenshaver.lighting.fresnel_rim";
const FRESNEL_ID_PORTS:&[PortDeclaration]=&[normal_sample("normal"),rgb_sample("source_rgb_buffer","base"),rgb_capture("color")];
const FILM_ID:&str="screenshaver.lighting.thin_film_interference_rgb_response";
const FILM_ID_PORTS:&[PortDeclaration]=&[normal_sample("surface_normal"),rgb_sample("source_rgb_buffer","base_color"),rgb_capture("modulated_color")];
const SPECTRAL_ID:&str="screenshaver.optics.spectral_thin_film_interference_response";
const SPECTRAL_ID_PORTS:&[PortDeclaration]=&[normal_sample("normal"),rgb_capture("color")];
const HARMONIC_LIGHT_ID:&str="screenshaver.lighting.spherical_harmonic_environment_lighting";
const HARMONIC_LIGHT_ID_PORTS:&[PortDeclaration]=&[normal_sample("surface_normal"),rgb_capture("color")];
// Batch 8: current-frame image resampling. Source is a dedicated image
// input, not an alternative to any legacy coordinate/vector input.
// The output captures the source RGB evaluated at the authored transformed
// planar coordinates. No synthetic ordinary value or callable slot moves.
const IMAGE_SOURCE:PortDeclaration=PortDeclaration{id:"source_rgb_buffer",contract:RGB,binding:Binding::ImageSource{timing:FrameRead::Current}};
const fn warped_rgb_capture(coordinate_output:&'static str)->PortDeclaration{
    PortDeclaration{id:"warped_rgb_buffer",contract:RGB,binding:Binding::WarpedRgb{coordinate_output}}
}
const OUTPUT_ID:&str="screenshaver.output.color";
const OUTPUT_RGB:PortDeclaration=rgb_sample("rgb_buffer","color");
const WARP_SOURCE_PORT:&str="source_rgb_buffer";
const PREVIOUS_SOURCE_PORT:&str="previous_rgb_buffer";
const PREVIOUS_IMAGE_SOURCE:PortDeclaration=PortDeclaration{id:PREVIOUS_SOURCE_PORT,contract:RGB,binding:Binding::ImageSource{timing:FrameRead::Previous}};
const WARP_OUTPUT_PORT:&str="warped_rgb_buffer";
const IMAGE_WARP_PORTS:&[(&str,&[PortDeclaration])]=&[
    ("screenshaver.coordinates.axially_modulated_coordinate_warp_2d",&[OFFSET_CAPTURE,IMAGE_SOURCE,warped_rgb_capture("warped")]),
    ("screenshaver.coordinates.iterative_polar_feedback_warp_2d",&[OFFSET_CAPTURE,IMAGE_SOURCE,warped_rgb_capture("warped_coordinates")]),
    ("screenshaver.coordinates.iterative_vector_reflection_field_2d",&[OFFSET_CAPTURE,IMAGE_SOURCE,warped_rgb_capture("final_coordinates")]),
    ("screenshaver.coordinates.marbling_tine_and_comb_warp_2d",&[OFFSET_CAPTURE,IMAGE_SOURCE,warped_rgb_capture("warped")]),
    ("screenshaver.coordinates.product_harmonic_coordinate_warp_2d",&[OFFSET_CAPTURE,IMAGE_SOURCE,warped_rgb_capture("warped_position"),PREVIOUS_IMAGE_SOURCE]),
    ("screenshaver.coordinates.vortex_street_advection_2d",&[OFFSET_CAPTURE,IMAGE_SOURCE,warped_rgb_capture("advected_coordinates"),PREVIOUS_IMAGE_SOURCE]),
    ("screenshaver.coordinates.radially_modulated_angular_warp_2d",&[IMAGE_SOURCE,warped_rgb_capture("warped_position")]),
    ("screenshaver.coordinates.radial_vortex_warp",&[IMAGE_SOURCE,warped_rgb_capture("warped"),PREVIOUS_IMAGE_SOURCE]),
    ("screenshaver.coordinates.cross_axis_sine_warp",&[IMAGE_SOURCE,warped_rgb_capture("position"),PREVIOUS_IMAGE_SOURCE]),
    ("screenshaver.coordinates.radially_modulated_affine_warp_2d",&[IMAGE_SOURCE,warped_rgb_capture("warped_coordinates")]),
];
const B8_RGB_PRODUCERS:&[&str]=&[
    "screenshaver.color.procedural_sine_rgb",
    "screenshaver.dynamics.cymatic_resonance_mandala_2d",
    "screenshaver.patterns.moire_grating_accumulation_2d",
    "screenshaver.patterns.mosaic_tiling_field_2d",
];
const PACKED_PORT:&str="packed_scene_capture"; // never serialized as a graph port

/// All pair members share the same normalized-ray evaluation. The hit flag
/// is necessary: a miss may return zero, not a positive ray distance.
fn scene_pair(id:&str)->Option<(&'static str,&'static str,&'static str,&'static str)>{
    match id {
        super::MULTI_SURFACE_ID=>Some(("first_distance","hit","ray_origin","ray_direction")),
        ENCLOSURE_ID=>Some(("distance","hit","origin","direction")),
        PLANE_ID=>Some(("distance","valid","origin","direction")),
        _=>None,
    }
}
const GRID_PORTS:&[PortDeclaration]=&[HEIGHT_INPUTS[0],RGB_CAPTURE];
const HEIGHT_RGB_PORTS:&[PortDeclaration]=&[HEIGHT_PORTS[0],RGB_CAPTURE,normal_capture("normal")];
const MULTI_SURFACE_PORTS:&[PortDeclaration]=&[RGB_CAPTURE,depth_capture("first_distance")];
const ENV_PAIR_PORTS:&[PortDeclaration]=&[RGB_CAPTURE,depth_capture("distance")];
const DEFOCUS_PORTS:&[PortDeclaration]=&[rgb_sample("rgb_buffer","color"),PortDeclaration{id:"depth_buffer",contract:DEPTH,binding:Binding::Sample{legacy_input:"depth",timing:FrameRead::Current}}];
const FIBER_PORTS:&[PortDeclaration]=&[rgb_sample("tip_buffer","tip_shape"),RGB_CAPTURE,mask_capture("mask")];
const TONAL_PORTS:&[PortDeclaration]=&[rgb_sample("source_rgb_buffer","source"),RGB_CAPTURE,mask_capture("ink")];
const CHROMATIC_VOLUME_PORTS:&[PortDeclaration]=&[rgb_sample("background_buffer","background"),STOP_DEPTH,RGB_CAPTURE,super::volumes::INPUT];
const LOCAL_VOLUME_PORTS:&[PortDeclaration]=&[STOP_DEPTH,RGB_CAPTURE,super::volumes::INPUT];
fn pilot_declarations(m:&Module)->&'static [PortDeclaration] {
    if m.trust != Trust::Official { return &[]; }
    if matches!(m.id.as_str(),super::meshes::JITTERBUG|super::meshes::KLEIN|super::meshes::CATENOID|super::meshes::ROLLER|super::meshes::ARCHIM|super::meshes::COSTA|super::meshes::DUPIN|super::meshes::TORUS_KNOT|super::meshes::DINI|super::meshes::PROJECTIVE|super::meshes::BOY|super::meshes::MORIN|super::meshes::PRISM){return JITTERBUG_PORTS}
    if m.id==super::meshes::WAVE{return WAVE_RETROFIT_PORTS}
    if matches!(m.id.as_str(),super::meshes::ENNEPER|super::meshes::PETAL|super::meshes::RULED|super::meshes::MOBIUS){return JITTERBUG_PORTS}
    let mesh=super::meshes::declarations(m);
    if !mesh.is_empty(){return mesh}
    let volume=super::volumes::declarations(m);
    if !volume.is_empty(){return volume}
    let particles3=super::particles3d::declarations(m);
    if !particles3.is_empty(){return particles3}
    let material=super::materials::declarations(m);
    if !material.is_empty(){return material}
    let curve=super::curves::declarations(m);
    if !curve.is_empty(){return curve}
    if m.id==super::curves3d::STITCH{return STITCH_VIEW_PORTS}
    if m.id==super::curves3d::BRIDGE{return BRIDGE_VIEW_PORTS}
    if m.id==super::curves3d::VIVIANI{return VIVIANI_VIEW_PORTS}
    if m.id=="screenshaver.geometry.faceted_crystal_cluster_field_3d"{return CRYSTAL_VIEW_PORTS}
    if matches!(m.id.as_str(),"screenshaver.fields.chaotic_trajectory_proximity_field_3d"|"screenshaver.geometry.deforming_hilbert_curve_3d"|"screenshaver.geometry.fullerene_cage_field_3d"|"screenshaver.fields.generalized_spatial_braid_field_3d"|"screenshaver.geometry.polyhedral_edge_network_field_3d"|"screenshaver.geometry.projected_curve_stitching_field_4d"|"screenshaver.geometry.recursive_botanical_branch_field_3d"|"screenshaver.geometry.regular_polytope_spatial_projection_field_3d"|"screenshaver.geometry.spherical_geodesic_web_accumulation_3d"|"screenshaver.geometry.spherical_loxodrome_field_3d"|"screenshaver.fields.villarceau_circle_field_3d"|"screenshaver.geometry.animated_pleat_field_3d"|"screenshaver.geometry.axial_harmonic_tube_field_3d"|"screenshaver.geometry.capped_lobed_extrusion_sdf_3d"|"screenshaver.geometry.generalized_annular_cross_section_field_3d"|"screenshaver.geometry.superquadric_surface_field_3d"|"screenshaver.geometry.implicit_pleat_surface_3d"|"screenshaver.geometry.depth_coupled_harmonic_surface_field_3d"|"screenshaver.geometry.gyroid_surface_field_3d"|"screenshaver.geometry.triply_periodic_surface_field_3d"|"screenshaver.geometry.algebraic_implicit_surface_field_3d"|"screenshaver.geometry.radiolarian_shell_3d"|"screenshaver.geometry.soap_bubble_cluster_field_3d"|"screenshaver.geometry.superformula_surface_field_3d"|"screenshaver.geometry.finite_cube_cluster_field"|"screenshaver.geometry.beveled_polygon_stack_field_3d"|"screenshaver.geometry.radial_tapered_primitive_array_field_3d"|"screenshaver.geometry.dislocated_polygon_stack_field_3d"|"screenshaver.geometry.dislocated_nested_polyhedral_cage_field_3d"|"screenshaver.geometry.dislocated_nested_shell_field_3d"|"screenshaver.geometry.pursuit_polygon_stack_3d"|"screenshaver.geometry.hierarchical_voxel_subdivision_field_3d"|"screenshaver.geometry.adaptive_sdf_voxelization_field_3d"|"screenshaver.geometry.indexed_spatial_ring_field_3d"){return CURVE_VIEW_PORTS}
    let curve3=super::curves3d::declarations(m);
    if !curve3.is_empty(){return curve3}
    let particles=super::particles2d::declarations(m);
    if !particles.is_empty(){return particles}
    let ports: &'static [PortDeclaration]=match m.id.as_str() {
        FBM_ID=>FBM_PORTS, FLOW_ID=>FLOW_PORTS, FILTER_ID=>FILTER_PORTS,
        SCALAR_COMP_ID=>SCALAR_COMP_PORTS,COSINE_PALETTE_ID=>COSINE_PALETTE_PORTS,
        HEIGHT_NORMAL_ID=>HEIGHT_NORMAL_PORTS,
        "screenshaver.fields.capillary_gravity_wave_field_2d"=>CAPILLARY_PORTS,
        OPTICAL_GRADIENT_ID=>OPTICAL_GRADIENT_PORTS,
        METABALL_ID=>METABALL_PORTS,
        RADIAL_GRADIENT_ID=>RADIAL_GRADIENT_PORTS,
        DIRECTIONAL_ID=>DIRECTIONAL_ID_PORTS,
        FRESNEL_ID=>FRESNEL_ID_PORTS,
        FILM_ID=>FILM_ID_PORTS,
        SPECTRAL_ID=>SPECTRAL_ID_PORTS,
        HARMONIC_LIGHT_ID=>HARMONIC_LIGHT_ID_PORTS,
        GRID_ID=>GRID_PORTS,
        "screenshaver.procedural_textures.condensation_rivulet_lens_field_2d"|
        "screenshaver.procedural_textures.woven_yarn_fiber_relief_field_2d"=>HEIGHT_RGB_PORTS,
        super::MULTI_SURFACE_ID=>MULTI_SURFACE_PORTS,
        ENCLOSURE_ID|PLANE_ID=>ENV_PAIR_PORTS,
        super::DEFOCUS_ID=>DEFOCUS_PORTS,
        super::FIBER_OPTIC_ID=>FIBER_PORTS,
        TONAL_ID=>TONAL_PORTS,
        super::CHROMATIC_VOLUME_ID=>CHROMATIC_VOLUME_PORTS,
        super::LOCAL_VOLUME_ID=>LOCAL_VOLUME_PORTS,
        CARDIOID_ID=>CARDIOID_PORTS,
        SPIRO_ID|PONCELET_ID|HOPF_FIBERS_ID|CONSTANT_WIDTH_ID|PINWHEEL_ID|HONEYCOMB_ID=>SPIRO_PORTS,
        BRANCH_ID|TANGENT_ID=>CONTOUR_MASK_PORTS,
        SECTOR_ID=>SECTOR_MASK_PORTS,
        OUTPUT_ID=>&[OUTPUT_RGB],
        RGB_VECTOR_ID=>RGB_VECTOR_PORTS,
        VECTOR_DISPLACE_ID=>VECTOR_DISPLACE_PORTS,
        MASK_BLEND_ID=>MASK_BLEND_PORTS,
        MASK_EDGE_ID=>MASK_EDGE_PORTS,
        super::text_block::ID=>TEXT_PORTS,
        id=> {
            if let Some((_,ports))=IMAGE_WARP_PORTS.iter().find(|(name,_)|*name==id) { ports }
            else if B8_RGB_PRODUCERS.contains(&id) { &[RGB_CAPTURE] }
            else if RGB_PRODUCERS.contains(&id) { &[RGB_CAPTURE] }
            else if HEIGHT_PRODUCERS.contains(&id) { HEIGHT_PORTS }
            else { SCALAR_PRODUCERS.iter().find(|(name,_)|*name==id).map_or(&[] as &[PortDeclaration],|(_,ports)|*ports) }
        }
    };
    if !ports.is_empty() && ((super::is_multipass_module(&m.id) && m.id!=super::DEFOCUS_ID) || m.helpers.contains("iChannel")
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
        for id in [FBM_ID,FLOW_ID,FILTER_ID,HEIGHT_NORMAL_ID,GRID_ID,SCALAR_COMP_ID,COSINE_PALETTE_ID].into_iter()
            .chain(SCALAR_PRODUCERS.iter().map(|(id,_)|*id))
            .chain(HEIGHT_PRODUCERS.iter().copied())
            .chain(RGB_PRODUCERS.iter().copied())
            .chain(IMAGE_WARP_PORTS.iter().map(|(id,_)|*id))
            .chain(B8_RGB_PRODUCERS.iter().copied())
            .chain(super::materials::MODULES)
            .chain(super::curves::MODULES)
            .chain(super::curves3d::MODULES)
            .chain(["screenshaver.fields.chaotic_trajectory_proximity_field_3d","screenshaver.geometry.deforming_hilbert_curve_3d","screenshaver.geometry.fullerene_cage_field_3d","screenshaver.fields.generalized_spatial_braid_field_3d","screenshaver.geometry.polyhedral_edge_network_field_3d","screenshaver.geometry.projected_curve_stitching_field_4d","screenshaver.geometry.recursive_botanical_branch_field_3d","screenshaver.geometry.regular_polytope_spatial_projection_field_3d","screenshaver.geometry.spherical_geodesic_web_accumulation_3d","screenshaver.geometry.spherical_loxodrome_field_3d","screenshaver.fields.villarceau_circle_field_3d","screenshaver.geometry.animated_pleat_field_3d","screenshaver.geometry.axial_harmonic_tube_field_3d","screenshaver.geometry.capped_lobed_extrusion_sdf_3d","screenshaver.geometry.generalized_annular_cross_section_field_3d","screenshaver.geometry.superquadric_surface_field_3d","screenshaver.geometry.implicit_pleat_surface_3d","screenshaver.geometry.depth_coupled_harmonic_surface_field_3d","screenshaver.geometry.gyroid_surface_field_3d","screenshaver.geometry.triply_periodic_surface_field_3d","screenshaver.geometry.algebraic_implicit_surface_field_3d","screenshaver.geometry.radiolarian_shell_3d","screenshaver.geometry.soap_bubble_cluster_field_3d","screenshaver.geometry.superformula_surface_field_3d","screenshaver.geometry.finite_cube_cluster_field","screenshaver.geometry.beveled_polygon_stack_field_3d","screenshaver.geometry.faceted_crystal_cluster_field_3d","screenshaver.geometry.radial_tapered_primitive_array_field_3d","screenshaver.geometry.dislocated_polygon_stack_field_3d","screenshaver.geometry.dislocated_nested_polyhedral_cage_field_3d","screenshaver.geometry.dislocated_nested_shell_field_3d","screenshaver.geometry.pursuit_polygon_stack_3d","screenshaver.geometry.hierarchical_voxel_subdivision_field_3d","screenshaver.geometry.adaptive_sdf_voxelization_field_3d","screenshaver.geometry.indexed_spatial_ring_field_3d"])
            .chain(super::particles2d::MODULES)
            .chain(super::particles3d::MODULES)
            .chain(super::volumes::MODULES)
            .chain(super::meshes::MODULES)
            .chain([OUTPUT_ID,PONCELET_ID,HOPF_FIBERS_ID,CONSTANT_WIDTH_ID,PINWHEEL_ID,HONEYCOMB_ID])
            .chain([OPTICAL_GRADIENT_ID,METABALL_ID,RADIAL_GRADIENT_ID,DIRECTIONAL_ID,FRESNEL_ID,FILM_ID,SPECTRAL_ID,HARMONIC_LIGHT_ID])
            .chain([BRANCH_ID,TANGENT_ID,SECTOR_ID,RGB_VECTOR_ID,VECTOR_DISPLACE_ID,MASK_BLEND_ID,MASK_EDGE_ID,super::text_block::ID])
            .chain([super::MULTI_SURFACE_ID,ENCLOSURE_ID,PLANE_ID,super::DEFOCUS_ID,super::FIBER_OPTIC_ID,TONAL_ID,super::CHROMATIC_VOLUME_ID,super::LOCAL_VOLUME_ID]) {
            let Some(m)=crate::maker_library::get().module(id) else {continue};
            for &declaration in pilot_declarations(m) {
                registry.register(m,declaration).expect("audited resource port declaration");
            }
        }
        registry
    })
}
pub(crate) fn port_count(m:&Module,direction:Direction)->usize {
    pilot_declarations(m).iter().filter(|p|p.binding.direction()==direction && !(direction==Direction::Output && crate::maker_module::reserved_resource_slot(&m.id,p.id,p.contract.type_identifier()).is_some_and(|slot|m.outputs.get(slot).is_some_and(|o|o.id==p.id&&o.ty==p.contract.type_identifier())))).count()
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
        "particles_in2d"|"particles_out2d"=>"Particle Stream 2D",
        "density_volume3d"=>"Density Volume 3D",
        "indexed_mesh3d"=>"Mesh 3D",
        "particles_in3d"|"particles_out3d"=>"Particle Stream 3D",
        "curve_stream2d"=>"Curve Stream 2D",
        "curve_a2d"=>"Curve Rail A 2D",
        "curve_b2d"=>"Curve Rail B 2D",
        "curve_stream3d"=>"Curve Stream 3D",
        "curve_path3d"=>"Curve Path 3D",
        "curve_a3d"=>"Curve Rail A 3D",
        "curve_b3d"=>"Curve Rail B 3D",
        "material3d"=>"Material 3D",
        "material_a3d"=>"Material A 3D",
        "material_b3d"=>"Material B 3D",
        "scalar_buffer"=>"Scalar Buffer",
        "source_buffer"=>"Source Buffer",
        "guide_buffer"=>"Guide Buffer",
        "filtered_buffer"=>"Filtered Buffer",
        "height_buffer"=>"Height Buffer",
        "rgb_buffer"=>"RGB Buffer",
        "depth_buffer"=>"Linear Depth Buffer",
        "tip_buffer"=>"Tip RGB Buffer",
        "source_rgb_buffer"=>"Source RGB Buffer",
        "previous_rgb_buffer"=>"Previous RGB Buffer",
        "scalar_a_buffer"=>"Scalar A Buffer",
        "scalar_b_buffer"=>"Scalar B Buffer",
        "previous_scalar_a_buffer"=>"Previous Scalar A Buffer",
        "previous_scalar_b_buffer"=>"Previous Scalar B Buffer",
        "previous_source_buffer"=>"Previous Source Buffer",
        "previous_guide_buffer"=>"Previous Guide Buffer",
        "previous_rgb_a_buffer"=>"Previous RGB A Buffer",
        "previous_rgb_b_buffer"=>"Previous RGB B Buffer",
        "previous_source_rgb_buffer"=>"Previous Source RGB Buffer",
        "previous_offset_buffer"=>"Previous Offset Buffer",
        "warped_rgb_buffer"=>"Warped RGB Buffer",
        "background_buffer"=>"Background RGB Buffer",
        "stop_depth_buffer"=>"Stop Depth Buffer",
        "offset_buffer"=>"Offset Buffer",
        "gradient_buffer"=>"Gradient Buffer",
        "normal_buffer"=>"Normal Buffer",
        "mask_buffer"=>"Mask Buffer",
        "rgb_a_buffer"=>"RGB A Buffer",
        "rgb_b_buffer"=>"RGB B Buffer",
        "surface_rgb_buffer"=>"Surface RGB Buffer",
        "surface_mask_buffer"=>"Surface Mask Buffer",
        _=>id,
    };
    crate::maker_module::Port{id:id.into(),name:name.into(),ty:port.declaration.contract.type_identifier().into(),default:String::new(),semantic_role:String::new()}
}
pub(crate) fn legacy_input_for(m:&Module,slot:usize)->Option<usize>{
    let Binding::Sample{legacy_input,..}=port_at(m,Direction::Input,slot)?.declaration.binding else{return None};
    m.inputs.iter().position(|p|p.id==legacy_input)
}
/// Slots for the current and previous resource alternatives to a legacy
/// input. Index order is timing, not port order; older port IDs never move.
fn resource_input_slots(m:&Module,legacy:usize)->[Option<usize>;2]{
    let Some(input)=m.inputs.get(legacy) else{return [None;2]};
    let mut slots=[None;2];
    for decl in pilot_declarations(m){
        if let Binding::Sample{legacy_input,timing}=decl.binding{
            if legacy_input==input.id.as_str(){
                slots[usize::from(timing==FrameRead::Previous)]=port_id(m,Direction::Input,decl.id).map(|r|r.slot);
            }
        }
    }
    slots
}
/// Spatial enumeration deliberately uses only the current counterpart.
pub(crate) fn resource_input_for(m:&Module,legacy:usize)->Option<usize>{
    resource_input_slots(m,legacy)[0]
}
/// Return all mutually exclusive slots. A spatial curve can replace up to
/// four ordinary controls; preserve the legacy two-slot alternatives.
pub(crate) fn alternative_inputs(m:&Module,slot:usize)->[Option<usize>;6]{
    if let Some(others)=super::meshes::alternative_inputs(m,slot){return others}
    if let Some(others)=super::volumes::alternative_inputs(m,slot){return others}
    if let Some(others)=super::particles3d::alternative_inputs(m,slot){return others}
    if let Some([a,b,c,d])=super::particles2d::alternative_inputs(m,slot){return [a,b,c,d,None,None]}
    if let Some([a,b,c,d])=super::curves3d::alternative_inputs(m,slot){return [a,b,c,d,None,None]}
    if let Some(other)=super::materials::alternative_input(m,slot){return [Some(other),None,None,None,None,None]}
    if let Some([a,b])=super::curves::alternative_inputs(m,slot){return [a,b,None,None,None,None]}
    if slot<m.inputs.len(){let [a,b]=resource_input_slots(m,slot);return [a,b,None,None,None,None]}
    if image_source_slot(m)==Some(slot){return [previous_source_slot(m),None,None,None,None,None]}
    if previous_source_slot(m)==Some(slot){return [image_source_slot(m),None,None,None,None,None]}
    if let Some(legacy)=legacy_input_for(m,slot){
        let slots=resource_input_slots(m,legacy);
        return [Some(legacy),slots.into_iter().flatten().find(|&s|s!=slot),None,None,None,None]
    }
    [None;6]
}
#[cfg(test)]
fn paired_input(m:&Module,slot:usize)->Option<usize>{
    alternative_inputs(m,slot).into_iter().flatten().next()
}
/// Resolve the actually connected alternative, not just the current slot.
/// Graph validation prohibits any simultaneous alternatives.
pub(crate) fn buffered_input(graph:&crate::maker_graph::Graph,id:NodeId,legacy:usize)->Option<crate::maker_graph::Connection>{
    let node=graph.node(id)?;
    resource_input_slots(node.definition(),legacy).into_iter().flatten()
        .find_map(|slot|graph.input_connection(id,slot))
}
/// A dedicated source is not paired with an existing ordinary input.
pub(crate) fn image_source_slot(m:&Module)->Option<usize>{
    let p=port_id(m,Direction::Input,WARP_SOURCE_PORT)?;
    matches!(p.declaration.binding,Binding::ImageSource{..}).then_some(p.slot)
}
fn previous_source_slot(m:&Module)->Option<usize>{
    let p=port_id(m,Direction::Input,PREVIOUS_SOURCE_PORT)?;
    matches!(p.declaration.binding,Binding::ImageSource{timing:FrameRead::Previous}).then_some(p.slot)
}
fn is_image_source(m:&Module,slot:usize)->bool{
    image_source_slot(m)==Some(slot)||previous_source_slot(m)==Some(slot)
}
fn image_source_wire(graph:&crate::maker_graph::Graph,id:NodeId)->Option<crate::maker_graph::Connection>{
    let m=graph.node(id)?.resolved_definition()?;
    image_source_slot(m).and_then(|s|graph.input_connection(id,s))
        .or_else(||previous_source_slot(m).and_then(|s|graph.input_connection(id,s)))
}
pub(crate) fn image_source_connected(graph:&crate::maker_graph::Graph,id:NodeId)->bool{
    image_source_wire(graph,id).is_some()
}
/// Only a registered previous-frame resource input is a delay boundary.
/// Never infer timing from wire order, graph direction or a saved label.
pub(crate) fn is_previous_edge(graph:&crate::maker_graph::Graph,c:&crate::maker_graph::Connection)->bool{
    graph.node(c.to).and_then(Node::resolved_definition)
        .and_then(|m|if c.to_port<m.inputs.len(){None}else{port_at(m,Direction::Input,c.to_port)})
        .is_some_and(|p|matches!(p.declaration.binding,Binding::ImageSource{timing:FrameRead::Previous}|Binding::Sample{timing:FrameRead::Previous,..}))
        && connection_read(graph,*c).is_ok()
}
/// A connected dedicated source is meaningful only when its warped result
/// is used. Reject incomplete reachable paths rather than silently blacking
/// out or allocating an unused capture. Ordinary disconnected ports remain
/// optional, including when using the module's old coordinate outputs.
pub(crate) fn validate_image_source_use(graph:&crate::maker_graph::Graph,reachable:&std::collections::HashSet<NodeId>)->Result<(),String>{
    if !has_resource_edges(graph){return Ok(())}
    for n in graph.nodes.iter().filter(|n|reachable.contains(&n.id)){
        let Some(_)=image_source_slot(n.definition()) else{continue};
        let output=port_id(n.definition(),Direction::Output,WARP_OUTPUT_PORT)
            .ok_or_else(||diagnostic("maker.resource.plan"))?;
        let source=image_source_connected(graph,n.id);
        let used=graph.connections.iter().any(|c|c.from==n.id&&c.from_port==output.slot&&reachable.contains(&c.to));
        if used && !source{return Err(diagnostic("maker.resource.warp_source_required"))}
        if source && !used{return Err(diagnostic("maker.resource.warp_output_required"))}
    }
    Ok(())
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
    let timing=match input.declaration.binding{
        Binding::ImageSource{timing}|Binding::Sample{timing,..}=>timing,
        Binding::VolumeSample{..}|Binding::MeshSample=>FrameRead::Current,
        _=>return Err(RegistryError::UnknownResourcePort),
    };
    let mut read=active_registry().read_for_wire(&source.id,producer,&target.id,input.declaration.id,timing)?;
    // Validate the logical contracts first. Deduplicate only the audited
    // paired producer's two logical outputs, not arbitrary RGB/depth nodes.
    if scene_pair(&source.id).is_some() && matches!(output.declaration.id,"rgb_buffer"|"depth_buffer"){
        read.key.producer.port=PACKED_PORT;
        read.expected=PACKED_CONTRACT;
    }
    Ok(read)
}
pub(crate) fn is_resource_edge(graph:&crate::maker_graph::Graph,c:&crate::maker_graph::Connection)->bool{
    graph.node(c.to).and_then(Node::resolved_definition).is_some_and(|m|{
        c.to_port>=m.inputs.len() && port_at(m,Direction::Input,c.to_port).is_some_and(|p|matches!(p.declaration.contract,ResourceContract::RenderBuffer2D(_)|ResourceContract::Volume3D|ResourceContract::Mesh3D))
    })
}
pub(crate) fn temporal_active(graph:&crate::maker_graph::Graph)->bool{
    // Most graphs contain no previous ports, so only calculate reachability
    // after finding an actual valid delayed connection.
    if !graph.connections.iter().any(|c|is_previous_edge(graph,c)){return false}
    let reachable=graph.output_reachable_ids();
    graph.connections.iter().any(|c|reachable.contains(&c.to)&&is_previous_edge(graph,c))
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
    pub(super) capture:Option<CaptureOutput>,
}
#[derive(Clone,Copy)]
pub(super) enum CaptureOutput {
    Value{node:NodeId,port:usize,payload:BufferPayload},
    WarpedRgb{node:NodeId,coordinate:usize},
    VolumeDensity{node:NodeId,port:usize},
    IndexedMesh{node:NodeId},
    ScenePair{node:NodeId,color:usize,depth:usize,hit:usize},
}
pub(super) fn value_sampler_name(id:NodeId,legacy:usize)->String{
    format!("maker_buffer_value_{id}_{legacy}")
}
/// Only audited value samplers get GLSL helpers. Vector displacement uses
/// its explicitly supplied planar Position; text surface samples local XY.
pub(super) fn planar_position_sampler(module:&str)->bool{
    matches!(module,VECTOR_DISPLACE_ID|OPTICAL_GRADIENT_ID)
}
pub(super) fn value_buffer_consumer(module:&str)->bool{
    matches!(module,OUTPUT_ID|TONAL_ID|super::CHROMATIC_VOLUME_ID|super::LOCAL_VOLUME_ID|
        RGB_VECTOR_ID|VECTOR_DISPLACE_ID|MASK_BLEND_ID|MASK_EDGE_ID|super::text_block::ID|OPTICAL_GRADIENT_ID|DIRECTIONAL_ID|FRESNEL_ID|FILM_ID|SPECTRAL_ID|HARMONIC_LIGHT_ID|
        SCALAR_COMP_ID|COSINE_PALETTE_ID)
}
/// These consumers sample the actual scene pixel, not a free world-space callable.
pub(super) fn scene_sample_only(graph:&crate::maker_graph::Graph,id:NodeId)->bool{
    if super::volumes::input_wire(graph,id).is_some()||graph.node(id).is_some_and(|n|n.module_id==super::meshes::RASTER){return true}
    graph.node(id).is_some_and(|n|matches!(n.module_id.as_str(),TONAL_ID|super::CHROMATIC_VOLUME_ID|super::LOCAL_VOLUME_ID|RGB_VECTOR_ID|MASK_BLEND_ID|MASK_EDGE_ID|DIRECTIONAL_ID|FRESNEL_ID|FILM_ID|SPECTRAL_ID|HARMONIC_LIGHT_ID|SCALAR_COMP_ID|COSINE_PALETTE_ID)
        && n.definition().inputs.iter().enumerate().any(|(i,_)|buffered_input(graph,id,i).is_some()))
}
impl ResourceStage {
    pub(super) fn mesh_channel(&self,graph:&crate::maker_graph::Graph,id:NodeId)->Result<Option<usize>,String>{
        let Some(c)=super::meshes::input_wire(graph,id) else{return Ok(None)};
        let read=connection_read(graph,c).map_err(|_|diagnostic("maker.resource.incompatible"))?;
        Ok(Some(NativePassPlan::channel_for(&self.channels,read.key).ok_or_else(||diagnostic("maker.resource.plan"))?))
    }
    pub(super) fn volume_channel(&self,graph:&crate::maker_graph::Graph,id:NodeId)->Result<Option<usize>,String>{
        let Some(c)=super::volumes::input_wire(graph,id) else{return Ok(None)};
        let read=connection_read(graph,c).map_err(|_|diagnostic("maker.resource.incompatible"))?;
        Ok(Some(NativePassPlan::channel_for(&self.channels,read.key).ok_or_else(||diagnostic("maker.resource.plan"))?))
    }
    pub(super) fn channel(&self,graph:&crate::maker_graph::Graph,id:NodeId,legacy:usize)->Result<Option<usize>,String>{
        let Some(c)=buffered_input(graph,id,legacy) else{return Ok(None)};
        let read=connection_read(graph,c).map_err(|_|diagnostic("maker.resource.incompatible"))?;
        Ok(Some(NativePassPlan::channel_for(&self.channels,read.key).ok_or_else(||diagnostic("maker.resource.plan"))?))
    }
    pub(super) fn warped_rgb_sample(&self,graph:&crate::maker_graph::Graph,id:NodeId)->Result<String,String>{
        let c=image_source_wire(graph,id).ok_or_else(||diagnostic("maker.resource.warp_source_required"))?;
        let read=connection_read(graph,c).map_err(|_|diagnostic("maker.resource.incompatible"))?;
        let channel=NativePassPlan::channel_for(&self.channels,read.key).ok_or_else(||diagnostic("maker.resource.plan"))?;
        // p is the finite authored source coordinate in centered MakerUv.
        // Explicit clamp before lookup is deterministic even at huge coordinates.
        Ok(format!("texture(iChannel{channel}, clamp(p * (float(textureSize(iChannel{channel},0).y) / vec2(textureSize(iChannel{channel},0))) + vec2(0.5),vec2(0.0),vec2(1.0))).rgb"))
    }
    pub(super) fn normal_input(graph:&crate::maker_graph::Graph,id:NodeId,legacy:usize)->bool{
        graph.node(id).and_then(|n|resource_input_for(n.definition(),legacy).and_then(|s|port_at(n.definition(),Direction::Input,s)))
            .is_some_and(|r|r.declaration.contract.buffer().payload==BufferPayload::SignedNormal3D)
    }
    pub(super) fn sample(&self,graph:&crate::maker_graph::Graph,id:NodeId,legacy:usize)->Result<Option<String>,String>{
        let Some(c)=buffered_input(graph,id,legacy) else{return Ok(None)};
        let channel=self.channel(graph,id,legacy)?.ok_or_else(||diagnostic("maker.resource.plan"))?;
        let source=graph.node(c.from).and_then(Node::resolved_definition).ok_or_else(||diagnostic("maker.resource.plan"))?;
        let payload=port_at(source,Direction::Output,c.from_port).ok_or_else(||diagnostic("maker.resource.plan"))?.declaration.contract.buffer().payload;
        let uv=format!("p * (float(textureSize(iChannel{channel},0).y) / vec2(textureSize(iChannel{channel},0))) + vec2(0.5)");
        if payload==BufferPayload::LinearDepth {
            // Nearest pixel, never interpolate geometry across silhouettes.
            return Ok(Some(format!("texelFetch(iChannel{channel}, clamp(ivec2(floor(({uv}) * vec2(textureSize(iChannel{channel},0)))), ivec2(0), textureSize(iChannel{channel},0)-ivec2(1)), 0).a")));
        }
        if payload==BufferPayload::LinearRgb {
            if graph.node(id).is_some_and(|n|n.module_id==super::FIBER_OPTIC_ID) {
                return Ok(Some(format!("texture(iChannel{channel}, p / 1.5 + vec2(0.5)).rgb")));
            }
            return Ok(Some(format!("texture(iChannel{channel}, {uv}).rgb")));
        }
        if payload==BufferPayload::SignedNormal3D {
            return Ok(Some(format!("texture(iChannel{channel}, {uv}).rgb")));
        }
        if matches!(payload,BufferPayload::Offset2D|BufferPayload::SurfaceGradient2D) {
            return Ok(Some(format!("texture(iChannel{channel}, {uv}).rg")));
        }
        // Mask is kept in R, exactly as authored; no thresholding or
        // normalization at the capture/sample boundary.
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
    pub(super) curve_cache:Option<(NodeId,NodeId)>,
}
fn input_index(m:&Module,id:&str)->Result<usize,String>{
    m.inputs.iter().position(|p|p.id==id).ok_or_else(||diagnostic("maker.resource.plan"))
}
fn same_ray(graph:&crate::maker_graph::Graph,a:NodeId,a_port:&str,b:NodeId,b_port:&str)->Result<bool,String>{
    let am=graph.node(a).ok_or_else(||diagnostic("maker.resource.plan"))?.definition();
    let bm=graph.node(b).ok_or_else(||diagnostic("maker.resource.plan"))?.definition();
    let ai=input_index(am,a_port)?;let bi=input_index(bm,b_port)?;
    Ok(match (graph.input_connection(a,ai),graph.input_connection(b,bi)){
        (Some(x),Some(y))=>x.from==y.from && x.from_port==y.from_port,
        (None,None)=>am.inputs[ai].default==bm.inputs[bi].default,
        _=>false,
    })
}
fn validate_scene_inputs(graph:&crate::maker_graph::Graph,id:NodeId,m:&Module)->Result<(),String>{
    if m.id==super::DEFOCUS_ID {
        let (rgb,depth)=(buffered_input(graph,id,0),buffered_input(graph,id,1));
        if rgb.is_none() && depth.is_none(){return Err(diagnostic("maker.resource.specialized_conflict"))}
        let (Some(rgb),Some(depth))=(rgb,depth) else{return Err(diagnostic("maker.resource.scene_pair_required"))};
        if rgb.from!=depth.from || graph.node(rgb.from).is_none_or(|n|scene_pair(&n.module_id).is_none()){
            return Err(diagnostic("maker.resource.scene_pair_required"))
        }
        return super::validate_defocus_graph(graph);
    }
    if matches!(m.id.as_str(),super::CHROMATIC_VOLUME_ID|super::LOCAL_VOLUME_ID) {
        let Some(depth)=buffered_input(graph,id,input_index(m,"stop_distance")?) else{return Ok(())};
        let producer=graph.node(depth.from).ok_or_else(||diagnostic("maker.resource.plan"))?;
        let Some((_,_,origin,direction))=scene_pair(&producer.module_id) else{return Err(diagnostic("maker.resource.scene_pair_required"))};
        // A mathematical light plane is not an opaque occluder; likewise
        // a transmissive multisurface hit intentionally terminates a volume
        // at the first interface, not at an arbitrary farther intersection.
        if producer.module_id==PLANE_ID{return Err(diagnostic("maker.resource.depth_occluder"))}
        if m.id==super::CHROMATIC_VOLUME_ID && buffered_input(graph,id,input_index(m,"background")?).is_some_and(|rgb|rgb.from!=depth.from) {
            return Err(diagnostic("maker.resource.scene_pair_required"))
        }
        if !same_ray(graph,depth.from,origin,id,"ray_origin")? || !same_ray(graph,depth.from,direction,id,"ray_direction")? {
            return Err(diagnostic("maker.resource.camera_mismatch"))
        }
    }
    Ok(())
}
fn stage_dependencies(graph:&crate::maker_graph::Graph,root:NodeId,warped_rgb:bool,mesh_capture:bool)->Result<(std::collections::HashSet<NodeId>,PassInputs),String>{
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
        if (super::is_multipass_module(&m.id) && m.id!=super::DEFOCUS_ID) || m.trust!=Trust::Official
            || m.helpers.contains("iChannel") || m.glsl_outputs.iter().any(|s|s.contains("iChannel"))
            || m.inputs.iter().any(|p|p.default.contains("iChannel")){
            return Err(diagnostic("maker.resource.specialized_conflict"))
        }
        validate_scene_inputs(graph,id,m)?;
        for c in graph.connections.iter().filter(|c|c.to==id){
            if is_resource_edge(graph,c){
                // The image source belongs only to the spatial color capture,
                // never to legacy coordinate/offset/normal/mask evaluations.
                if is_image_source(m,c.to_port) && !(warped_rgb&&id==root){continue}
                if m.id==super::meshes::ROTATE&&super::meshes::input_slot(m)==Some(c.to_port)&&!(mesh_capture&&id==root){continue}
                reads.push(connection_read(graph,*c).map_err(|_|diagnostic("maker.resource.incompatible"))?);
            }else{pending.push(c.from);}
        }
    }
    Ok((reachable,PassInputs{reads,external_channels:[false;CHANNEL_COUNT]}))
}
fn graph_plan(graph:&crate::maker_graph::Graph,scene:(u32,u32))->Result<GraphPlan,String>{
    graph_plan_impl(graph,scene,true)
}
fn graph_plan_impl(graph:&crate::maker_graph::Graph,scene:(u32,u32),prepare_curves:bool)->Result<GraphPlan,String>{
    let output=graph.nodes.iter().find(|n|n.definition().terminal).ok_or_else(||diagnostic("maker.resource.plan"))?.id;
    let (image_reachable,mut image_inputs)=stage_dependencies(graph,output,false,false)?;
    let mut pending=image_inputs.reads.clone();
    let mut requests=BTreeMap::new();
    let mut stage_info=BTreeMap::new();
    while let Some(read)=pending.pop(){
        let key=read.key.producer;
        if requests.contains_key(&key){continue}
        if requests.len()>=MAX_BUFFERS{return Err(diagnostic("maker.resource.pass_limit"))}
        let m=graph.node(key.node).and_then(Node::resolved_definition).ok_or_else(||diagnostic("maker.resource.plan"))?;
        let output_index=|id:&str|m.outputs.iter().position(|p|p.id==id).ok_or_else(||diagnostic("maker.resource.plan"));
        let (capture,contract)=if key.port==PACKED_PORT {
            let (depth,hit,_,_)=scene_pair(&m.id).ok_or_else(||diagnostic("maker.resource.plan"))?;
            (CaptureOutput::ScenePair{node:key.node,color:output_index("color")?,depth:output_index(depth)?,hit:output_index(hit)?},PACKED_CONTRACT)
        }else{
            let port=port_id(m,Direction::Output,key.port).ok_or_else(||diagnostic("maker.resource.plan"))?;
            let contract=port.declaration.contract.buffer();
            let capture=match port.declaration.binding{
                Binding::MeshCapture=>CaptureOutput::IndexedMesh{node:key.node},
                Binding::VolumeCapture{value_output}=>CaptureOutput::VolumeDensity{node:key.node,port:output_index(value_output)?},
                Binding::Capture{value_output}=>CaptureOutput::Value{node:key.node,port:output_index(value_output)?,payload:contract.payload},
                Binding::WarpedRgb{coordinate_output}=>CaptureOutput::WarpedRgb{node:key.node,coordinate:output_index(coordinate_output)?},
                _=>return Err(diagnostic("maker.resource.plan")),
            };
            (capture,contract)
        };
        let (reachable,inputs)=stage_dependencies(graph,key.node,matches!(capture,CaptureOutput::WarpedRgb{..}),matches!(capture,CaptureOutput::IndexedMesh{..}))?;
        pending.extend(inputs.reads.iter().copied());
        stage_info.insert(key,(reachable,capture));
        requests.insert(key,CaptureRequest{key,contract,inputs});
    }
    let mut curve_cache=None;
    // Plan the private fixed pass only when every stage using this path has
    // a free channel, and the native allocation/pass limits still permit it.
    if prepare_curves && requests.len()<MAX_BUFFERS && !temporal_active(graph) && !super::volumes::active(graph) && !super::meshes::active(graph){
        if let Some((source,particle))=super::curves3d::cache_pair(graph){
            // First cohort: only audited ordinary-value stages. Some older
            // callable consumers use an ordinary float/vec3 port for deferred
            // sampling without the generic deferred_input flag. An allowlist
            // prevents those indirect paths from acquiring a cache whose
            // reader would not occur in the stage's ordinary main().
            let safe=|ids:&std::collections::HashSet<NodeId>|ids.iter().all(|id|
                *id==source||*id==particle||graph.node(*id).is_some_and(|n|
                    matches!(n.module_id.as_str(),OUTPUT_ID|TONAL_ID|RGB_VECTOR_ID|MASK_BLEND_ID|SCALAR_COMP_ID|COSINE_PALETTE_ID
                        |VECTOR_DISPLACE_ID|"screenshaver.coordinates.axially_modulated_coordinate_warp_2d")))
                && !graph.connections.iter().any(|c|
                    ids.contains(&c.to)&&ids.contains(&c.from)&&{
                        let m=graph.node(c.to).unwrap().definition();
                        super::deferred_input(&m.id,c.to_port)||m.inputs.get(c.to_port).is_some_and(|p|p.ty.starts_with("field"))
                    });
            if stage_info.values().filter(|(r,_)|r.contains(&particle)).all(|(r,_)|safe(r))
                && (!image_reachable.contains(&particle)||safe(&image_reachable)){
                let key=CaptureKey{node:particle,port:super::curves3d::CACHE_PORT,context:0};
                let size=super::curves3d::CACHE_SIZE;
                let contract=BufferContract{payload:BufferPayload::LinearRgb,domain:BufferDomain::NormalizedUv,size:BufferSize::Fixed{width:size.0,height:size.1}};
                let read=ResourceRead{key:ReadKey{producer:key,timing:FrameRead::Current},expected:contract};
                let mut candidate=requests.clone();let mut image_candidate=image_inputs.clone();
                if image_reachable.contains(&particle){image_candidate.reads.push(read);}
                for (k,(r,_)) in &stage_info{if r.contains(&particle){candidate.get_mut(k).unwrap().inputs.reads.push(read);}}
                candidate.insert(key,CaptureRequest{key,contract,inputs:PassInputs::default()});
                if NativePassPlan::build(&candidate.values().cloned().collect::<Vec<_>>(),&image_candidate,scene,TimingPolicy::ExplicitPrevious).is_ok(){
                    curve_cache=Some((source,particle));
                    requests=candidate;image_inputs=image_candidate;
                }
            }
        }
    }
    let plan=NativePassPlan::build(&requests.into_values().collect::<Vec<_>>(),&image_inputs,scene,TimingPolicy::ExplicitPrevious)
        .map_err(|err|match err{
            PlanError::TooManyBuffers|PlanError::TooManyChannels=>diagnostic("maker.resource.pass_limit"),
            PlanError::AllocationBudget|PlanError::InvalidDimensions=>diagnostic("maker.resource.memory"),
            _=>diagnostic("maker.resource.plan"),
        })?;
    let stages=plan.passes().iter().filter(|p|p.key.port!=super::curves3d::CACHE_PORT).map(|pass|{
        let (reachable,capture)=stage_info.remove(&pass.key).expect("planner's known capture");
        (pass.key,ResourceStage{reachable,channels:pass.channels,capture:Some(capture)})
    }).collect();
    let image=ResourceStage{reachable:image_reachable,channels:*plan.image_channels(),capture:None};
    Ok(GraphPlan{plan,stages,image,curve_cache})
}
pub(crate) fn validate_size(graph:&crate::maker_graph::Graph,w:i32,h:i32)->Result<(),String>{
    if !active(graph){return Ok(())}
    if w<=0||h<=0{return Err(diagnostic("maker.resource.memory"))}
    graph_plan(graph,(w as u32,h as u32)).map(|_|())
}
/// Actual candidate captures and auxiliary allocation, including both copies.
pub(crate) fn discovery_plan_info(graph:&crate::maker_graph::Graph,w:u32,h:u32)->Result<(usize,u64),String>{
    if !active(graph){return Ok((0,0))}
    let p=graph_plan(graph,(w,h))?.plan;
    Ok((p.passes().len(),p.auxiliary_bytes()))
}
pub(crate) fn capture_roots(graph:&crate::maker_graph::Graph)->Result<Vec<NodeId>,String>{
    if !active(graph){return Ok(Vec::new())}
    Ok(graph_plan(graph,(1,1))?.plan.passes().iter().filter(|p|p.key.port!=super::curves3d::CACHE_PORT).map(|p|p.key.node).collect())
}
pub(crate) fn capture_sizes(graph:&crate::maker_graph::Graph,w:u32,h:u32)->Result<Vec<(NodeId,(u32,u32),bool)>,String>{
    Ok(graph_plan(graph,(w,h))?.plan.passes().iter().filter(|p|p.key.port!=super::curves3d::CACHE_PORT).map(|p|(p.key.node,p.size,p.contract.payload==BufferPayload::VolumeDensity)).collect())
}
pub(crate) fn curve_cache_nodes(graph:&crate::maker_graph::Graph)->Option<(NodeId,NodeId)>{
    // Avoid planning unrelated graphs in the discovery hot path.
    if !graph.nodes.iter().any(|n|n.module_id==super::curves3d::PARTICLES&&super::curves3d::input_wires(graph,n.id)[0].is_some())||!active(graph){return None}
    graph_plan(graph,(1,1)).ok()?.curve_cache
}
pub(super) fn native_source(graph:&crate::maker_graph::Graph,curator:&str,watermark:bool)->Result<String,String>{
    graph.validate_renderable()?;
    crate::maker_ui::validate_volume_capture_budget(graph)?;
    let planned=graph_plan(graph,(1,1))?;
    let mut sources=BTreeMap::new();
    let compile_stage=|stage:&ResourceStage,curator:&str,watermark:bool|->Result<String,String>{
        let source=super::fragment_source_resource_stage(graph,curator,watermark,stage)?;
        if let Some((curve,particle))=planned.curve_cache{
            if let Some(channel)=stage.channels.iter().position(|b|b.is_some_and(|b|b.read.producer.port==super::curves3d::CACHE_PORT)){
                return super::curves3d::cache_reader(graph,curve,particle,channel,&source).ok_or_else(||diagnostic("maker.resource.plan"))
            }
        }
        Ok(source)
    };
    for pass in planned.plan.passes(){
        let source=if pass.key.port==super::curves3d::CACHE_PORT{
            let (curve,particle)=planned.curve_cache.ok_or_else(||diagnostic("maker.resource.plan"))?;
            super::curves3d::cache_source(graph,curve,particle).ok_or_else(||diagnostic("maker.resource.plan"))?
        }else{compile_stage(&planned.stages[&pass.key],"",false)?};
        sources.insert(pass.key,source);
    }
    let mut image=compile_stage(&planned.image,curator,watermark)?;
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


    // Regression graphs reconstructed from the two reported shader exports.
    // Named ports keep the authored project and resource contracts explicit.
    fn perf_wire(g:&mut Graph,a:NodeId,output:&str,b:NodeId,input:&str){
        let a_slot=(0..g.node(a).unwrap().output_count()).find(|&i|g.node(a).unwrap().output_port(i).unwrap().id==output).unwrap();
        let b_slot=(0..g.node(b).unwrap().input_count()).find(|&i|g.node(b).unwrap().input_port(i).unwrap().id==input).unwrap();
        g.connect(a,a_slot,b,b_slot).unwrap();
    }
    fn perf_set(g:&mut Graph,id:NodeId,values:&str){
        let values:serde_json::Map<String,serde_json::Value>=serde_json::from_str(values).unwrap();
        g.node_mut(id).unwrap().parameters.extend(values);
    }
    fn performance05_graph()->Graph{
        let _=crate::maker_library::initialize();let mut g=Graph::blank();let n1=g.nodes[0].id;
        let n34=g.add("screenshaver.coordinates.axially_modulated_coordinate_warp_2d",[0.;2]).unwrap();
        perf_set(&mut g,n34,r#"{"orientation":0.0,"reference_length":1.0,"scale_profile":0.0,"scale_strength":0.5,"scale_exponent":2.0,"minimum_scale":0.05,"maximum_scale":8.0,"harmonic_amplitude":0.1,"harmonic_frequency":4.0,"animation_speed":1.0,"axial_envelope":0.0}"#);
        let n103=g.add("screenshaver.fields.viviani_curve_field_3d",[0.;2]).unwrap();
        perf_set(&mut g,n103,r#"{"radius":1.0,"width":0.035,"phase":0.0}"#);
        let n112=g.add("screenshaver.particles.bezier_curve_particle_system_3d",[0.;2]).unwrap();
        perf_set(&mut g,n112,r#"{"count":24.0,"radius":0.016,"speed":0.12,"spread":0.035,"mode":0.0,"yaw":-18.0,"pitch":14.0,"start_color":[0.09462166,0.41211838,0.4963343],"end_color":[0.27516165,0.7365738,0.3083113],"background":[0.74457246,0.59896016,0.2619079]}"#);
        let n157=g.add("screenshaver.artistic_rendition.tonal_crosshatching_stippling_2d",[0.;2]).unwrap();
        perf_set(&mut g,n157,r#"{"mode":0.0,"frequency":42.0,"angle":18.0,"width":0.35,"contrast":1.15,"jitter":0.38,"seed":19.0,"ink":[0.4394766,0.19558176,0.9286171],"paper":[0.59164196,0.78730494,0.609271]}"#);
        perf_wire(&mut g,n34,"warped_rgb_buffer",n1,"rgb_buffer");
        perf_wire(&mut g,n103,"curve_stream3d",n112,"curve_path3d");
        perf_wire(&mut g,n112,"color",n157,"source");
        perf_wire(&mut g,n157,"rgb_buffer",n34,"source_rgb_buffer");
        g
    }
    fn performance06_graph()->Graph{
        let _=crate::maker_library::initialize();let mut g=Graph::blank();let n1=g.nodes[0].id;
        let n6=g.add("screenshaver.compositing.scalar_field_compositor",[0.;2]).unwrap();
        perf_set(&mut g,n6,r#"{"mode":0.0,"clamp_output":0.0,"boolean_threshold":0.5}"#);
        let n70=g.add("screenshaver.geometry.dislocated_polygon_stack_field_3d",[0.;2]).unwrap();
        perf_set(&mut g,n70,r#"{"sides":6.0,"layers":6.0,"radius":0.58,"scale_ratio":0.86,"offset_x":0.075,"offset_y":0.025,"offset_z":0.18,"offset_decay":0.88,"mode":0.0,"phase_step":45.0,"offset_spin":5.0,"angle_x":0.0,"angle_y":0.0,"angle_z":0.0,"angle_step_x":9.0,"angle_step_y":14.0,"angle_step_z":18.0,"spin_x":8.0,"spin_y":-12.0,"spin_z":9.0,"connect":0.0,"tube_radius":0.018,"proximity_width":0.025,"fade":0.93}"#);
        let n124=g.add("screenshaver.color.cosine_palette",[0.;2]).unwrap();
        perf_set(&mut g,n124,r#"{"frequency":1.0,"color":[0.37433213,0.10190083,0.68165714],"color_2":[0.24337313,0.75449663,0.89873236],"color_3":[0.8934667,0.9603621,0.26623556],"color_4":[0.9150058,0.1027734,0.03837003],"color_5":[0.85975105,0.19499461,0.6928652],"animation_speed":0.0}"#);
        let n125=g.add("screenshaver.coordinates.vector_coordinate_displacement_2d",[0.;2]).unwrap();
        perf_set(&mut g,n125,r#"{"strength":1.0,"maximum":1.0,"mode":0.0}"#);
        let n144=g.add("screenshaver.coordinates.rgb_to_vector_transformation_2d",[0.;2]).unwrap();
        perf_set(&mut g,n144,r#"{"x_red":1.0,"x_green":0.0,"x_blue":0.0,"y_red":0.0,"y_green":1.0,"y_blue":0.0,"x_bias":-0.5,"y_bias":-0.5,"strength":1.0,"maximum_displacement":1.0,"limiting_mode":0.0}"#);
        let n184=g.add("screenshaver.volumetrics.chromatic_emission_absorption_volume_integrator_3d",[0.;2]).unwrap();
        perf_set(&mut g,n184,r#"{"extent":7.6,"samples":32.0,"extinction":1.0,"gain":1.8,"coupling":1.0,"emission_tint":[0.9899233,0.19344568,0.61294705],"absorption_tint":[0.13172431,0.2874955,0.08060865],"exposure":1.0,"tone":1.0}"#);
        perf_wire(&mut g,n6,"scalar_buffer",n124,"scalar_buffer");
        perf_wire(&mut g,n70,"accumulated",n184,"density");
        perf_wire(&mut g,n124,"rgb_buffer",n125,"source_rgb_buffer");
        perf_wire(&mut g,n125,"warped_rgb_buffer",n1,"rgb_buffer");
        perf_wire(&mut g,n144,"offset_buffer",n125,"offset_buffer");
        perf_wire(&mut g,n184,"emission",n144,"color");
        g
    }

    #[test]
    fn performance05_fixed_curve_records_native_only_and_pass_cap(){
        let g=performance05_graph();
        let (curve,particle)=curve_cache_nodes(&g).expect("independent 24-particle curve should be prepared");
        assert_eq!(discovery_plan_info(&g,192,108).unwrap().0,3);
        let s=fragment_source(&g).unwrap();let meta=manifest(&s);
        let passes=meta["buffers"].as_array().unwrap();
        let prep=passes.iter().position(|p|p["size"]==serde_json::json!([64,3])).unwrap();
        assert!(passes[prep]["source"].as_str().unwrap().contains("Maker current-frame spatial curve particle preparation"));
        let reader=passes.iter().position(|p|p["source"].as_str().unwrap().contains("vec4 record=texelFetch")).unwrap();
        assert!(prep<reader);
        let raw=passes[reader]["source"].as_str().unwrap();
        let main=raw.split("void main(){").last().unwrap();
        assert!(!main.contains(&format!("MakerCurveStream3D v{curve}_p")));
        assert!(!main.contains(&format!("maker_curve3_path_{particle}_0")));
        assert!(fragment_source_for_file_export(&g,"",ExportFormat::Shadertoy).is_err());
        assert!(crate::maker_ui::candidate_admission(&g).is_ok());

        let mut modulated=g.clone();
        let time=modulated.add("screenshaver.animation.looping_time_controller",[0.;2]).unwrap();
        modulated.connect(time,0,particle,1).unwrap();
        assert!(curve_cache_nodes(&modulated).is_none());
        assert_eq!(manifest(&fragment_source(&modulated).unwrap())["buffers"].as_array().unwrap().len(),2);
        let mut full=g.clone();
        let out=full.nodes[0].id;
        let mut upstream=full.input_connection(out,slot(&full,out,Direction::Input,"rgb_buffer")).unwrap().from;
        full.disconnect_input(out,slot(&full,out,Direction::Input,"rgb_buffer"));
        for _ in 0..2{
            let warp=full.add("screenshaver.coordinates.axially_modulated_coordinate_warp_2d",[0.;2]).unwrap();
            perf_wire(&mut full,upstream,"warped_rgb_buffer",warp,"source_rgb_buffer");
            upstream=warp;
        }
        perf_wire(&mut full,upstream,"warped_rgb_buffer",out,"rgb_buffer");
        assert!(curve_cache_nodes(&full).is_none());
        assert_eq!(manifest(&fragment_source(&full).unwrap())["buffers"].as_array().unwrap().len(),4);
    }
    #[test]
    fn performance06_prepared_polygon_retains_four_buffers_and_connected_fallback(){
        let mut g=performance06_graph();
        let source=g.nodes.iter().find(|n|n.module_id==super::super::spatial_acceleration::POLYGON).unwrap().id;
        let volume=g.nodes.iter().find(|n|n.module_id==super::super::CHROMATIC_VOLUME_ID).unwrap().id;
        assert_eq!(super::super::spatial_acceleration::polygon_source(&g,g.node(volume).unwrap()),Some(source));
        perf_set(&mut g,source,r#"{"rpm_x":10.0}"#);
        assert!(super::super::spatial_acceleration::polygon_source(&g,g.node(volume).unwrap()).is_none());
        assert!(!fragment_source(&g).unwrap().contains("maker_prepared_poly"));
        perf_set(&mut g,source,r#"{"rpm_x":0.0}"#);
        let s=fragment_source(&g).unwrap();let meta=manifest(&s);
        let passes=meta["buffers"].as_array().unwrap();assert_eq!(passes.len(),4);
        assert!(passes.iter().any(|b|b["source"].as_str().unwrap().contains("maker_prepared_poly")));
        assert!(crate::maker_ui::candidate_admission(&g).is_ok());
        perf_set(&mut g,source,r#"{"connect":1.0}"#);
        assert!(super::super::spatial_acceleration::polygon_source(&g,g.node(volume).unwrap()).is_none());
        let s=fragment_source(&g).unwrap();assert!(!s.contains("maker_prepared_poly"));
        perf_set(&mut g,source,r#"{"connect":0.0,"layers":9.0}"#);
        assert!(super::super::spatial_acceleration::polygon_source(&g,g.node(volume).unwrap()).is_none());
        assert!(!fragment_source(&g).unwrap().contains("maker_prepared_poly"));
    }


    // Run the actual native multipass runtime for the optimized and original
    // stages, comparing the float framebuffer at several times and a resize.
    #[test]
    #[ignore = "requires offscreen OpenGL 3.3 context"]
    fn performance0_native_gl_equivalence(){
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        let attr=video.gl_attr();attr.set_context_profile(sdl2::video::GLProfile::Core);attr.set_context_version(3,3);
        let win=video.window("Maker performance regression",16,16).hidden().opengl().build().unwrap();
        let _context=win.gl_create_context().unwrap();
        gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        const VERTEX:&str="#version 330 core\nvoid main(){const vec2 p[3]=vec2[3](vec2(-1,-1),vec2(3,-1),vec2(-1,3));gl_Position=vec4(p[gl_VertexID],0,1);}";
        for (graph,polygon) in [(performance05_graph(),false),(performance06_graph(),true)]{
            let optimized=fragment_source(&graph).unwrap();
            let base_plan=graph_plan_impl(&graph,(1,1),false).unwrap();
            let mut sources=BTreeMap::new();
            for pass in base_plan.plan.passes(){
                let mut raw=super::super::fragment_source_resource_stage(&graph,"",false,&base_plan.stages[&pass.key]).unwrap();
                // The canonical callable remains emitted by the compiler;
                // remove only the measured per-ray preparation substitution.
                if polygon&&raw.contains("maker_prepared_poly"){
                    let volume=graph.nodes.iter().find(|n|n.module_id==super::super::CHROMATIC_VOLUME_ID).unwrap().id;
                    let a=raw.find(&format!("        maker_cvi_{volume}_polyState maker_prepared_poly=")).unwrap();
                    let b=a+raw[a..].find("        for(int k=0;k<64;++k){").unwrap();
                    raw.replace_range(a..b,"");
                    let a=raw.find("            float rho=0.0;\n            if(abs(u_time)").unwrap();
                    let b=a+raw[a..].find("            rho=(abs(rho)").unwrap();
                    raw.replace_range(a..b,&format!("            float rho=maker_cvi_{volume}_densityAt(p);\n"));
                }
                sources.insert(pass.key,raw);
            }
            let mut reference=super::super::fragment_source_resource_stage(&graph,"",false,&base_plan.image).unwrap();
            reference.push_str(&base_plan.plan.native_manifest(&sources).unwrap().unwrap());
            let (prog_a,mut rt_a)=crate::compile_shader::multipass::build(VERTEX,&reference).unwrap();
            let (prog_b,mut rt_b)=crate::compile_shader::multipass::build(VERTEX,&optimized).unwrap();
            unsafe{
                let(mut vao,mut fbo,mut tex)=(0,0,0);
                gl::GenVertexArrays(1,&mut vao);gl::BindVertexArray(vao);
                gl::GenFramebuffers(1,&mut fbo);gl::GenTextures(1,&mut tex);
                for (w,h,t) in [(192,108,0.),(192,108,2.),(192,108,-1.25),(320,180,5.)]{
                    let draw=|program,rt:&mut crate::compile_shader::multipass::Runtime|{
                        gl::ActiveTexture(gl::TEXTURE0);gl::BindTexture(gl::TEXTURE_2D,tex);
                        gl::TexImage2D(gl::TEXTURE_2D,0,gl::RGBA32F as i32,w,h,0,gl::RGBA,gl::FLOAT,std::ptr::null());
                        gl::BindFramebuffer(gl::FRAMEBUFFER,fbo);gl::FramebufferTexture2D(gl::FRAMEBUFFER,gl::COLOR_ATTACHMENT0,gl::TEXTURE_2D,tex,0);
                        assert_eq!(gl::CheckFramebufferStatus(gl::FRAMEBUFFER),gl::FRAMEBUFFER_COMPLETE);
                        gl::BindTexture(gl::TEXTURE_2D,0);gl::Viewport(0,0,w,h);
                        gl::UseProgram(program);rt.draw_with_speed(program,(w,h),t,1.).unwrap();
                        let mut pixels=vec![0f32;(w*h*4) as usize];
                        gl::ReadPixels(0,0,w,h,gl::RGBA,gl::FLOAT,pixels.as_mut_ptr().cast());
                        assert!(pixels.iter().all(|x|x.is_finite()));pixels
                    };
                    let a=draw(prog_a,rt_a.as_mut().unwrap());let b=draw(prog_b,rt_b.as_mut().unwrap());
                    let mean=a.iter().zip(&b).map(|(a,b)|(a-b).abs()).sum::<f32>()/a.len() as f32;
                    let max=a.iter().zip(&b).map(|(a,b)|(a-b).abs()).fold(0.0f32,f32::max);
                    eprintln!("performance graph polygon={polygon}, {w}x{h}, t={t}, mean={mean}, max={max}");
                    assert!(mean<0.0001 && max<0.01);
                }
                gl::DeleteTextures(1,&tex);gl::DeleteFramebuffers(1,&fbo);gl::DeleteVertexArrays(1,&vao);
                gl::DeleteProgram(prog_a);gl::DeleteProgram(prog_b);
            }
        }
    }

    // Optional export harness used to compare full generated passes against
    // the supplied reference files. No external fixtures needed to run it.
    #[test]
    fn performance0_regression_export_fixtures(){
        let Some(dir)=std::env::var_os("MAKER_PERF_FIXTURE_DIR") else{return};
        let dir=std::path::PathBuf::from(dir);
        for (name,g) in [("Performance05",performance05_graph()),("Performance06",performance06_graph())]{
            std::fs::write(dir.join(format!("{name}.glsl")),fragment_source(&g).unwrap()).unwrap();
        }
        for source in [super::super::curves3d::SPLINE,super::super::curves3d::BRIDGE]{
            let mut g=performance05_graph();
            let (old,particle)=curve_cache_nodes(&g).unwrap();
            let target=super::super::curves3d::input_wires(&g,particle)[0].unwrap().to_port;
            g.disconnect_input(particle,target);
            let new=g.add(source,[0.;2]).unwrap();
            perf_wire(&mut g,new,"curve_stream3d",particle,"curve_path3d");
            assert_eq!(curve_cache_nodes(&g),Some((new,particle)));
            std::fs::write(dir.join(format!("{}.glsl",source.rsplit('.').next().unwrap())),fragment_source(&g).unwrap()).unwrap();
            let _=old;
        }
    }

    #[test]
    fn pilot_registered_ports_wire_with_unchanged_legacy_slots_and_fallbacks(){
        let (mut g,flow,f)=demo(false);
        let node=g.node(flow).unwrap();
        assert_eq!(node.output_port(3).unwrap().id,"callable_field");
        assert_eq!(node.output_port(4).unwrap().id,"scalar_buffer");
        assert_eq!(node.legacy_output_count(),4);
        assert_eq!(g.node(f).unwrap().input_count(),7);
        assert_eq!(slot(&g,f,Direction::Input,"previous_source_buffer"),5);
        assert_eq!(slot(&g,f,Direction::Input,"previous_guide_buffer"),6);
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
        assert_eq!(resource.slot,if n.module_id==super::super::meshes::WAVE{5}else{n.legacy_output_count()});
        let extra=match n.module_id.as_str(){
            "screenshaver.procedural_textures.woven_yarn_fiber_relief_field_2d"|"screenshaver.procedural_textures.condensation_rivulet_lens_field_2d"=>{
                assert_eq!(port_id(n.definition(),Direction::Output,"rgb_buffer").unwrap().slot,n.legacy_output_count()+1);
                assert_eq!(port_id(n.definition(),Direction::Output,"normal_buffer").unwrap().slot,n.legacy_output_count()+2);
                3
            },
            "screenshaver.fields.capillary_gravity_wave_field_2d"=>{
                assert_eq!(port_id(n.definition(),Direction::Output,"gradient_buffer").unwrap().slot,n.legacy_output_count()+1);
                2
            },
            super::super::meshes::WAVE=>{
                assert_eq!(port_id(n.definition(),Direction::Output,super::super::meshes::PORT_ID).unwrap().slot,6);
                2
            },
            _=>1,
        };
        assert_eq!(n.output_count(),n.legacy_output_count()+extra);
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

    fn scene_graph(id:&str)->(Graph,NodeId){
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();
        let scene=g.add(id,[240.,0.]).unwrap();
        if id==super::super::MULTI_SURFACE_ID {
            let sphere=g.add("screenshaver.geometry.sdf_sphere",[0.,-100.]).unwrap();
            let material=g.add("screenshaver.color.cosine_palette",[0.,120.]).unwrap();
            g.connect(sphere,0,scene,0).unwrap();
            g.connect(sphere,0,material,0).unwrap();
            g.connect(material,0,scene,1).unwrap();
        }
        (g,scene)
    }
    fn defocus_graph(id:&str)->Graph{
        let (mut g,scene)=scene_graph(id);
        let out=g.nodes[0].id;
        let dof=g.add(super::super::DEFOCUS_ID,[500.,0.]).unwrap();
        connect(&mut g,scene,"rgb_buffer",dof,"rgb_buffer");
        connect(&mut g,scene,"depth_buffer",dof,"depth_buffer");
        g.connect(dof,0,out,0).unwrap();
        g
    }
    fn rgb_graph(id:&str)->Graph{
        let (mut g,scene)=scene_graph(id);
        let out=g.nodes[0].id;
        let tonal=g.add(TONAL_ID,[500.,0.]).unwrap();
        connect(&mut g,scene,"rgb_buffer",tonal,"source_rgb_buffer");
        g.connect(tonal,0,out,0).unwrap();
        g
    }
    fn volume_graph(id:&str)->Graph{
        let (mut g,scene)=scene_graph(super::super::MULTI_SURFACE_ID);
        let out=g.nodes[0].id;
        let sphere=g.add("screenshaver.geometry.sdf_sphere",[0.,250.]).unwrap();
        let density=g.add("screenshaver.volumetrics.sdf_to_volumetric_density_field_3d",[240.,250.]).unwrap();
        // A larger glowing shell makes the volume visible in front of the
        // smaller solid scene geometry rather than entirely behind its depth.
        g.node_mut(sphere).unwrap().parameters.insert("radius".into(),serde_json::json!(1.35));
        g.node_mut(density).unwrap().parameters.insert("gain".into(),serde_json::json!(2.8));
        let volume=g.add(id,[520.,0.]).unwrap();
        g.connect(sphere,0,density,0).unwrap();
        g.connect(density,0,volume,0).unwrap();
        connect(&mut g,scene,"depth_buffer",volume,"stop_depth_buffer");
        if id==super::super::CHROMATIC_VOLUME_ID{
            connect(&mut g,scene,"rgb_buffer",volume,"background_buffer");
        }
        g.connect(volume,0,out,0).unwrap();
        g
    }
    fn fiber_graph()->Graph{
        let (mut g,scene)=scene_graph("screenshaver.geometry.modular_cardioid_web_2d");
        let out=g.nodes[0].id;
        let fiber=g.add(super::super::FIBER_OPTIC_ID,[500.,0.]).unwrap();
        connect(&mut g,scene,"rgb_buffer",fiber,"tip_buffer");
        g.connect(fiber,0,out,0).unwrap();
        g
    }
    fn check_batch5(g:&Graph)->String {
        let src=fragment_source(g).unwrap();
        let meta=manifest(&src);
        for pass in meta["buffers"].as_array().unwrap(){
            let raw=pass["source"].as_str().unwrap();
            let (_,errors)=crate::preprocess_shader::analyze_native_shader(raw);
            assert!(errors.is_empty(),"{errors:?}");
            assert!(!raw.contains("fragColor=vec4(clamp"));
        }
        let (_,errors)=crate::preprocess_shader::analyze_native_shader(&src);
        assert!(errors.is_empty(),"{errors:?}");
        validate_manifest_header(&src).unwrap();
        let reopened=crate::maker::project_graph_from_wire(&crate::maker::project_graph_to_wire(g)).unwrap();
        assert_eq!(reopened.connections,g.connections);
        assert_eq!(fragment_source(&reopened).unwrap(),src);
        crate::maker_ui::safety_work(g).unwrap_or_else(|e|panic!("safety for {:?}: {e}",g.nodes.iter().map(|n|n.module_id.as_str()).collect::<Vec<_>>()));
        assert!(fragment_source_for_export(g,"",ExportFormat::Shadertoy).is_err());
        src
    }
    fn write_batch5_example(g:&Graph,name:&str){
        if let Some(dir)=std::env::var_os("MAKER_RESOURCE_TEST_DIR"){
            let dir=std::path::Path::new(&dir);
            std::fs::write(dir.join(format!("{name}.glsl")),fragment_source_for_file_export(g,"",ExportFormat::Native).unwrap()).unwrap();
            std::fs::write(dir.join(format!("{name}.smprj")),serde_json::to_string_pretty(&serde_json::json!({
                "format":"screenshaver-maker-project","version":1,"graph":crate::maker::project_graph_to_wire(g)
            })).unwrap()).unwrap();
        }
    }
    #[test]
    fn batch5_paired_scene_ports_pack_and_reuse_single_capture(){
        for id in [super::super::MULTI_SURFACE_ID,ENCLOSURE_ID,PLANE_ID]{
            let g=defocus_graph(id);
            let scene=&g.nodes[1];
            let rgb=port_id(scene.definition(),Direction::Output,"rgb_buffer").unwrap();
            let depth=port_id(scene.definition(),Direction::Output,"depth_buffer").unwrap();
            assert_eq!(rgb.slot,scene.legacy_output_count());
            assert_eq!(depth.slot,rgb.slot+1);
            let src=check_batch5(&g);
            let meta=manifest(&src);
            assert_eq!(meta["buffers"].as_array().unwrap().len(),1);
            assert!(meta["image"][1].is_null());
            let raw=meta["buffers"][0]["source"].as_str().unwrap();
            assert!(raw.contains("maker_scene_depth=1e6"));
            assert!(raw.contains("clamp(maker_scene_depth,0.0001,1e6)"));
            assert!(src.split_once(MARKER).unwrap().0.contains("maker_dof_resolve(iChannel0"));
            let shared=if id==super::super::MULTI_SURFACE_ID{"maker_aesthetic_shared_"}else{"maker_scene_shared_"};
            assert!(raw.contains(shared),"{id}");
        }
        write_batch5_example(&defocus_graph(ENCLOSURE_ID),"01_Enclosure_Depth_Bokeh");
    }
    #[test]
    fn batch5_rgb_producers_and_chained_stylization(){
        for id in RGB_PRODUCERS.iter().copied().chain([
            "screenshaver.procedural_textures.woven_yarn_fiber_relief_field_2d",
            "screenshaver.procedural_textures.condensation_rivulet_lens_field_2d",GRID_ID,ENCLOSURE_ID,PLANE_ID]){
            let g=rgb_graph(id);
            let src=check_batch5(&g);
            let meta=manifest(&src);
            assert_eq!(meta["buffers"].as_array().unwrap().len(),1);
            assert!(src.split_once(MARKER).unwrap().0.contains(").rgb"));
        }
        let g=fiber_graph();let src=check_batch5(&g);
        assert!(src.contains("p / 1.5 + vec2(0.5)).rgb"));
        // Reuse the same source in two successive image stages.
        let mut g=rgb_graph("screenshaver.geometry.spirographic_gear_curve_field_2d");
        let out=g.nodes[0].id;let tonal=g.nodes[2].id;
        let fiber=g.add(super::super::FIBER_OPTIC_ID,[750.,0.]).unwrap();
        connect(&mut g,tonal,"rgb_buffer",fiber,"tip_buffer");
        g.connect(fiber,0,out,0).unwrap();
        let src=check_batch5(&g);
        assert_eq!(manifest(&src)["buffers"].as_array().unwrap().len(),2);
        write_batch5_example(&g,"02_Spirograph_Hatching_Fibers");
    }
    #[test]
    fn batch5_depth_volume_camera_and_contract_guards(){
        for id in [super::super::CHROMATIC_VOLUME_ID,super::super::LOCAL_VOLUME_ID]{
            let g=volume_graph(id);
            let src=check_batch5(&g);
            assert_eq!(manifest(&src)["buffers"].as_array().unwrap().len(),1);
            let image=src.split_once(MARKER).unwrap().0;
            assert!(image.contains("texelFetch(iChannel0"));
            assert!(image.contains(", 0).a"));
            let mut wrong=g.clone();
            let v=wrong.nodes.iter().find(|n|n.module_id==id).unwrap().id;
            let cam=wrong.add("screenshaver.lighting.directional_environment_plane_response_3d",[0.,0.]).unwrap();
            let ray=input_index(wrong.node(v).unwrap().definition(),"ray_origin").unwrap();
            wrong.connect(cam,2,v,ray).unwrap();
            assert!(fragment_source(&wrong).is_err());
        }
        write_batch5_example(&volume_graph(super::super::CHROMATIC_VOLUME_ID),"03_Depth_Limited_Chromatic_Volume");
        let mut g=defocus_graph(ENCLOSURE_ID);
        let dof=g.nodes[2].id;let scene=g.nodes[1].id;
        let other=g.add(PLANE_ID,[0.,0.]).unwrap();
        let depth=slot(&g,dof,Direction::Input,"depth_buffer");
        g.disconnect_input(dof,depth);
        connect(&mut g,other,"depth_buffer",dof,"depth_buffer");
        assert!(fragment_source(&g).is_err());
        g.disconnect_input(dof,depth);
        assert!(fragment_source(&g).is_err());
        let rgb=slot(&g,scene,Direction::Output,"rgb_buffer");
        assert!(g.connect(scene,rgb,dof,depth).is_err());
        let scalar=g.add(FBM_ID,[0.,0.]).unwrap();
        assert!(g.connect(scalar,slot(&g,scalar,Direction::Output,"scalar_buffer"),dof,depth).is_err());
        let invalid=g.add("screenshaver.fields.sdf_raymarch",[0.,0.]).unwrap();
        assert!(port_id(g.node(invalid).unwrap().definition(),Direction::Output,"depth_buffer").is_none());
    }
    #[test]
    #[ignore = "requires an OpenGL 3.3 context (SDL offscreen or desktop)"]
    fn batch5_native_gl_scene_rgb_depth_and_volume(){
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let a=video.gl_attr();a.set_context_profile(sdl2::video::GLProfile::Core);a.set_context_version(3,3);}
        let win=video.window("Maker RGB/depth buffer test",16,16).hidden().opengl().build().unwrap();
        let _context=win.gl_create_context().unwrap();
        gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        let mut cases=Vec::new();
        for id in [super::super::MULTI_SURFACE_ID,ENCLOSURE_ID,PLANE_ID]{cases.push((id,defocus_graph(id)));}
        for id in RGB_PRODUCERS.iter().copied().chain([
            "screenshaver.procedural_textures.woven_yarn_fiber_relief_field_2d",
            "screenshaver.procedural_textures.condensation_rivulet_lens_field_2d",GRID_ID]){cases.push((id,rgb_graph(id)));}
        cases.push(("fiber",fiber_graph()));
        let mut chain=rgb_graph("screenshaver.geometry.spirographic_gear_curve_field_2d");
        let out=chain.nodes[0].id;let tonal=chain.nodes[2].id;
        let fiber=chain.add(super::super::FIBER_OPTIC_ID,[750.,0.]).unwrap();
        connect(&mut chain,tonal,"rgb_buffer",fiber,"tip_buffer");
        chain.connect(fiber,0,out,0).unwrap();
        cases.push(("two_stage_rgb",chain));
        for id in [super::super::CHROMATIC_VOLUME_ID,super::super::LOCAL_VOLUME_ID]{cases.push((id,volume_graph(id)));}
        for (id,g) in cases {
            crate::maker_preview::render_mp4_frames(&g,96,72,1,30,|_,pixels|{
                assert_eq!(pixels.len(),96*72*4);
                assert!(pixels.chunks_exact(4).all(|c|c[3]==255));
                Ok(())
            }).unwrap_or_else(|e|panic!("{id}: {e}"));
            eprintln!("BATCH5_NATIVE_GL {id}: rendered");
        }
        let render=|g:&Graph|{
            let mut pixels=Vec::new();
            crate::maker_preview::render_mp4_frames(g,96,72,1,30,|_,p|{
                pixels.extend_from_slice(p);Ok(())
            }).unwrap();
            pixels
        };
        // A zero-aperture resolve must visually agree with direct rendering,
        // including HDR pixels clamped only at final scene output.
        let (mut direct,scene)=scene_graph(ENCLOSURE_ID);
        let out=direct.nodes[0].id;direct.connect(scene,0,out,0).unwrap();
        let mut bypass=defocus_graph(ENCLOSURE_ID);
        let id=bypass.nodes[2].id;
        bypass.node_mut(id).unwrap().parameters.insert("aperture".into(),serde_json::json!(0.0));
        let base=render(&direct);let result=render(&bypass);
        assert!(base.iter().zip(&result).all(|(a,b)|a.abs_diff(*b)<=1),"bypass differs from direct scene");
        assert!(base.chunks_exact(4).map(|p|p[0]).max().unwrap().saturating_sub(base.chunks_exact(4).map(|p|p[0]).min().unwrap())>8);
        let blurred=render(&defocus_graph(ENCLOSURE_ID));
        assert!(blurred.iter().zip(&base).any(|(a,b)|a.abs_diff(*b)>5),"defocus did not visibly affect the scene");
        eprintln!("BATCH5_NATIVE_GL direct/bypass pixel agreement and visible nonzero defocus verified");
    }

    // Batch 6 uses real ordinary modules as consumers, not test-only
    // shader adapters or reinterpretations of velocity as displacement.
    const B6_MASKS:&[&str]=&[CARDIOID_ID,SPIRO_ID,BRANCH_ID,TANGENT_ID,SECTOR_ID,
        super::super::FIBER_OPTIC_ID,TONAL_ID];
    fn offset_graph(id:&str)->Graph{
        let (mut g,source)=scene_graph(id);
        let out=g.nodes[0].id;
        let warp=g.add(VECTOR_DISPLACE_ID,[400.,0.]).unwrap();
        connect(&mut g,source,"offset_buffer",warp,"offset_buffer");
        let color=g.add("screenshaver.color.procedural_sine_rgb",[620.,0.]).unwrap();
        g.connect(warp,0,color,0).unwrap();
        g.connect(color,0,out,0).unwrap();
        g
    }
    fn mask_graph(id:&str)->Graph{
        let (mut g,source)=scene_graph(id);
        let out=g.nodes[0].id;
        let blend=g.add(MASK_BLEND_ID,[400.,0.]).unwrap();
        connect(&mut g,source,"mask_buffer",blend,"mask_buffer");
        g.connect(blend,0,out,0).unwrap();
        g
    }
    fn rgb_displacement_graph()->Graph{
        let mut g=offset_graph(RGB_VECTOR_ID);
        let vector=g.nodes[1].id;
        let source=g.add("screenshaver.geometry.spirographic_gear_curve_field_2d",[0.,0.]).unwrap();
        connect(&mut g,source,"rgb_buffer",vector,"source_rgb_buffer");
        let warp=g.nodes[2].id;
        let pigment=g.add("screenshaver.fields.sequential_pigment_drop_field_2d",[640.,-140.]).unwrap();
        g.connect(warp,0,pigment,0).unwrap();
        let out=g.nodes[0].id;g.connect(pigment,0,out,0).unwrap();
        let orphan=g.nodes[3].id;g.remove(orphan).unwrap();
        for (id,pos) in [(source,[0.,40.]),(vector,[270.,40.]),(warp,[540.,40.]),(pigment,[810.,40.]),(out,[1080.,40.])] {
            g.node_mut(id).unwrap().pos=pos;
        }
        g.node_mut(vector).unwrap().parameters.insert("strength".into(),serde_json::json!(0.46));
        g
    }
    fn layer_graph()->Graph{
        let mut g=mask_graph(BRANCH_ID);
        let blend=g.nodes[2].id;let mask=g.nodes[1].id;
        let edge=g.add(MASK_EDGE_ID,[390.,180.]).unwrap();
        let a=g.add("screenshaver.procedural_textures.woven_yarn_fiber_relief_field_2d",[0.,-180.]).unwrap();
        let b=g.add("screenshaver.fields.sequential_pigment_drop_field_2d",[0.,0.]).unwrap();
        let slot=slot(&g,blend,Direction::Input,"mask_buffer");
        g.disconnect_input(blend,slot);
        connect(&mut g,mask,"mask_buffer",edge,"mask_buffer");
        connect(&mut g,edge,"mask_buffer",blend,"mask_buffer");
        connect(&mut g,a,"rgb_buffer",blend,"rgb_a_buffer");
        connect(&mut g,b,"rgb_buffer",blend,"rgb_b_buffer");
        let out=g.nodes[0].id;
        for (id,pos) in [(a,[0.,0.]),(b,[0.,220.]),(mask,[0.,440.]),(edge,[270.,440.]),(blend,[540.,220.]),(out,[810.,220.])] {
            g.node_mut(id).unwrap().pos=pos;
        }
        g
    }
    fn text_graph()->Graph{
        let (mut g,source)=scene_graph(SPIRO_ID);
        let out=g.nodes[0].id;
        let text=g.add(super::super::text_block::ID,[480.,0.]).unwrap();
        g.node_mut(text).unwrap().parameters.insert("text".into(),serde_json::json!("MAKER"));
        g.node_mut(text).unwrap().parameters.insert("pattern_scale".into(),serde_json::json!(0.25));
        let pattern=g.add("screenshaver.procedural_textures.woven_yarn_fiber_relief_field_2d",[0.,-200.]).unwrap();
        connect(&mut g,pattern,"rgb_buffer",text,"surface_rgb_buffer");
        connect(&mut g,source,"mask_buffer",text,"surface_mask_buffer");
        g.connect(text,0,out,0).unwrap();
        for (id,pos) in [(pattern,[0.,0.]),(source,[0.,240.]),(text,[300.,120.]),(out,[600.,120.])] {
            g.node_mut(id).unwrap().pos=pos;
        }
        g
    }
    fn offset_diagnostic_graph()->Graph{
        let mut g=offset_graph(RGB_VECTOR_ID);
        let vector=g.nodes[1].id;
        // Ordinary sine color supplies a predictable range on both axes.
        // This deliberately tests non-display values and both signs in RG.
        let sine=g.add("screenshaver.color.procedural_sine_rgb",[0.,120.]).unwrap();
        let p=&mut g.node_mut(sine).unwrap().parameters;
        p.insert("channel_mode".into(),serde_json::json!(1));
        p.insert("wave_response".into(),serde_json::json!(0));
        p.insert("frequency".into(),serde_json::json!(9.0));
        p.insert("brightness".into(),serde_json::json!(1.0));
        let p=&mut g.node_mut(vector).unwrap().parameters;
        p.insert("x_bias".into(),serde_json::json!(0.0));
        p.insert("y_bias".into(),serde_json::json!(0.0));
        p.insert("strength".into(),serde_json::json!(3.0));
        g.connect(sine,0,vector,0).unwrap();
        g
    }
    #[test]
    fn batch6_offset_producers_native_units_slots_and_persistence(){
        for id in OFFSET_PRODUCERS.iter().copied().chain([RGB_VECTOR_ID]){
            let g=offset_graph(id);
            let source=&g.nodes[1];
            let decl=port_id(source.definition(),Direction::Output,"offset_buffer").unwrap();
            assert_eq!(decl.slot,source.legacy_output_count());
            assert_eq!(decl.declaration.contract.buffer().payload,BufferPayload::Offset2D);
            assert!(matches!(decl.declaration.binding,Binding::Capture{value_output:"displacement"}));
            let src=check_batch5(&g);
            let mp=manifest(&src);let raw=mp["buffers"][0]["source"].as_str().unwrap();
            let p=source.definition().outputs.iter().position(|p|p.id=="displacement").unwrap();
            assert!(raw.contains(&format!("fragColor=vec4(v{}_p{p},0.0,1.0);",source.id)));
            assert!(src.split_once(MARKER).unwrap().0.contains(").rg"));
        }
        let g=rgb_displacement_graph();let src=check_batch5(&g);
        assert_eq!(manifest(&src)["buffers"].as_array().unwrap().len(),2);
        write_batch5_example(&g,"04_RGB_Driven_Pigment_Warp");
    }
    #[test]
    fn batch6_offsets_share_capture_and_sample_explicit_position(){
        let mut g=offset_graph("screenshaver.coordinates.iterative_polar_feedback_warp_2d");
        let (source,w1,color)=(g.nodes[1].id,g.nodes[2].id,g.nodes[3].id);
        let w2=g.add(VECTOR_DISPLACE_ID,[500.,220.]).unwrap();
        connect(&mut g,source,"offset_buffer",w2,"offset_buffer");
        g.connect(w1,0,w2,0).unwrap();g.connect(w2,0,color,0).unwrap();
        let src=check_batch5(&g);
        assert_eq!(manifest(&src)["buffers"].as_array().unwrap().len(),1);
        assert!(src.contains(&format!("maker_buffer_value_{w2}_1(v{w1}_p0)")));
        // A repeated callable projection must use its own requested XY
        // coordinate, not the terminal fragment's maker_uv.
        let fiber=g.add(super::super::FIBER_OPTIC_ID,[800.,0.]).unwrap();
        g.connect(color,0,fiber,3).unwrap();
        let out=g.nodes[0].id;g.connect(fiber,0,out,0).unwrap();
        let src=check_batch5(&g);
        assert!(src.contains(&format!("maker_buffer_value_{w1}_1(maker_position.xy)")) ||
                src.contains(&format!("maker_buffer_value_{w1}_1((maker_position).xy)")));
        assert_eq!(manifest(&src)["buffers"].as_array().unwrap().len(),1);
    }
    #[test]
    fn batch6_mask_producers_layers_edge_and_text_export(){
        for &id in B6_MASKS {
            let g=mask_graph(id);let n=&g.nodes[1];
            let src=check_batch5(&g);
            let d=port_id(n.definition(),Direction::Output,"mask_buffer").unwrap();
            assert_eq!(d.declaration.contract.buffer().payload,BufferPayload::Mask);
            if [CARDIOID_ID,SPIRO_ID,super::super::FIBER_OPTIC_ID,TONAL_ID].contains(&id){
                assert_eq!(d.slot,n.legacy_output_count()+1);
            }
            let Binding::Capture{value_output}=d.declaration.binding else{panic!("mask output")};
            let i=n.definition().outputs.iter().position(|p|p.id==value_output).unwrap();
            assert!(manifest(&src)["buffers"][0]["source"].as_str().unwrap().contains(&format!("fragColor=vec4(v{}_p{i},0.0,0.0,1.0);",n.id)));
        }
        let g=layer_graph();let src=check_batch5(&g);
        assert_eq!(manifest(&src)["buffers"].as_array().unwrap().len(),4);
        assert!(manifest(&src)["buffers"].as_array().unwrap().iter().any(|b|b["source"].as_str().unwrap().contains("fwidth(v)")));
        write_batch5_example(&g,"05_Buffered_Contour_Inlay");
        let mut text=text_graph();let src=check_batch5(&text);
        let node=text.nodes[2].id;
        assert!(src.contains(&format!("maker_buffer_value_{node}_1(p.xy)")));
        assert!(src.contains(&format!("maker_buffer_value_{node}_2(p.xy)")));
        assert_eq!(manifest(&src)["buffers"].as_array().unwrap().len(),2);
        write_batch5_example(&text,"06_Patterned_3D_Text");
        // Text result also supports native layer composition.
        let out=text.nodes[0].id;
        let blend=text.add(MASK_BLEND_ID,[720.,0.]).unwrap();
        connect(&mut text,node,"rgb_buffer",blend,"rgb_b_buffer");
        connect(&mut text,node,"mask_buffer",blend,"mask_buffer");
        text.connect(blend,0,out,0).unwrap();
        let src=check_batch5(&text);
        assert_eq!(manifest(&src)["buffers"].as_array().unwrap().len(),4);
        let extra=text.add(MASK_EDGE_ID,[530.,240.]).unwrap();
        connect(&mut text,node,"mask_buffer",extra,"mask_buffer");
        let old_slot=slot(&text,blend,Direction::Input,"mask_buffer");
        text.disconnect_input(blend,old_slot);connect(&mut text,extra,"mask_buffer",blend,"mask_buffer");
        assert!(fragment_source(&text).is_err(),"fifth pass must not be admitted");
    }
    #[test]
    fn batch6_contracts_and_legacy_paths_are_distinct(){
        let mut g=mask_graph(SPIRO_ID);
        let (src,blend)=(g.nodes[1].id,g.nodes[2].id);
        let mask_slot=slot(&g,blend,Direction::Input,"mask_buffer");
        assert!(g.connect(src,1,blend,2).is_err(),"ordinary mask and buffer are mutually exclusive");
        g.disconnect_input(blend,mask_slot);
        let old=fragment_source(&g).unwrap();
        let noise=g.add(FBM_ID,[0.,0.]).unwrap();
        let scalar=slot(&g,noise,Direction::Output,"scalar_buffer");
        assert!(g.connect(noise,scalar,blend,mask_slot).is_err());
        let rgb=slot(&g,src,Direction::Output,"rgb_buffer");
        assert!(g.connect(src,rgb,blend,mask_slot).is_err());
        let d=g.add("screenshaver.coordinates.vortex_street_advection_2d",[0.,0.]).unwrap();
        let offset=slot(&g,d,Direction::Output,"offset_buffer");
        assert!(g.connect(d,offset,blend,mask_slot).is_err());
        assert!(port_id(g.node(d).unwrap().definition(),Direction::Output,"velocity_buffer").is_none());
        connect(&mut g,src,"mask_buffer",blend,"mask_buffer");
        g.disconnect_input(blend,mask_slot);
        // Orphan nodes may alter attribution/project metadata, so compare
        // the executable fragment rather than its comment prefix.
        let now=fragment_source(&g).unwrap();
        assert_eq!(old.split_once("void main()").unwrap().1,now.split_once("void main()").unwrap().1);
        // An RGB image stored in a mask blend is a pixel-space layer; it
        // cannot be silently evaluated as a free world-space callable.
        connect(&mut g,src,"mask_buffer",blend,"mask_buffer");
        let fiber=g.add(super::super::FIBER_OPTIC_ID,[650.,0.]).unwrap();
        g.connect(blend,0,fiber,3).unwrap();
        let out=g.nodes[0].id;g.connect(fiber,0,out,0).unwrap();
        assert!(fragment_source(&g).is_err());
    }
    #[test]
    #[ignore = "requires an OpenGL 3.3 context (SDL offscreen or desktop)"]
    fn batch6_native_gl_offsets_masks_and_layering(){
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let a=video.gl_attr();a.set_context_profile(sdl2::video::GLProfile::Core);a.set_context_version(3,3);}
        let win=video.window("Maker offset/mask buffer test",16,16).hidden().opengl().build().unwrap();
        let _context=win.gl_create_context().unwrap();
        gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        let render=|g:&Graph,frames:u32|{
            let mut pixels=Vec::new();
            crate::maker_preview::render_mp4_frames(g,96,72,frames,30,|_,p|{
                assert_eq!(p.len(),96*72*4);assert!(p.chunks_exact(4).all(|c|c[3]==255));
                pixels.push(p.to_vec());Ok(())
            }).unwrap_or_else(|e|panic!("{}: {e}",g.nodes[1].module_id));
            pixels
        };
        for id in OFFSET_PRODUCERS.iter().copied().chain([RGB_VECTOR_ID]){
            let g=offset_graph(id);let frames=if id=="screenshaver.coordinates.iterative_polar_feedback_warp_2d"{3}else{1};
            let p=render(&g,frames);
            if frames==3{assert!(p[0]!=p[1] && p[1]!=p[2],"stale offset buffer");}
            eprintln!("BATCH6_NATIVE_GL offset {id}: {frames} frame(s)");
        }
        for &id in B6_MASKS{
            render(&mask_graph(id),1);
            eprintln!("BATCH6_NATIVE_GL mask {id}: rendered");
        }
        for (label,g) in [("RGB driven displacement",rgb_displacement_graph()),("four pass masked composition",layer_graph()),("text surface projection",text_graph())]{
            let frames=render(&g,1);
            let range=frames[0].chunks_exact(4).map(|p|p[0]).fold((255u8,0u8),|(a,b),v|(a.min(v),b.max(v)));
            assert!(range.1.saturating_sub(range.0)>5,"{label} unexpectedly uniform {range:?}");
            eprintln!("BATCH6_NATIVE_GL {label}: nonuniform rendered image");
        }
        // Verify mask coverage and its interpolation against the equivalent
        // direct mask wire, with no postprocessing or UI color conversion.
        let mask=mask_graph(SECTOR_ID);
        let mut direct_mask=mask.clone();
        let (source,blend)=(direct_mask.nodes[1].id,direct_mask.nodes[2].id);
        let target=slot(&direct_mask,blend,Direction::Input,"mask_buffer");
        direct_mask.disconnect_input(blend,target);
        direct_mask.connect(source,0,blend,2).unwrap();
        let a=render(&mask,1);let b=render(&direct_mask,1);
        let error=a[0].iter().zip(&b[0]).map(|(x,y)|x.abs_diff(*y) as f64).sum::<f64>()/a[0].len() as f64;
        assert!(error<0.5,"mask ordinary vs stored mean byte difference {error}");
        eprintln!("BATCH6_NATIVE_GL mask ordinary vs stored mean byte difference {error:.6}");
        // Actually render the repeated planar callable and the reusable
        // text and layer outputs, not just their generated sources.
        let mut repeated=offset_graph("screenshaver.coordinates.iterative_polar_feedback_warp_2d");
        let color=repeated.nodes[3].id;let out=repeated.nodes[0].id;
        let fiber=repeated.add(super::super::FIBER_OPTIC_ID,[800.,0.]).unwrap();
        repeated.connect(color,0,fiber,3).unwrap();repeated.connect(fiber,0,out,0).unwrap();
        render(&repeated,1);
        eprintln!("BATCH6_NATIVE_GL repeated planar callable: rendered");
        let mut text=text_graph();
        let node=text.nodes[2].id;let out=text.nodes[0].id;
        let blend=text.add(MASK_BLEND_ID,[800.,0.]).unwrap();
        connect(&mut text,node,"rgb_buffer",blend,"rgb_b_buffer");
        connect(&mut text,node,"mask_buffer",blend,"mask_buffer");
        text.connect(blend,0,out,0).unwrap();render(&text,1);
        eprintln!("BATCH6_NATIVE_GL text RGB and mask outputs: rendered");
        let mut chain=mask_graph(SPIRO_ID);
        let blend=chain.nodes[2].id;let out=chain.nodes[0].id;
        let fiber=chain.add(super::super::FIBER_OPTIC_ID,[800.,0.]).unwrap();
        connect(&mut chain,blend,"rgb_buffer",fiber,"tip_buffer");
        chain.connect(fiber,0,out,0).unwrap();render(&chain,1);
        eprintln!("BATCH6_NATIVE_GL masked blend RGB output: rendered");
        let g=offset_diagnostic_graph();
        let mut direct=g.clone();
        let (v,w)=(direct.nodes[1].id,direct.nodes[2].id);
        let slot=slot(&direct,w,Direction::Input,"offset_buffer");
        direct.disconnect_input(w,slot);direct.connect(v,0,w,1).unwrap();
        let buffered=render(&g,1);let ordinary=render(&direct,1);
        let mean=buffered[0].iter().zip(&ordinary[0]).map(|(a,b)|a.abs_diff(*b) as f64).sum::<f64>()/buffered[0].len() as f64;
        assert!(mean<0.5,"signed XY buffered/ordinary pixel mean difference {mean}");
        eprintln!("BATCH6_NATIVE_GL offset ordinary vs stored mean byte difference {mean:.6}");
        // Read the actual planned RGBA32F buffer through the production
        // runtime, proving both signed components and >1.0 are preserved.
        let meta=manifest(&fragment_source(&g).unwrap());
        let diagnostic=format!("#version 330 core\nout vec4 fragColor;\nuniform sampler2D iChannel0;\nvoid main(){{fragColor=texelFetch(iChannel0,ivec2(gl_FragCoord.xy),0);}}\n{MARKER}{meta}\n");
        const VERTEX:&str="#version 330 core\nvoid main(){const vec2 p[3]=vec2[3](vec2(-1,-1),vec2(3,-1),vec2(-1,3));gl_Position=vec4(p[gl_VertexID],0,1);}";
        let (image,mut runtime)=crate::compile_shader::multipass::build(VERTEX,&diagnostic).unwrap();
        unsafe{
            let (mut vao,mut fbo,mut tex)=(0,0,0);
            gl::GenVertexArrays(1,&mut vao);gl::BindVertexArray(vao);
            gl::GenFramebuffers(1,&mut fbo);gl::GenTextures(1,&mut tex);
            gl::BindTexture(gl::TEXTURE_2D,tex);
            gl::TexImage2D(gl::TEXTURE_2D,0,gl::RGBA32F as i32,96,72,0,gl::RGBA,gl::FLOAT,std::ptr::null());
            gl::BindFramebuffer(gl::FRAMEBUFFER,fbo);gl::FramebufferTexture2D(gl::FRAMEBUFFER,gl::COLOR_ATTACHMENT0,gl::TEXTURE_2D,tex,0);
            assert_eq!(gl::CheckFramebufferStatus(gl::FRAMEBUFFER),gl::FRAMEBUFFER_COMPLETE);
            gl::BindTexture(gl::TEXTURE_2D,0);gl::Viewport(0,0,96,72);
            gl::UseProgram(image);
            runtime.as_mut().unwrap().draw_with_speed(image,(96,72),0.0,1.0).unwrap();
            let mut pixels=vec![0f32;96*72*4];
            gl::ReadPixels(0,0,96,72,gl::RGBA,gl::FLOAT,pixels.as_mut_ptr().cast());
            for i in 0..2{
                let (lo,hi)=pixels.chunks_exact(4).map(|p|p[i]).fold((f32::INFINITY,f32::NEG_INFINITY),|(a,b),v|(a.min(v),b.max(v)));
                assert!(lo< -1.0 && hi>1.0,"offset channel {i} range {lo}..{hi}");
                eprintln!("BATCH6_NATIVE_GL offset raw channel {i}: {lo:.4}..{hi:.4}");
            }
            assert!(pixels.chunks_exact(4).all(|p|p.iter().all(|v|v.is_finite()) && p[2].abs()<1e-6 && (p[3]-1.0).abs()<1e-6));
            gl::DeleteProgram(image);gl::DeleteTextures(1,&tex);gl::DeleteFramebuffers(1,&fbo);gl::DeleteVertexArrays(1,&vao);
        }
        drop(runtime);
    }

    const B7_WOVEN:&str="screenshaver.procedural_textures.woven_yarn_fiber_relief_field_2d";
    const B7_CONDENSATION:&str="screenshaver.procedural_textures.condensation_rivulet_lens_field_2d";
    const B7_CAPILLARY:&str="screenshaver.fields.capillary_gravity_wave_field_2d";
    const B7_LIGHTS:&[(&str,&str)]=&[
        (DIRECTIONAL_ID,"color"),(FRESNEL_ID,"color"),(FILM_ID,"modulated_color"),
        (SPECTRAL_ID,"color"),(HARMONIC_LIGHT_ID,"color")
    ];
    fn b7_out(g:&Graph,n:NodeId,name:&str)->usize{
        g.node(n).unwrap().definition().outputs.iter().position(|p|p.id==name).unwrap()
    }
    fn b7_in(g:&Graph,n:NodeId,name:&str)->usize{
        g.node(n).unwrap().definition().inputs.iter().position(|p|p.id==name).unwrap()
    }
    fn b7_normal_graph(producer:&str,light:&str,output:&str)->Graph{
        let (mut g,src)=scene_graph(producer);let out=g.nodes[0].id;
        if producer==HEIGHT_NORMAL_ID{
            let h=g.add(B7_CAPILLARY,[0.,-160.]).unwrap();
            connect(&mut g,h,"height_buffer",src,"height_buffer");
            g.node_mut(src).unwrap().parameters.insert("strength".into(),serde_json::json!(0.12));
        }
        if producer==OPTICAL_GRADIENT_ID{
            let wave=g.add(B7_CAPILLARY,[0.,-160.]).unwrap();
            connect(&mut g,wave,"gradient_buffer",src,"gradient_buffer");
            g.node_mut(src).unwrap().parameters.insert("surface_strength".into(),serde_json::json!(0.12));
        }
        let n=g.add(light,[540.,0.]).unwrap();
        connect(&mut g,src,"normal_buffer",n,"normal_buffer");
        g.connect(n,b7_out(&g,n,output),out,0).unwrap();
        g
    }
    fn b7_gradient_graph(producer:&str)->Graph{
        let (mut g,src)=scene_graph(producer);let out=g.nodes[0].id;
        if producer==HEIGHT_NORMAL_ID{
            let wave=g.add(B7_CAPILLARY,[0.,-160.]).unwrap();
            connect(&mut g,wave,"height_buffer",src,"height_buffer");
        }
        let optical=g.add(OPTICAL_GRADIENT_ID,[500.,0.]).unwrap();
        connect(&mut g,src,"gradient_buffer",optical,"gradient_buffer");
        g.node_mut(optical).unwrap().parameters.insert("displacement_strength".into(),serde_json::json!(0.018));
        g.node_mut(optical).unwrap().parameters.insert("surface_strength".into(),serde_json::json!(0.25));
        let warp=g.add(VECTOR_DISPLACE_ID,[780.,0.]).unwrap();
        connect(&mut g,optical,"offset_buffer",warp,"offset_buffer");
        let color=g.add("screenshaver.color.procedural_sine_rgb",[1040.,0.]).unwrap();
        g.connect(warp,0,color,0).unwrap();g.connect(color,0,out,0).unwrap();
        g.node_mut(out).unwrap().pos=[1300.,0.];
        g
    }
    fn b7_relight_graph()->Graph{
        let mut g=b7_normal_graph(B7_WOVEN,DIRECTIONAL_ID,"color");
        let light=g.nodes[2].id;
        let pigment=g.add("screenshaver.fields.sequential_pigment_drop_field_2d",[240.,220.]).unwrap();
        connect(&mut g,pigment,"rgb_buffer",light,"source_rgb_buffer");
        g.node_mut(g.nodes[0].id).unwrap().pos=[820.,0.];
        g
    }
    fn b7_iridescent_graph()->Graph{
        let mut g=b7_relight_graph();let out=g.nodes[0].id;let normal=g.nodes[1].id;let light=g.nodes[2].id;
        let film=g.add(FILM_ID,[820.,0.]).unwrap();
        connect(&mut g,normal,"normal_buffer",film,"normal_buffer");
        connect(&mut g,light,"rgb_buffer",film,"source_rgb_buffer");
        g.connect(film,b7_out(&g,film,"modulated_color"),out,0).unwrap();
        g.node_mut(out).unwrap().pos=[1100.,0.];
        g
    }
    #[test]
    fn batch7_normal_producers_and_material_consumers_export(){
        for producer in [B7_WOVEN,B7_CONDENSATION,METABALL_ID,HEIGHT_NORMAL_ID,OPTICAL_GRADIENT_ID]{
            let g=b7_normal_graph(producer,DIRECTIONAL_ID,"color");
            let s=check_batch5(&g);let n=&g.nodes[1];
            let port=port_id(n.definition(),Direction::Output,"normal_buffer").unwrap();
            assert_eq!(port.declaration.contract.buffer().payload,BufferPayload::SignedNormal3D);
            let Binding::Capture{value_output}=port.declaration.binding else{panic!("capture")};
            let p=b7_out(&g,n.id,value_output);
            assert!(manifest(&s)["buffers"].as_array().unwrap().iter().any(|b|b["source"].as_str().unwrap().contains(&format!("fragColor=vec4(v{}_p{p},1.0);",n.id))));
            assert!(s.split_once(MARKER).unwrap().0.contains("n*inversesqrt(q):vec3(0.0,0.0,1.0)"));
        }
        for &(light,output) in B7_LIGHTS{
            check_batch5(&b7_normal_graph(B7_WOVEN,light,output));
        }
        let g=b7_relight_graph();
        assert_eq!(manifest(&check_batch5(&g))["buffers"].as_array().unwrap().len(),2);
        write_batch5_example(&g,"08_Buffered_Woven_Pigment_Relief");
        let g=b7_iridescent_graph();
        assert_eq!(manifest(&check_batch5(&g))["buffers"].as_array().unwrap().len(),3);
        // Reuse of the same normal capture across two material stages.
        write_batch5_example(&g,"09_Layered_Iridescent_Woven_Relief");
    }
    #[test]
    fn batch7_gradient_optical_chain_and_position(){
        for source in [HEIGHT_NORMAL_ID,B7_CAPILLARY,RADIAL_GRADIENT_ID,METABALL_ID]{
            let g=b7_gradient_graph(source);let s=check_batch5(&g);let n=&g.nodes[1];
            let d=port_id(n.definition(),Direction::Output,"gradient_buffer").unwrap();
            assert_eq!(d.declaration.contract.buffer().payload,BufferPayload::SurfaceGradient2D);
            let Binding::Capture{value_output}=d.declaration.binding else{panic!("capture")};
            let p=b7_out(&g,n.id,value_output);
            assert!(manifest(&s)["buffers"].as_array().unwrap().iter().any(|b|b["source"].as_str().unwrap().contains(&format!("fragColor=vec4(v{}_p{p},0.0,1.0);",n.id))));
        }
        let mut g=b7_gradient_graph(HEIGHT_NORMAL_ID);
        write_batch5_example(&g,"07_Gradient_Driven_Wave_Refraction");
        let optical=g.nodes.iter().find(|n|n.module_id==OPTICAL_GRADIENT_ID).unwrap().id;
        let offset=g.add(VECTOR_DISPLACE_ID,[300.,-180.]).unwrap();
        g.connect(offset,0,optical,0).unwrap();
        let s=check_batch5(&g);
        assert!(s.contains(&format!("maker_buffer_value_{optical}_1(v{offset}_p0)")));
        // The optical response's mask is also available for a separate image layer.
        let blend=g.add(MASK_BLEND_ID,[800.,200.]).unwrap();let out=g.nodes[0].id;
        connect(&mut g,optical,"mask_buffer",blend,"mask_buffer");
        g.connect(blend,0,out,0).unwrap();
        check_batch5(&g);
    }
    #[test]
    fn batch7_payload_guards_and_ordinary_fallback(){
        let mut g=b7_normal_graph(B7_WOVEN,DIRECTIONAL_ID,"color");
        let (n,light)=(g.nodes[1].id,g.nodes[2].id);
        let normal=slot(&g,n,Direction::Output,"normal_buffer");
        let rgb=slot(&g,n,Direction::Output,"rgb_buffer");
        let target=slot(&g,light,Direction::Input,"normal_buffer");
        let target_rgb=slot(&g,light,Direction::Input,"source_rgb_buffer");
        assert!(g.connect(n,rgb,light,target).is_err());
        assert!(g.connect(n,normal,light,target_rgb).is_err());
        assert!(g.connect(n,b7_out(&g,n,"normal"),light,b7_in(&g,light,"normal")).is_err());
        let mut direct=g.clone();
        direct.disconnect_input(light,target);
        direct.connect(n,b7_out(&direct,n,"normal"),light,b7_in(&direct,light,"normal")).unwrap();
        let s=fragment_source(&direct).unwrap();assert!(!s.contains(MARKER));
        assert!(!s.contains("maker_buffer_value_"));
        let fiber=g.add(super::super::FIBER_OPTIC_ID,[840.,0.]).unwrap();
        g.connect(light,0,fiber,3).unwrap();
        let out=g.nodes[0].id;g.connect(fiber,0,out,0).unwrap();
        assert!(fragment_source(&g).is_err(),"scene sampled normal cannot be a free 3D callable");
        let mut g=b7_gradient_graph(B7_CAPILLARY);
        let (source,optical,warp)=(g.nodes[1].id,g.nodes[2].id,g.nodes[3].id);
        assert!(g.connect(source,slot(&g,source,Direction::Output,"gradient_buffer"),warp,slot(&g,warp,Direction::Input,"offset_buffer")).is_err());
        let o=g.add("screenshaver.coordinates.axially_modulated_coordinate_warp_2d",[0.,0.]).unwrap();
        assert!(g.connect(o,slot(&g,o,Direction::Output,"offset_buffer"),optical,slot(&g,optical,Direction::Input,"gradient_buffer")).is_err());
        for id in ["screenshaver.fields.sdf_raymarch","screenshaver.fields.gerstner_wave_surface_mapping_3d","screenshaver.fields.multioctave_directional_wave_height_field_2d","screenshaver.fields.damped_ripple_field_2d"]{
            assert!(port_id(crate::maker_library::get().module(id).unwrap(),Direction::Output,"normal_buffer").is_none());
        }
    }
    #[test]
    #[ignore = "requires an OpenGL 3.3 context (SDL offscreen or desktop)"]
    fn batch7_native_gl_gradients_and_normals(){
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let a=video.gl_attr();a.set_context_profile(sdl2::video::GLProfile::Core);a.set_context_version(3,3);}
        let win=video.window("Maker normal/gradient test",16,16).hidden().opengl().build().unwrap();
        let _context=win.gl_create_context().unwrap();
        gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        let render=|g:&Graph,frames:u32|{
            let mut v=Vec::new();
            crate::maker_preview::render_mp4_frames(g,96,72,frames,30,|_,p|{
                assert_eq!(p.len(),96*72*4);
                assert!(p.chunks_exact(4).all(|c|c[3]==255));
                v.push(p.to_vec());Ok(())
            }).unwrap_or_else(|e|panic!("{}: {e}",g.nodes[1].module_id));
            v
        };
        for n in [B7_WOVEN,B7_CONDENSATION,METABALL_ID,HEIGHT_NORMAL_ID,OPTICAL_GRADIENT_ID]{
            render(&b7_normal_graph(n,DIRECTIONAL_ID,"color"),1);
            eprintln!("BATCH7_NATIVE_GL normal {n}: rendered");
        }
        for &(id,output) in B7_LIGHTS{
            render(&b7_normal_graph(B7_WOVEN,id,output),1);
            eprintln!("BATCH7_NATIVE_GL material {id}: rendered");
        }
        for id in [HEIGHT_NORMAL_ID,B7_CAPILLARY,RADIAL_GRADIENT_ID,METABALL_ID]{
            let frames=render(&b7_gradient_graph(id),3);
            assert_ne!(frames[0],frames[1],"stale gradient {id}");
            assert_ne!(frames[1],frames[2],"stale gradient {id}");
            eprintln!("BATCH7_NATIVE_GL animated gradient {id}: 3 frames");
        }
        for (label,g) in [("relief",b7_relight_graph()),("iridescent",b7_iridescent_graph())]{
            let v=render(&g,1);let (lo,hi)=v[0].chunks_exact(4).map(|p|p[0]).fold((255u8,0u8),|(a,b),x|(a.min(x),b.max(x)));
            assert!(hi.saturating_sub(lo)>5,"uniform {label}");
            eprintln!("BATCH7_NATIVE_GL {label}: nonuniform");
        }
        let g=b7_normal_graph(B7_WOVEN,DIRECTIONAL_ID,"color");
        let mut d=g.clone();let (n,l)=(d.nodes[1].id,d.nodes[2].id);
        let port=slot(&d,l,Direction::Input,"normal_buffer");d.disconnect_input(l,port);
        d.connect(n,b7_out(&d,n,"normal"),l,b7_in(&d,l,"normal")).unwrap();
        let a=render(&g,1);let b=render(&d,1);
        let diff=a[0].iter().zip(&b[0]).map(|(a,b)|a.abs_diff(*b) as f64).sum::<f64>()/a[0].len() as f64;
        assert!(diff<0.5,"normal pixel mean {diff}");
        eprintln!("BATCH7_NATIVE_GL ordinary vs stored mean byte difference {diff:.6}");
        // Read raw physical capture using production native runtime. Use a
        // single gradient sampler (not the offset output) for the gradient case.
        let mut grad=b7_gradient_graph(B7_CAPILLARY);
        let optical=grad.nodes[2].id;let out=grad.nodes[0].id;
        let color=grad.add("screenshaver.color.cosine_palette",[800.,0.]).unwrap();
        grad.connect(optical,b7_out(&grad,optical,"slope_magnitude"),color,0).unwrap();grad.connect(color,0,out,0).unwrap();
        const VERTEX:&str="#version 330 core\nvoid main(){const vec2 p[3]=vec2[3](vec2(-1,-1),vec2(3,-1),vec2(-1,3));gl_Position=vec4(p[gl_VertexID],0,1);}";
        for (graph,normal) in [(&g,true),(&grad,false)]{
            let meta=manifest(&fragment_source(graph).unwrap());
            assert_eq!(meta["buffers"].as_array().unwrap().len(),1);
            let diagnostic=format!("#version 330 core\nout vec4 fragColor;\nuniform sampler2D iChannel0;\nvoid main(){{fragColor=texelFetch(iChannel0,ivec2(gl_FragCoord.xy),0);}}\n{MARKER}{meta}\n");
            let mut diagnostics=vec![(false,diagnostic)];
            if normal {
                // Sample between pixels using the actual compiler-emitted
                // normal reader. Alpha records the unnormalized sample length
                // so the test proves interpolation actually changed it.
                let src=fragment_source(graph).unwrap();
                let reader=value_sampler_name(l,b7_in(graph,l,"normal"));
                let wrapper=src.lines().find(|line|line.starts_with(&format!("vec3 {reader}("))).unwrap();
                diagnostics.push((true,format!("#version 330 core\nout vec4 fragColor;\nuniform sampler2D iChannel0;\n{wrapper}\nvoid main(){{vec2 size=vec2(textureSize(iChannel0,0));vec2 xy=gl_FragCoord.xy+vec2(0.5);vec2 p=(xy-0.5*size)/size.y;fragColor=vec4({reader}(p),length(texture(iChannel0,xy/size).rgb));}}\n{MARKER}{meta}\n")));
            }
            for (interpolated,diagnostic) in diagnostics {
            let (image,mut runtime)=crate::compile_shader::multipass::build(VERTEX,&diagnostic).unwrap();
            unsafe{
                let (mut vao,mut fbo,mut tex)=(0,0,0);
                gl::GenVertexArrays(1,&mut vao);gl::BindVertexArray(vao);
                gl::GenFramebuffers(1,&mut fbo);gl::GenTextures(1,&mut tex);gl::BindTexture(gl::TEXTURE_2D,tex);
                gl::TexImage2D(gl::TEXTURE_2D,0,gl::RGBA32F as i32,96,72,0,gl::RGBA,gl::FLOAT,std::ptr::null());
                gl::BindFramebuffer(gl::FRAMEBUFFER,fbo);gl::FramebufferTexture2D(gl::FRAMEBUFFER,gl::COLOR_ATTACHMENT0,gl::TEXTURE_2D,tex,0);
                assert_eq!(gl::CheckFramebufferStatus(gl::FRAMEBUFFER),gl::FRAMEBUFFER_COMPLETE);
                gl::BindTexture(gl::TEXTURE_2D,0);gl::Viewport(0,0,96,72);gl::UseProgram(image);
                runtime.as_mut().unwrap().draw_with_speed(image,(96,72),0.0,1.0).unwrap();
                let mut p=vec![0f32;96*72*4];gl::ReadPixels(0,0,96,72,gl::RGBA,gl::FLOAT,p.as_mut_ptr().cast());
                if interpolated {
                    assert!(p.chunks_exact(4).any(|p|p[3]<0.99),"test did not exercise shortened interpolated normals");
                    assert!(p.chunks_exact(4).all(|p|p.iter().all(|v|v.is_finite()) && p[2]>0.0 &&
                        (p[0]*p[0]+p[1]*p[1]+p[2]*p[2]-1.0).abs()<1e-5));
                    eprintln!("BATCH7_NATIVE_GL half-texel signed normal samples renormalized");
                }else{
                for i in 0..2{
                    let (lo,hi)=p.chunks_exact(4).map(|p|p[i]).fold((f32::INFINITY,f32::NEG_INFINITY),|(a,b),x|(a.min(x),b.max(x)));
                    let threshold=if normal{0.01}else{1.0};assert!(lo< -threshold&&hi>threshold,"signed normal={normal}, channel {i}: {lo}..{hi}");
                    eprintln!("BATCH7_NATIVE_GL normal={normal} raw channel {i}: {lo:.5}..{hi:.5}");
                }
                assert!(p.chunks_exact(4).all(|p|p.iter().all(|v|v.is_finite())&&(p[3]-1.0).abs()<1e-6&&
                    if normal{p[2]>0.0 && (p[0]*p[0]+p[1]*p[1]+p[2]*p[2]-1.0).abs()<1e-5}else{p[2].abs()<1e-6}));
                }
                gl::DeleteProgram(image);gl::DeleteTextures(1,&tex);gl::DeleteFramebuffers(1,&fbo);gl::DeleteVertexArrays(1,&vao);
            }
            drop(runtime);
            }
        }
    }

    const B8_SINE:&str="screenshaver.color.procedural_sine_rgb";
    const B8_CYMATIC:&str="screenshaver.dynamics.cymatic_resonance_mandala_2d";
    const B8_MOSAIC:&str="screenshaver.patterns.mosaic_tiling_field_2d";
    const B8_PIGMENT:&str="screenshaver.fields.sequential_pigment_drop_field_2d";
    const B8_MARBLE:&str="screenshaver.coordinates.marbling_tine_and_comb_warp_2d";
    const B8_VORTEX:&str="screenshaver.coordinates.vortex_street_advection_2d";
    const B8_ANGULAR:&str="screenshaver.coordinates.radially_modulated_angular_warp_2d";

    fn b8_direct_rgb(id:&str)->Graph{
        let (mut g,source)=scene_graph(id);let out=g.nodes[0].id;
        connect(&mut g,source,"rgb_buffer",out,"rgb_buffer");
        g
    }
    fn b8_warp_graph(producer:&str,warp:&str)->Graph{
        let (mut g,source)=scene_graph(producer);let out=g.nodes[0].id;
        let w=g.add(warp,[320.,0.]).unwrap();
        connect(&mut g,source,"rgb_buffer",w,WARP_SOURCE_PORT);
        connect(&mut g,w,WARP_OUTPUT_PORT,out,"rgb_buffer");
        g.node_mut(source).unwrap().pos=[0.,0.];
        g.node_mut(out).unwrap().pos=[640.,0.];
        g
    }
    fn b8_optical_graph()->Graph{
        let mut g=b8_warp_graph(B8_MOSAIC,OPTICAL_GRADIENT_ID);
        let optical=g.nodes[2].id;let wave=g.add(B7_CAPILLARY,[0.,250.]).unwrap();
        connect(&mut g,wave,"gradient_buffer",optical,"gradient_buffer");
        let p=&mut g.node_mut(optical).unwrap().parameters;
        p.insert("displacement_strength".into(),serde_json::json!(0.012));
        p.insert("surface_strength".into(),serde_json::json!(0.25));
        g
    }
    fn b8_pigment_graph()->Graph{
        let mut g=b8_warp_graph(B8_PIGMENT,B8_MARBLE);let out=g.nodes[0].id;let w=g.nodes[2].id;
        let v=g.add(B8_VORTEX,[640.,0.]).unwrap();
        connect(&mut g,w,WARP_OUTPUT_PORT,v,WARP_SOURCE_PORT);
        connect(&mut g,v,WARP_OUTPUT_PORT,out,"rgb_buffer");
        g.node_mut(w).unwrap().parameters.insert("speed".into(),serde_json::json!(0.15));
        g.node_mut(out).unwrap().pos=[960.,0.];g
    }
    fn b8_shift_graph(dx:f64)->Graph{
        let mut g=b8_warp_graph(B8_SINE,VECTOR_DISPLACE_ID);let w=g.nodes[2].id;
        let vector=g.add(RGB_VECTOR_ID,[0.,220.]).unwrap();
        // Default color .5 and x coefficient 1 make this a constant planar shift.
        g.node_mut(vector).unwrap().parameters.insert("x_bias".into(),serde_json::json!(-0.5+dx));
        g.connect(vector,0,w,1).unwrap();
        g
    }
    fn b8_shared_offset_graph()->Graph{
        let mut g=b8_warp_graph(B8_PIGMENT,B8_MARBLE);let out=g.nodes[0].id;let w=g.nodes[2].id;
        let v=g.add(VECTOR_DISPLACE_ID,[640.,0.]).unwrap();
        connect(&mut g,w,WARP_OUTPUT_PORT,v,WARP_SOURCE_PORT);
        connect(&mut g,w,"offset_buffer",v,"offset_buffer");
        connect(&mut g,v,WARP_OUTPUT_PORT,out,"rgb_buffer");
        g
    }
    #[test]
    fn batch8_audited_spatial_rgb_producers_and_warps(){
        for &id in B8_RGB_PRODUCERS{
            let g=b8_direct_rgb(id);let s=check_batch5(&g);
            assert_eq!(manifest(&s)["buffers"].as_array().unwrap().len(),1);
            assert!(s.split_once(MARKER).unwrap().0.contains("fragColor=vec4(clamp(maker_buffer_value_"));
        }
        for (id,ports) in IMAGE_WARP_PORTS.iter().map(|(id,p)|(*id,*p)).chain([(VECTOR_DISPLACE_ID,VECTOR_DISPLACE_PORTS),(OPTICAL_GRADIENT_ID,OPTICAL_GRADIENT_PORTS)]){
            let g=b8_warp_graph(B8_SINE,id);let n=&g.nodes[2];
            let input=port_id(n.definition(),Direction::Input,WARP_SOURCE_PORT).unwrap();
            let output=port_id(n.definition(),Direction::Output,WARP_OUTPUT_PORT).unwrap();
            assert_eq!(output.slot,n.legacy_output_count()+ports.iter().filter(|p|matches!(p.binding,Binding::Capture{..})).count());
            assert_eq!(input.slot,n.legacy_input_count()+ports.iter().filter(|p|matches!(p.binding,Binding::Sample{timing:FrameRead::Current,..})).count());
            if port_id(n.definition(),Direction::Output,"offset_buffer").is_some(){
                assert_eq!(port_id(n.definition(),Direction::Output,"offset_buffer").unwrap().slot,n.legacy_output_count());
            }
            let Binding::WarpedRgb{coordinate_output}=output.declaration.binding else{panic!("warped RGB binding")};
            let coord=b7_out(&g,n.id,coordinate_output);
            let s=check_batch5(&g);let mp=manifest(&s);let passes=mp["buffers"].as_array().unwrap();
            assert_eq!(passes.len(),2);
            let raw=passes[1]["source"].as_str().unwrap();
            assert!(raw.contains(&format!("vec2 p=v{}_p{coord};",n.id)));
            assert!(raw.contains("texture(iChannel0, clamp(p * (float(textureSize(iChannel0,0).y)"));
            assert!(raw.contains("any(isnan(p))||any(isinf(p))"));
            assert!(raw.contains("vec2(1.0))).rgb,1.0)"));
            assert_eq!(passes[1]["channels"][0]["buffer"],0);
            assert_eq!(mp["image"][0]["buffer"],1);
        }
        let g=b8_warp_graph(B8_CYMATIC,B8_ANGULAR);
        write_batch5_example(&g,"10_Buffered_Cymatic_Angular_Warp");
        let g=b8_optical_graph();
        assert_eq!(manifest(&check_batch5(&g))["buffers"].as_array().unwrap().len(),3);
        write_batch5_example(&g,"11_Gradient_Refracted_Mosaic_Image");
        let g=b8_pigment_graph();
        assert_eq!(manifest(&check_batch5(&g))["buffers"].as_array().unwrap().len(),3);
        write_batch5_example(&g,"12_Sequential_Marbled_Vortex_Image");
    }
    #[test]
    fn batch8_buffer_reuse_independent_offset_capture_and_budget(){
        let g=b8_shared_offset_graph();let s=check_batch5(&g);let mp=manifest(&s);
        let passes=mp["buffers"].as_array().unwrap();
        assert_eq!(passes.len(),4);
        let offset=passes.iter().find(|p|p["source"].as_str().unwrap().contains("fragColor=vec4(v3_p1,0.0,1.0);")).unwrap();
        assert!(offset["channels"].as_array().unwrap().iter().all(|c|c.is_null()),"legacy offset capture must not read the image");
        let mut g=b8_warp_graph(B8_SINE,B8_MARBLE);
        let (source,first,out)=(g.nodes[1].id,g.nodes[2].id,g.nodes[0].id);
        let second=g.add(B8_ANGULAR,[320.,220.]).unwrap();
        let blend=g.add(MASK_BLEND_ID,[640.,0.]).unwrap();
        connect(&mut g,source,"rgb_buffer",second,WARP_SOURCE_PORT);
        connect(&mut g,first,WARP_OUTPUT_PORT,blend,"rgb_a_buffer");
        connect(&mut g,second,WARP_OUTPUT_PORT,blend,"rgb_b_buffer");
        g.disconnect_input(out,slot(&g,out,Direction::Input,"rgb_buffer"));
        g.connect(blend,0,out,0).unwrap();
        let mp=manifest(&check_batch5(&g));let passes=mp["buffers"].as_array().unwrap();
        assert_eq!(passes.len(),3,"one capture reused by two warped images");
        assert_eq!(passes[1]["channels"][0]["buffer"],0);
        assert_eq!(passes[2]["channels"][0]["buffer"],0);
        let mut g=b8_pigment_graph();let out=g.nodes[0].id;let v=g.nodes[3].id;
        let a=g.add(B8_ANGULAR,[900.,0.]).unwrap();
        connect(&mut g,v,WARP_OUTPUT_PORT,a,WARP_SOURCE_PORT);connect(&mut g,a,WARP_OUTPUT_PORT,out,"rgb_buffer");
        assert_eq!(manifest(&check_batch5(&g))["buffers"].as_array().unwrap().len(),4);
        let b=g.add(VECTOR_DISPLACE_ID,[1200.,0.]).unwrap();
        connect(&mut g,a,WARP_OUTPUT_PORT,b,WARP_SOURCE_PORT);connect(&mut g,b,WARP_OUTPUT_PORT,out,"rgb_buffer");
        assert!(fragment_source(&g).is_err(),"fifth capture must be rejected");
    }
    #[test]
    fn batch8_incomplete_paths_exact_types_and_terminal_fallback(){
        let mut g=b8_warp_graph(B8_SINE,VECTOR_DISPLACE_ID);let (src,w,out)=(g.nodes[1].id,g.nodes[2].id,g.nodes[0].id);
        let offset=g.add(RGB_VECTOR_ID,[0.,180.]).unwrap();
        let source=slot(&g,w,Direction::Input,WARP_SOURCE_PORT);
        let target=slot(&g,out,Direction::Input,"rgb_buffer");
        assert_eq!(target,1);
        assert!(g.connect(offset,slot(&g,offset,Direction::Output,"offset_buffer"),w,source).is_err());
        assert!(g.connect(src,0,out,0).is_err(),"ordinary Color is mutually exclusive with RGB Buffer");
        g.disconnect_input(w,source);
        assert!(g.validate_renderable().is_err());
        assert!(fragment_source(&g).is_err());
        connect(&mut g,src,"rgb_buffer",w,WARP_SOURCE_PORT);
        g.disconnect_input(out,target);
        let sine=g.add(B8_SINE,[640.,0.]).unwrap();
        g.connect(w,0,sine,0).unwrap();g.connect(sine,0,out,0).unwrap();
        assert!(g.validate_renderable().is_err(),"source without a reachable warped result must be explicit");
        g.disconnect_input(w,source);
        let ordinary=fragment_source(&g).unwrap();
        assert!(!ordinary.contains(MARKER));
        assert!(!ordinary.contains("Warped RGB Buffer"));
        assert!(g.connect(src,slot(&g,src,Direction::Output,"rgb_buffer"),out,target).is_err());
        // Scene-pair capture RGB can be presented directly; alpha remains
        // packed depth, not transparency.
        let s=check_batch5(&b8_direct_rgb(ENCLOSURE_ID));
        assert!(s.split_once(MARKER).unwrap().0.contains(").rgb"));
    }
    #[test]
    #[ignore = "requires an OpenGL 3.3 context (SDL offscreen or desktop)"]
    fn batch8_native_gl_spatial_image_sampling(){
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let a=video.gl_attr();a.set_context_profile(sdl2::video::GLProfile::Core);a.set_context_version(3,3);}
        let win=video.window("Maker spatial image sampling",16,16).hidden().opengl().build().unwrap();
        let _context=win.gl_create_context().unwrap();
        gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        let render=|g:&Graph,frames:u32|{
            let mut v=Vec::new();
            crate::maker_preview::render_mp4_frames(g,96,72,frames,30,|_,p|{
                assert_eq!(p.len(),96*72*4);assert!(p.chunks_exact(4).all(|c|c[3]==255));v.push(p.to_vec());Ok(())
            }).unwrap_or_else(|e|panic!("{:?}: {e}",g.nodes.iter().map(|n|n.module_id.as_str()).collect::<Vec<_>>()));
            v
        };
        for &id in B8_RGB_PRODUCERS{render(&b8_direct_rgb(id),1);eprintln!("BATCH8_NATIVE_GL RGB {id}: rendered");}
        for id in IMAGE_WARP_PORTS.iter().map(|(id,_)|*id).chain([VECTOR_DISPLACE_ID,OPTICAL_GRADIENT_ID]){
            render(&b8_warp_graph(B8_SINE,id),1);eprintln!("BATCH8_NATIVE_GL warp {id}: rendered");
        }
        for (label,g) in [("cymatic angular warp",b8_warp_graph(B8_CYMATIC,B8_ANGULAR)),("gradient-refraction mosaic",b8_optical_graph()),("marble and vortex chain",b8_pigment_graph()),("independent offset and RGB",b8_shared_offset_graph())]{
            let f=render(&g,3);
            let (lo,hi)=f[0].chunks_exact(4).map(|p|p[0]).fold((255u8,0u8),|(a,b),x|(a.min(x),b.max(x)));
            assert!(hi.saturating_sub(lo)>5,"uniform {label}");
            if label!="independent offset and RGB"{assert_ne!(f[0],f[1],"stale {label}");assert_ne!(f[1],f[2],"stale {label}");}
            eprintln!("BATCH8_NATIVE_GL {label}: 3 nonuniform frames");
        }
        // Actual native image pixels: compare direct, identity stored, and
        // exact +/-5-pixel translations. Verify clamp at both image edges.
        let mut ordinary=b8_direct_rgb(B8_SINE);let (source,out)=(ordinary.nodes[1].id,ordinary.nodes[0].id);
        ordinary.disconnect_input(out,slot(&ordinary,out,Direction::Input,"rgb_buffer"));ordinary.connect(source,0,out,0).unwrap();
        let original=render(&ordinary,1);
        let direct=render(&b8_direct_rgb(B8_SINE),1);
        let identity=render(&b8_warp_graph(B8_SINE,VECTOR_DISPLACE_ID),1);
        for (name,pixels) in [("direct RGB",direct),("identity warp",identity)]{
            let mean=original[0].iter().zip(&pixels[0]).map(|(x,y)|x.abs_diff(*y) as f64).sum::<f64>()/original[0].len() as f64;
            assert!(mean<0.5,"{name} mean byte difference {mean}");
            eprintln!("BATCH8_NATIVE_GL {name} mean byte difference {mean:.6}");
        }
        for shift in [-5i32,5]{
            let shifted=render(&b8_shift_graph(shift as f64/72.0),1);
            let mut sum=0f64;
            for y in 0..72usize{for x in 0..96usize{
                let src=(96*y+(x as i32+shift).clamp(0,95) as usize)*4;
                let dst=(96*y+x)*4;
                for ch in 0..4{sum+=original[0][src+ch].abs_diff(shifted[0][dst+ch]) as f64;}
            }}
            let mean=sum/(96.*72.*4.);
            assert!(mean<0.5,"signed pixel shift {shift}, mean error {mean}");
            eprintln!("BATCH8_NATIVE_GL {shift:+} pixel X shift with edge clamp mean error {mean:.6}");
        }
        // Prove RGB values are not converted or clamped between the two
        // captures. Substitute a raw texture diagnostic only for Image.
        let mut g=b8_shift_graph(5.0/72.0);
        let p=&mut g.nodes[1].parameters;
        p.insert("channel_mode".into(),serde_json::json!(1));
        p.insert("wave_response".into(),serde_json::json!(0));
        p.insert("frequency".into(),serde_json::json!(9.0));
        p.insert("brightness".into(),serde_json::json!(2.0));
        let meta=manifest(&fragment_source(&g).unwrap());
        let diagnostic=format!("#version 330 core\nout vec4 fragColor;\nuniform sampler2D iChannel0;\nvoid main(){{fragColor=texelFetch(iChannel0,ivec2(gl_FragCoord.xy),0);}}\n{MARKER}{meta}\n");
        const VERTEX:&str="#version 330 core\nvoid main(){const vec2 p[3]=vec2[3](vec2(-1,-1),vec2(3,-1),vec2(-1,3));gl_Position=vec4(p[gl_VertexID],0,1);}";
        let (image,mut runtime)=crate::compile_shader::multipass::build(VERTEX,&diagnostic).unwrap();
        unsafe{
            let (mut vao,mut fbo,mut tex)=(0,0,0);
            gl::GenVertexArrays(1,&mut vao);gl::BindVertexArray(vao);
            gl::GenFramebuffers(1,&mut fbo);gl::GenTextures(1,&mut tex);gl::BindTexture(gl::TEXTURE_2D,tex);
            gl::TexImage2D(gl::TEXTURE_2D,0,gl::RGBA32F as i32,96,72,0,gl::RGBA,gl::FLOAT,std::ptr::null());
            gl::BindFramebuffer(gl::FRAMEBUFFER,fbo);gl::FramebufferTexture2D(gl::FRAMEBUFFER,gl::COLOR_ATTACHMENT0,gl::TEXTURE_2D,tex,0);
            assert_eq!(gl::CheckFramebufferStatus(gl::FRAMEBUFFER),gl::FRAMEBUFFER_COMPLETE);
            gl::BindTexture(gl::TEXTURE_2D,0);gl::Viewport(0,0,96,72);gl::UseProgram(image);
            runtime.as_mut().unwrap().draw_with_speed(image,(96,72),0.0,1.0).unwrap();
            let mut p=vec![0f32;96*72*4];gl::ReadPixels(0,0,96,72,gl::RGBA,gl::FLOAT,p.as_mut_ptr().cast());
            assert!(p.chunks_exact(4).all(|p|p.iter().all(|x|x.is_finite())&&(p[3]-1.0).abs()<1e-6));
            for ch in 0..3{
                let (lo,hi)=p.chunks_exact(4).map(|p|p[ch]).fold((f32::INFINITY,f32::NEG_INFINITY),|(a,b),v|(a.min(v),b.max(v)));
                assert!(lo< -1.0&&hi>1.0,"raw warped RGB {ch} {lo}..{hi}");
                eprintln!("BATCH8_NATIVE_GL raw warped RGB channel {ch}: {lo:.5}..{hi:.5}");
            }
            gl::DeleteProgram(image);gl::DeleteTextures(1,&tex);gl::DeleteFramebuffers(1,&fbo);gl::DeleteVertexArrays(1,&vao);
        }
        drop(runtime);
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
    // Inject current color into a persistent image, resampling the completed
    // preceding tick through an existing coordinate transform. No private
    // emitter buffers or extra adapter modules are needed.
    fn b10_loop(warp:&str,source:&str,retention:f64)->Graph{
        let (mut g,emitter)=scene_graph(source);let out=g.nodes[0].id;
        let w=g.add(warp,[330.,200.]).unwrap();
        let blend=g.add(MASK_BLEND_ID,[640.,0.]).unwrap();
        let mask=g.add("screenshaver.math.scalar_response_shaping",[0.,240.]).unwrap();
        let n=g.node_mut(mask).unwrap();
        n.parameters.insert("gain".into(),serde_json::json!(0.0));
        n.parameters.insert("bias".into(),serde_json::json!(retention));
        g.connect(mask,0,blend,2).unwrap();
        g.connect(emitter,0,blend,0).unwrap();
        connect(&mut g,w,WARP_OUTPUT_PORT,blend,"rgb_b_buffer");
        connect(&mut g,blend,"rgb_buffer",w,PREVIOUS_SOURCE_PORT);
        connect(&mut g,blend,"rgb_buffer",out,"rgb_buffer");
        g.node_mut(out).unwrap().pos=[980.,0.];
        g
    }
    #[test]
    fn batch10_explicit_previous_ports_cycles_and_replayable_projects(){
        for warp in [VECTOR_DISPLACE_ID,B8_VORTEX,"screenshaver.coordinates.product_harmonic_coordinate_warp_2d",
            "screenshaver.coordinates.radial_vortex_warp","screenshaver.coordinates.cross_axis_sine_warp"]{
            let g=b10_loop(warp,B8_SINE,0.8);
            let w=g.nodes[2].id;let blend=g.nodes[3].id;
            let current=slot(&g,w,Direction::Input,WARP_SOURCE_PORT);
            let delayed=slot(&g,w,Direction::Input,PREVIOUS_SOURCE_PORT);
            assert_eq!(delayed,current+1);
            assert_eq!(paired_input(g.node(w).unwrap().definition(),current),Some(delayed));
            let previous=g.input_connection(w,delayed).unwrap();
            assert!(is_previous_edge(&g,&previous));
            assert_eq!(connection_read(&g,previous).unwrap().key.timing,FrameRead::Previous);
            let mut bad=g.clone();
            assert!(bad.connect(blend,previous.from_port,w,current).is_err()); // both inputs occupied
            bad.disconnect_input(w,delayed);
            assert!(bad.connect(blend,previous.from_port,w,current).is_err()); // current-only cycle
            assert!(fragment_source(&bad).is_err()); // incomplete image source
            let output=slot(&g,w,Direction::Output,WARP_OUTPUT_PORT);
            assert!(bad.connect(w,output,w,current).is_err());
            bad.connect(w,output,w,delayed).unwrap(); // valid delayed self-edge
            assert!(fragment_source(&bad).is_ok());
            assert!(g.orphan_ids().is_empty());
            let s=check_batch5(&g);let mp=manifest(&s);
            assert_eq!(mp["spatial"],false);
            assert_eq!(mp["temporal"],true);
            let passes=mp["buffers"].as_array().unwrap();
            assert_eq!(passes.len(),2);
            assert_eq!(passes[0]["channels"][0]["previous"],true);
            assert_eq!(passes[0]["channels"][0]["buffer"],1);
            assert_eq!(passes[1]["channels"][0]["previous"],false);
            assert_eq!(passes[1]["channels"][0]["buffer"],0);
            assert!(validate_size(&g,3840,2160).is_err());
            assert!(crate::maker::candidate_complexity_gate(&s).is_ok());
            assert!(crate::maker_ui::candidate_admission(&g).is_err()); // stateful discovery deferred
            assert!(fragment_source_for_export(&g,"",ExportFormat::Isf).is_err());
            assert!(fragment_source_for_export(&g,"",ExportFormat::Sandbox).is_err());
            let mut reverse=g.clone();reverse.connections.reverse();
            assert_eq!(manifest(&fragment_source(&reverse).unwrap()),mp); // attribution records retain connection order
            let saved=crate::maker::graph_to_wire(&g);
            assert_eq!(crate::maker::graph_from_wire(&saved).unwrap().connections,g.connections);
        }
        let mut g=b10_loop("screenshaver.coordinates.radial_vortex_warp",B8_CYMATIC,0.90);
        g.node_mut(g.nodes[2].id).unwrap().parameters.insert("strength".into(),serde_json::json!(0.15));
        write_batch5_example(&g,"13_Cymatic_Vortex_Feedback");
        let mut g=b10_loop("screenshaver.coordinates.cross_axis_sine_warp",B8_PIGMENT,0.86);
        let w=g.nodes[2].id;
        for p in &mut g.node_mut(w).unwrap().parameters { if p.0.contains("amplitude"){*p.1=serde_json::json!(0.018);} }
        write_batch5_example(&g,"14_Pigment_Echo_Feedback");
    }

    #[test]
    #[ignore="requires an offscreen OpenGL context"]
    fn batch10_native_gl_temporal_fixed_tick_and_mp4(){
        let _=crate::maker_library::initialize();
        let g=b10_loop(VECTOR_DISPLACE_ID,B8_SINE,0.8);
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let attr=video.gl_attr();attr.set_context_profile(sdl2::video::GLProfile::Core);attr.set_context_version(3,3);}
        let win=video.window("Maker temporal test",96,72).hidden().opengl().build().unwrap();
        let _context=win.gl_create_context().unwrap();
        gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        let render=|fps:u32,count:u32|{
            let mut result=Vec::new();
            crate::maker_preview::render_mp4_frames(&g,96,72,count,fps,|_,p|{result.push(p.to_vec());Ok(())}).unwrap();
            result
        };
        let a=render(30,31);let b=render(60,61);let again=render(30,31);
        assert_eq!(a,again,"fresh state must replay exactly");
        assert_eq!(a[0],b[0]);assert_eq!(a[1],b[2]);assert_eq!(a[30],b[60]);
        assert_eq!(b[0],b[1],"same completed tick must not advance");
        assert_ne!(a[0],a[1],"feedback must evolve");
        let mut count=0;
        for (x,y) in a[0].chunks_exact(4).zip(a[1].chunks_exact(4)){
            if x[0]>10 && x[0]<130 {assert!((f32::from(y[0])-1.8*f32::from(x[0])).abs()<3.0);count+=1;}
        }
        assert!(count>100,"test must cover actual recurrent pixels");
        eprintln!("BATCH10_NATIVE_GL deterministic 30/60 fps replay; exact preceding-tick recurrence; {count} pixels");
        for warp in [B8_VORTEX,"screenshaver.coordinates.product_harmonic_coordinate_warp_2d",
            "screenshaver.coordinates.radial_vortex_warp","screenshaver.coordinates.cross_axis_sine_warp"] {
            let graph=b10_loop(warp,B8_CYMATIC,0.8);
            let mut frames=Vec::new();
            crate::maker_preview::render_mp4_frames(&graph,96,72,4,30,|_,p|{frames.push(p.to_vec());Ok(())}).unwrap();
            assert_ne!(frames[0],frames[3]);assert!(frames[3].chunks_exact(4).any(|p|p[..3].iter().any(|&v|v>10)));
            eprintln!("BATCH10_NATIVE_GL {warp}: four frames");
        }
        // Direct renderer validates pause, rewind, resize, clean fork and
        // exact preceding-frame versions using the same exported manifest.
        const VERTEX:&str="#version 330 core\nvoid main(){const vec2 p[3]=vec2[3](vec2(-1,-1),vec2(3,-1),vec2(-1,3));gl_Position=vec4(p[gl_VertexID],0,1);}";
        let src=fragment_source(&g).unwrap();
        let (image,mut rt)=crate::compile_shader::multipass::build(VERTEX,&src).unwrap();
        let rt=rt.as_mut().unwrap();
        unsafe{
            let(mut vao,mut fbo,mut tex)=(0,0,0);
            gl::GenVertexArrays(1,&mut vao);gl::BindVertexArray(vao);
            gl::GenFramebuffers(1,&mut fbo);gl::GenTextures(1,&mut tex);
            let setup=|w,h|{
                gl::ActiveTexture(gl::TEXTURE0);gl::BindTexture(gl::TEXTURE_2D,tex);
                gl::TexImage2D(gl::TEXTURE_2D,0,gl::RGBA8 as i32,w,h,0,gl::RGBA,gl::UNSIGNED_BYTE,std::ptr::null());
                gl::BindFramebuffer(gl::FRAMEBUFFER,fbo);
                gl::FramebufferTexture2D(gl::FRAMEBUFFER,gl::COLOR_ATTACHMENT0,gl::TEXTURE_2D,tex,0);
                assert_eq!(gl::CheckFramebufferStatus(gl::FRAMEBUFFER),gl::FRAMEBUFFER_COMPLETE);
                gl::BindTexture(gl::TEXTURE_2D,0);gl::Viewport(0,0,w,h);
            };
            let pixels=|w:i32,h:i32|{
                let mut p=vec![0u8;(w*h*4) as usize];gl::ReadPixels(0,0,w,h,gl::RGBA,gl::UNSIGNED_BYTE,p.as_mut_ptr().cast());p
            };
            setup(96,72);rt.draw(image,(96,72),0.0).unwrap();let first=pixels(96,72);
            rt.draw(image,(96,72),1.0/30.0).unwrap();let second=pixels(96,72);assert_ne!(first,second);
            rt.draw_with_speed(image,(96,72),1.0/30.0,0.0).unwrap();assert_eq!(pixels(96,72),second);
            let mut fork=rt.fork().unwrap();fork.draw(image,(96,72),0.0).unwrap();assert_eq!(pixels(96,72),first);
            rt.draw(image,(96,72),0.0).unwrap();assert_eq!(pixels(96,72),first);
            rt.draw(image,(96,72),1.0/30.0).unwrap();assert_eq!(pixels(96,72),second);
            setup(64,48);rt.draw(image,(64,48),0.2).unwrap();let resized=pixels(64,48);
            let mut clean=rt.fork().unwrap();clean.draw(image,(64,48),0.2).unwrap();assert_eq!(pixels(64,48),resized);
            gl::DeleteProgram(image);gl::DeleteTextures(1,&tex);gl::DeleteFramebuffers(1,&fbo);gl::DeleteVertexArrays(1,&vao);
        }
        eprintln!("BATCH10_NATIVE_GL pause, rewind, fork, resize match fresh state");
    }
    // One-pass recurrent RGB composition without a resampling/adapter node.
    fn b11_rgb_self(source:&str,retention:f64)->Graph{
        let (mut g,emitter)=scene_graph(source);let out=g.nodes[0].id;
        let blend=g.add(MASK_BLEND_ID,[540.,0.]).unwrap();
        let mask=g.add("screenshaver.math.scalar_response_shaping",[200.,210.]).unwrap();
        let n=g.node_mut(mask).unwrap();
        n.parameters.insert("gain".into(),serde_json::json!(0.0));
        n.parameters.insert("bias".into(),serde_json::json!(retention));
        g.connect(mask,0,blend,2).unwrap();
        g.connect(emitter,0,blend,0).unwrap();
        connect(&mut g,blend,"rgb_buffer",blend,"previous_rgb_b_buffer");
        connect(&mut g,blend,"rgb_buffer",out,"rgb_buffer");
        g.node_mut(out).unwrap().pos=[880.,0.];g
    }
    fn b11_scalar_diffusion()->Graph{
        let (mut g,noise)=scene_graph("screenshaver.noise.rotating_gradient_noise_2d");
        let out=g.nodes[0].id;
        let filter=g.add(FILTER_ID,[330.,210.]).unwrap();
        let comp=g.add(SCALAR_COMP_ID,[620.,0.]).unwrap();
        let palette=g.add(COSINE_PALETTE_ID,[900.,0.]).unwrap();
        // Signed animated injection, absolute difference with diffused prior
        // state. The clamp avoids unbounded recurrence; the palette maps the
        // actual stored scalar, no repeated evaluation in Image.
        g.node_mut(noise).unwrap().parameters.insert("frequency".into(),serde_json::json!(7.0));
        g.node_mut(noise).unwrap().parameters.insert("speed".into(),serde_json::json!(28.0));
        g.node_mut(filter).unwrap().parameters.insert("radius".into(),serde_json::json!(2.0));
        g.node_mut(filter).unwrap().parameters.insert("sample_step".into(),serde_json::json!(0.022));
        g.node_mut(filter).unwrap().parameters.insert("range".into(),serde_json::json!(0.42));
        g.node_mut(comp).unwrap().parameters.insert("mode".into(),serde_json::json!(5));
        g.node_mut(comp).unwrap().parameters.insert("clamp_output".into(),serde_json::json!(1));
        g.node_mut(palette).unwrap().parameters.insert("frequency".into(),serde_json::json!(3.0));
        g.node_mut(palette).unwrap().parameters.insert("speed".into(),serde_json::json!(0.0));
        g.connect(noise,0,comp,0).unwrap();
        connect(&mut g,comp,"scalar_buffer",filter,"previous_source_buffer");
        connect(&mut g,filter,"filtered_buffer",comp,"scalar_b_buffer");
        connect(&mut g,comp,"scalar_buffer",palette,"scalar_buffer");
        g.connect(palette,0,out,0).unwrap();
        g.node_mut(out).unwrap().pos=[1230.,0.];g
    }
    fn b11_scalar_self(value:f64)->Graph{
        let (mut g,seed)=scene_graph("screenshaver.math.scalar_response_shaping");
        let out=g.nodes[0].id;
        let comp=g.add(SCALAR_COMP_ID,[480.,0.]).unwrap();
        let palette=g.add(COSINE_PALETTE_ID,[800.,0.]).unwrap();
        let n=g.node_mut(seed).unwrap();
        n.parameters.insert("gain".into(),serde_json::json!(0.0));
        n.parameters.insert("bias".into(),serde_json::json!(value));
        g.connect(seed,0,comp,0).unwrap();
        connect(&mut g,comp,"scalar_buffer",comp,"previous_scalar_b_buffer");
        connect(&mut g,comp,"scalar_buffer",palette,"scalar_buffer");
        g.connect(palette,0,out,0).unwrap();g
    }
    // Four captures: prior blended RGB drives a vector displacement; the
    // new source is independently resampled with that field and injected
    // back into the composite. No current-frame feedback cycle exists.
    fn b11_vector_feedback()->Graph{
        let (mut g,source)=scene_graph(B8_PIGMENT);let out=g.nodes[0].id;
        let vector=g.add(RGB_VECTOR_ID,[300.,230.]).unwrap();
        let warp=g.add(VECTOR_DISPLACE_ID,[610.,230.]).unwrap();
        let blend=g.add(MASK_BLEND_ID,[920.,0.]).unwrap();
        let mask=g.add("screenshaver.math.scalar_response_shaping",[600.,-150.]).unwrap();
        let n=g.node_mut(mask).unwrap();
        n.parameters.insert("gain".into(),serde_json::json!(0.0));
        n.parameters.insert("bias".into(),serde_json::json!(0.84));
        g.node_mut(warp).unwrap().parameters.insert("strength".into(),serde_json::json!(0.25));
        connect(&mut g,blend,"rgb_buffer",vector,"previous_source_rgb_buffer");
        connect(&mut g,vector,"offset_buffer",warp,"offset_buffer");
        connect(&mut g,source,"rgb_buffer",warp,WARP_SOURCE_PORT);
        connect(&mut g,warp,WARP_OUTPUT_PORT,blend,"rgb_a_buffer");
        connect(&mut g,blend,"rgb_buffer",blend,"previous_rgb_b_buffer");
        g.connect(mask,0,blend,2).unwrap();
        connect(&mut g,blend,"rgb_buffer",out,"rgb_buffer");
        g.node_mut(out).unwrap().pos=[1230.,0.];g
    }
    #[test]
    fn batch11_alternative_groups_are_symmetric_and_persistent(){
        let _=crate::maker_library::initialize();
        let mut base=Graph::blank();
        let src=base.add(FBM_ID,[0.;2]).unwrap();
        let comp=base.add(SCALAR_COMP_ID,[0.;2]).unwrap();
        let current=slot(&base,comp,Direction::Input,"scalar_a_buffer");
        let previous=slot(&base,comp,Direction::Input,"previous_scalar_a_buffer");
        let port=slot(&base,src,Direction::Output,"scalar_buffer");
        let options=[(0,0),(port,current),(port,previous)];
        for (i,&(from_port,to_port)) in options.iter().enumerate(){
            let mut first=base.clone();first.connect(src,from_port,comp,to_port).unwrap();
            assert_eq!(alternative_inputs(first.node(comp).unwrap().definition(),to_port).into_iter().flatten().count(),2);
            for (j,&(p,q)) in options.iter().enumerate(){
                if i==j{continue}
                let mut g=first.clone();
                assert!(g.connect(src,p,comp,q).is_err());
                let invalid=crate::maker_graph::Connection{from:src,from_port:p,to:comp,to_port:q};
                g.connections.push(invalid);
                assert!(g.validate().is_err());
                let saved=crate::maker::project_graph_to_wire(&g);
                let recovered=crate::maker::project_graph_from_wire(&saved).unwrap();
                assert_eq!(recovered.connections,first.connections);
                assert_eq!(recovered.unresolved_connections.len(),1);
                g=first.clone();g.disconnect_input(comp,to_port);g.connect(src,p,comp,q).unwrap();
            }
        }
        // Exact same scalar capture read at two distinct times in the same
        // stage. The planner shares one producer, not a texture version.
        let out=base.nodes[0].id;
        let palette=base.add(COSINE_PALETTE_ID,[0.;2]).unwrap();
        base.connect(src,port,comp,current).unwrap();
        connect(&mut base,src,"scalar_buffer",comp,"previous_scalar_b_buffer");
        connect(&mut base,comp,"scalar_buffer",palette,"scalar_buffer");
        base.connect(palette,0,out,0).unwrap();
        let s=check_batch5(&base);let mp=manifest(&s);
        assert_eq!(mp["buffers"].as_array().unwrap().len(),2);
        let channels=&mp["buffers"][1]["channels"];
        assert_eq!(channels[0]["buffer"],channels[1]["buffer"]);
        assert_eq!(channels[0]["previous"],false);
        assert_eq!(channels[1]["previous"],true);
        assert!(channels[2].is_null());
        // The previous guide is an independent input, not an alternative to
        // the source. Reject wrong quantity even when it is also a float.
        let mut g=b11_scalar_diffusion();let filter=g.nodes[2].id;let comp=g.nodes[3].id;
        let height=g.add("screenshaver.fields.capillary_gravity_wave_field_2d",[0.;2]).unwrap();
        let h=slot(&g,height,Direction::Output,"height_buffer");
        let prev=slot(&g,filter,Direction::Input,"previous_guide_buffer");
        assert!(g.connect(height,h,filter,prev).is_err());
        connect(&mut g,comp,"scalar_buffer",filter,"previous_guide_buffer");
        let s=check_batch5(&g);
        assert_eq!(manifest(&s)["buffers"][0]["channels"][0]["previous"],true);
        assert!(manifest(&s)["buffers"][0]["channels"][1].is_null(),"same previous read reused");
        // With no actual new buffer wire, the conventional palette and
        // compositor still use their ordinary inputs.
        assert_eq!(current,2);
    }

    #[test]
    fn batch11_temporal_pilots_and_existing_spatial_path(){
        let g=b11_rgb_self(B8_CYMATIC,0.92);let s=check_batch5(&g);let m=manifest(&s);
        assert_eq!(m["buffers"].as_array().unwrap().len(),1);
        assert_eq!(m["buffers"][0]["channels"][0]["buffer"],0);
        assert_eq!(m["buffers"][0]["channels"][0]["previous"],true);
        assert_eq!(m["image"][0]["previous"],false);
        write_batch5_example(&g,"15_Direct_Cymatic_Persistence");
        let g=b11_scalar_diffusion();let s=check_batch5(&g);let m=manifest(&s);
        assert_eq!(m["buffers"].as_array().unwrap().len(),2);
        assert_eq!(m["buffers"][0]["channels"][0]["previous"],true);
        assert_eq!(m["buffers"][0]["channels"][0]["buffer"],1);
        assert_eq!(m["buffers"][1]["channels"][0]["buffer"],0);
        assert_eq!(m["buffers"][1]["channels"][0]["previous"],false);
        assert!(m["buffers"][1]["source"].as_str().unwrap().contains("maker_scalar_state"));
        write_batch5_example(&g,"16_Scalar_Diffusion_Feedback");
        let g=b11_vector_feedback();let s=check_batch5(&g);let m=manifest(&s);
        assert_eq!(m["buffers"].as_array().unwrap().len(),4);
        write_batch5_example(&g,"17_Pigment_Driven_Vector_Feedback");
        let mut alternate=g.clone();let vector=alternate.nodes[2].id;let warp=alternate.nodes[3].id;
        let cur=slot(&alternate,warp,Direction::Input,"offset_buffer");
        alternate.disconnect_input(warp,cur);
        connect(&mut alternate,vector,"offset_buffer",warp,"previous_offset_buffer");
        let s=check_batch5(&alternate);
        assert!(manifest(&s)["buffers"].as_array().unwrap().iter().any(|b|
            b["channels"].as_array().unwrap().iter().any(|c|c["previous"]==true)));
        let g=b11_scalar_self(-0.25);let s=check_batch5(&g);
        assert_eq!(manifest(&s)["buffers"].as_array().unwrap().len(),1);
        let comp=g.nodes[2].id;let v=slot(&g,comp,Direction::Output,"scalar_buffer");
        let mut cycle=g.clone();
        let b=slot(&cycle,comp,Direction::Input,"previous_scalar_b_buffer");
        cycle.disconnect_input(comp,b);
        let c=slot(&cycle,comp,Direction::Input,"scalar_b_buffer");
        assert!(cycle.connect(comp,v,comp,c).is_err());
        for graph in [&g,&alternate]{
            assert!(crate::maker_ui::candidate_admission(graph).is_err());
            assert!(fragment_source_for_export(graph,"",ExportFormat::Isf).is_err());
            assert!(fragment_source_for_export(graph,"",ExportFormat::Sandbox).is_err());
        }
        // A legitimate current-only scalar chain enters resource Discovery
        // through the spatial filter and the new scalar palette endpoint.
        let mut spatial=Graph::blank();let out=spatial.nodes[0].id;
        let fbm=spatial.add(FBM_ID,[0.;2]).unwrap();
        let comp=spatial.add(SCALAR_COMP_ID,[0.;2]).unwrap();
        let filter=spatial.add(FILTER_ID,[0.;2]).unwrap();
        let pal=spatial.add(COSINE_PALETTE_ID,[0.;2]).unwrap();
        connect(&mut spatial,fbm,"scalar_buffer",comp,"scalar_a_buffer");
        connect(&mut spatial,comp,"scalar_buffer",filter,"source_buffer");
        connect(&mut spatial,filter,"filtered_buffer",pal,"scalar_buffer");
        spatial.connect(pal,0,out,0).unwrap();
        assert_eq!(manifest(&check_batch5(&spatial))["spatial"],true);
        assert!(crate::maker_ui::candidate_admission(&spatial).is_ok());
    }

    #[test]
    #[ignore="requires an offscreen OpenGL context"]
    fn batch11_native_gl_recurrent_scalar_and_rgb(){
        let _=crate::maker_library::initialize();
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let attr=video.gl_attr();attr.set_context_profile(sdl2::video::GLProfile::Core);attr.set_context_version(3,3);}
        let win=video.window("Maker temporal scalar test",96,72).hidden().opengl().build().unwrap();
        let _context=win.gl_create_context().unwrap();
        gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        let render=|g:&Graph,fps:u32,count:u32|{
            let mut result=Vec::new();
            crate::maker_preview::render_mp4_frames(g,96,72,count,fps,|_,p|{result.push(p.to_vec());Ok(())}).unwrap();result
        };
        for (g,label) in [(b11_rgb_self(B8_SINE,0.8),"one-pass RGB"),(b11_scalar_diffusion(),"scalar diffusion"),(b11_vector_feedback(),"vector feedback")]{
            let a=render(&g,30,13);let b=render(&g,60,25);
            assert_eq!(a[0],b[0]);assert_eq!(a[1],b[2]);assert_eq!(a[12],b[24]);
            assert_eq!(a[0],b[1]);assert_ne!(a[0],a[12]);
            assert!(a[12].chunks_exact(4).any(|p|p[..3].iter().any(|&v|v>10)));
            eprintln!("BATCH11_NATIVE_GL {label}: exact 30/60 FPS replay, evolved state");
        }
        // Exercise every new delayed port on the actual GPU, including the
        // A-side alternatives, delayed guidance, and delayed displacement.
        let mut rgb_a=b11_rgb_self(B8_SINE,0.8);
        let (emitter,blend,mask)=(rgb_a.nodes[1].id,rgb_a.nodes[2].id,rgb_a.nodes[3].id);
        let b=slot(&rgb_a,blend,Direction::Input,"previous_rgb_b_buffer");
        rgb_a.disconnect_input(blend,b);rgb_a.disconnect_input(blend,0);
        rgb_a.connect(emitter,0,blend,1).unwrap();
        connect(&mut rgb_a,blend,"rgb_buffer",blend,"previous_rgb_a_buffer");
        rgb_a.node_mut(mask).unwrap().parameters.insert("bias".into(),serde_json::json!(0.2));
        let a=render(&rgb_a,30,7);let b=render(&b11_rgb_self(B8_SINE,0.8),30,7);
        let max_delta=a[6].iter().zip(&b[6]).map(|(x,y)|x.abs_diff(*y)).max().unwrap();
        assert!(max_delta<=1,"equivalent A/B recurrence differs by {max_delta}");
        let mut scalar_a=b11_scalar_self(0.14);
        let (seed,comp)=(scalar_a.nodes[1].id,scalar_a.nodes[2].id);
        let prev=slot(&scalar_a,comp,Direction::Input,"previous_scalar_b_buffer");
        scalar_a.disconnect_input(comp,prev);scalar_a.disconnect_input(comp,0);
        scalar_a.connect(seed,0,comp,1).unwrap();
        connect(&mut scalar_a,comp,"scalar_buffer",comp,"previous_scalar_a_buffer");
        assert_eq!(render(&scalar_a,30,6),render(&b11_scalar_self(0.14),30,6));
        let mut guide=b11_scalar_diffusion();
        let (noise,filter,comp)=(guide.nodes[1].id,guide.nodes[2].id,guide.nodes[3].id);
        let prev=slot(&guide,filter,Direction::Input,"previous_source_buffer");
        guide.disconnect_input(filter,prev);
        connect(&mut guide,noise,"scalar_buffer",filter,"source_buffer");
        connect(&mut guide,comp,"scalar_buffer",filter,"previous_guide_buffer");
        let frames=render(&guide,30,7);assert_ne!(frames[0],frames[6]);
        let mut offset=b11_vector_feedback();
        let (vector,warp)=(offset.nodes[2].id,offset.nodes[3].id);
        let now=slot(&offset,warp,Direction::Input,"offset_buffer");
        offset.disconnect_input(warp,now);
        connect(&mut offset,vector,"offset_buffer",warp,"previous_offset_buffer");
        let frames=render(&offset,30,7);assert_ne!(frames[0],frames[6]);
        eprintln!("BATCH11_NATIVE_GL all delayed alternatives exercised (A/B scalar and RGB, guide, offset)");
        // Inspect the *actual compiled scalar capture* with a test-only
        // floating-point Image readback rather than assuming palette output.
        const VERTEX:&str="#version 330 core\nvoid main(){const vec2 p[3]=vec2[3](vec2(-1,-1),vec2(3,-1),vec2(-1,3));gl_Position=vec4(p[gl_VertexID],0,1);}";
        let g=b11_scalar_self(-0.25);
        let src=fragment_source(&g).unwrap();
        let (_,manifest_text)=src.split_once(MARKER).unwrap();
        let raw=format!("#version 330 core\nuniform sampler2D iChannel0;out vec4 fragColor;\nvoid main(){{fragColor=texelFetch(iChannel0,ivec2(gl_FragCoord.xy),0);}}\n{MARKER}{manifest_text}");
        let (image,mut rt)=crate::compile_shader::multipass::build(VERTEX,&raw).unwrap();
        let rt=rt.as_mut().unwrap();
        unsafe{
            let(mut vao,mut fbo,mut tex)=(0,0,0);
            gl::GenVertexArrays(1,&mut vao);gl::BindVertexArray(vao);
            gl::GenFramebuffers(1,&mut fbo);gl::GenTextures(1,&mut tex);
            gl::ActiveTexture(gl::TEXTURE0);gl::BindTexture(gl::TEXTURE_2D,tex);
            gl::TexImage2D(gl::TEXTURE_2D,0,gl::RGBA32F as i32,96,72,0,gl::RGBA,gl::FLOAT,std::ptr::null());
            gl::BindFramebuffer(gl::FRAMEBUFFER,fbo);
            gl::FramebufferTexture2D(gl::FRAMEBUFFER,gl::COLOR_ATTACHMENT0,gl::TEXTURE_2D,tex,0);
            assert_eq!(gl::CheckFramebufferStatus(gl::FRAMEBUFFER),gl::FRAMEBUFFER_COMPLETE);
            gl::BindTexture(gl::TEXTURE_2D,0);gl::Viewport(0,0,96,72);
            let pixels=||{let mut p=vec![0f32;96*72*4];gl::ReadPixels(0,0,96,72,gl::RGBA,gl::FLOAT,p.as_mut_ptr().cast());p};
            for tick in 0..8{
                rt.draw(image,(96,72),tick as f32/30.0).unwrap();
                let v=pixels();let expected=-0.25*(tick+1) as f32;
                assert!(v.chunks_exact(4).all(|p|(p[0]-expected).abs()<1e-5 && p[1]==0.0 && p[2]==0.0 && p[3]==1.0),
                    "tick {tick}: expected {expected}, got {:?}",&v[..4]);
            }
            rt.draw(image,(96,72),0.0).unwrap();
            assert!((pixels()[0]+0.25).abs()<1e-5);
            gl::DeleteProgram(image);gl::DeleteTextures(1,&tex);gl::DeleteFramebuffers(1,&fbo);gl::DeleteVertexArrays(1,&vao);
        }
        eprintln!("BATCH11_NATIVE_GL exact signed, unclamped scalar recurrence -0.25 to -2.0; rewind reset");
    }

}

#[path = "maker_port_audit.rs"]
pub(crate) mod audit;
