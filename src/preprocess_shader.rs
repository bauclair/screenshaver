use regex::Regex;

const MAX_SHADER_SOURCE_BYTES: usize = 1_000_000;
const MAX_CONSTANT_LOOP_BOUND: u64 = 2048;

#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
)]
pub struct ShaderChannelUsage {
    pub channels: [bool; 4],
    pub requires_mipmaps: bool,
}

impl ShaderChannelUsage {
    pub fn uses_any_channel(
        self,
    ) -> bool {
        self.channels
            .iter()
            .any(
                |used| {
                    *used
                }
            )
    }
}

#[derive(Debug, Default)]
pub struct PreprocessResult {
    pub source: String,
    pub applied: Vec<String>,
    pub warnings: Vec<String>,
    pub rejection_reasons: Vec<String>,
    pub channel_usage: ShaderChannelUsage,
}

pub fn preprocess_shader(source: &str) -> String {
    preprocess_shader_with_report(source).source
}

pub fn preprocess_shader_with_report(source: &str) -> PreprocessResult {
    let mut applied = Vec::new();
    let mut warnings = Vec::new();
    let mut rejection_reasons = Vec::new();

    let mut processed = normalize_line_endings(source);
    processed = cleanup_version_and_precision_lines(&processed);
    processed = glsl_comp_0001_replace_texture2d(&processed, &mut applied);
    processed = glsl_comp_0002_replace_gl_frag_color(&processed, &mut applied);
    processed = glsl_comp_0003_strip_float_suffixes(&processed, &mut applied);
    processed = glsl_comp_0006_initialize_multi_declarations(&processed, &mut applied);
    processed = glsl_comp_0004_initialize_for_loop_counters(&processed, &mut applied);
    processed = glsl_comp_0005_initialize_main_image_output(&processed, &mut applied);
    processed = initialize_simple_accumulators(&processed, &mut applied);
    processed = initialize_partial_vectors(&processed, &mut applied);
    processed = glsl_comp_0007_repair_malformed_vec3(&processed, &mut applied);

    analyze_warnings(&processed, &mut warnings);
    analyze_rejection_risks(&processed, true, &mut rejection_reasons);

    let channel_usage =
        analyze_channel_usage(
            &processed
        );

    PreprocessResult {
        source: wrap_shadertoy_main_image(&processed),
        applied,
        warnings,
        rejection_reasons,
        channel_usage,
    }
}

pub fn analyze_native_shader(source: &str) -> (Vec<String>, Vec<String>) {
    let mut warnings = Vec::new();
    let mut rejection_reasons = Vec::new();
    analyze_warnings(source, &mut warnings);
    analyze_rejection_risks(source, false, &mut rejection_reasons);
    (warnings, rejection_reasons)
}

pub fn analyze_native_channel_usage(
    source: &str,
) -> ShaderChannelUsage {
    analyze_channel_usage(
        source
    )
}

fn normalize_line_endings(source: &str) -> String {
    source.replace("\r\n", "\n").replace('\r', "\n")
}

fn cleanup_version_and_precision_lines(source: &str) -> String {
    source
        .lines()
        .filter(|line| {
            let trimmed = line.trim_start();
            !trimmed.starts_with("#version") && !trimmed.starts_with("precision ")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

// ------------------------------------------------------------
// GLSL-COMP-0001
// Title: Replace legacy texture2D() calls.
// Category: Compatibility Rewrite
// Status: Stable
// Introduced: Screenshaver pre-release
// Implemented: Before 2026-07-11
// Last Revised: 2026-07-11
// ------------------------------------------------------------
fn glsl_comp_0001_replace_texture2d(source: &str, applied: &mut Vec<String>) -> String {
    replace_code_identifier(source, "texture2D", "texture", applied)
}

// ------------------------------------------------------------
// GLSL-COMP-0002
// Title: Replace legacy gl_FragColor output references.
// Category: Compatibility Rewrite
// Status: Stable
// Introduced: Screenshaver pre-release
// Implemented: Before 2026-07-11
// Last Revised: 2026-07-11
// ------------------------------------------------------------
fn glsl_comp_0002_replace_gl_frag_color(source: &str, applied: &mut Vec<String>) -> String {
    replace_code_identifier(source, "gl_FragColor", "fragColor", applied)
}

// ------------------------------------------------------------
// GLSL-COMP-0003
// Title: Remove unsupported C-style float suffixes.
// Category: Compatibility Rewrite
// Status: Stable
// Introduced: Screenshaver pre-release
// Implemented: Before 2026-07-11
// Last Revised: 2026-07-11
// ------------------------------------------------------------
fn glsl_comp_0003_strip_float_suffixes(source: &str, applied: &mut Vec<String>) -> String {
    let mask = code_mask(source);
    let regex = Regex::new(
        r"(?i)(?:\d+\.\d*|\.\d+|\d+[eE][+-]?\d+|\d+\.\d*[eE][+-]?\d+)[fF]\b",
    )
    .expect("float-suffix compatibility regex");

    let edits = regex
        .find_iter(&mask)
        .map(|matched| Edit {
            start: matched.end() - 1,
            end: matched.end(),
            replacement: String::new(),
        })
        .collect::<Vec<_>>();

    if !edits.is_empty() {
        applied.push("GLSL-COMP-0003:strip-float-suffixes".into());
    }

    apply_edits(source, edits)
}

// ------------------------------------------------------------
// GLSL-COMP-0004
// Title: Initialize uninitialized for-loop counters.
// Category: Compatibility Rewrite
// Status: Stable
// Introduced: Screenshaver pre-release
// Implemented: Before 2026-07-11
// Last Revised: 2026-07-11
// ------------------------------------------------------------
fn glsl_comp_0004_initialize_for_loop_counters(
    source: &str,
    applied: &mut Vec<String>,
) -> String {
    let mask = code_mask(source);
    let regex = Regex::new(r"for\s*\(\s*(int|float)\s+([A-Za-z_]\w*)\s*;")
        .expect("for-loop counter compatibility regex");

    let mut edits = Vec::new();

    for captures in regex.captures_iter(&mask) {
        let whole = captures.get(0).expect("complete for-loop counter match");
        let variable_type = captures.get(1).expect("for-loop counter type").as_str();
        let variable_name = captures.get(2).expect("for-loop counter name").as_str();
        let zero = if variable_type == "int" { "0" } else { "0.0" };

        edits.push(Edit {
            start: whole.start(),
            end: whole.end(),
            replacement: format!("for ({variable_type} {variable_name} = {zero};"),
        });

        applied.push(format!(
            "GLSL-COMP-0004:initialize-loop-counter:{variable_name}"
        ));
    }

    apply_edits(source, edits)
}

// ------------------------------------------------------------
// GLSL-COMP-0005
// Title: Initialize the mainImage output parameter.
// Category: Compatibility Rewrite
// Status: Stable
// Introduced: Screenshaver pre-release
// Implemented: Before 2026-07-11
// Last Revised: 2026-07-11
// ------------------------------------------------------------
fn glsl_comp_0005_initialize_main_image_output(
    source: &str,
    applied: &mut Vec<String>,
) -> String {
    let mask = code_mask(source);
    let regex = Regex::new(
        r"void\s+mainImage\s*\(\s*out\s+vec4\s+([A-Za-z_]\w*)\s*,[^)]*\)\s*\{",
    )
    .expect("mainImage output compatibility regex");

    let Some(captures) = regex.captures(&mask) else {
        return source.to_string();
    };

    let whole = captures.get(0).expect("complete mainImage signature match");
    let output_name = captures.get(1).expect("mainImage output variable").as_str();
    let nearby_end = (whole.end() + 192).min(mask.len());
    let nearby = &mask[whole.end()..nearby_end];

    let already_initialized = Regex::new(&format!(
        r"\b{}\s*=\s*vec4\s*\(\s*0(?:\.0)?\s*\)",
        regex::escape(output_name)
    ))
    .expect("existing mainImage initialization regex")
    .is_match(nearby);

    if already_initialized {
        return source.to_string();
    }

    applied.push(format!(
        "GLSL-COMP-0005:initialize-mainImage-output:{output_name}"
    ));

    apply_edits(
        source,
        vec![Edit {
            start: whole.end(),
            end: whole.end(),
            replacement: format!("\n    {output_name} = vec4(0.0);"),
        }],
    )
}

// ------------------------------------------------------------
// GLSL-COMP-0006
// Title: Initialize unassigned multi-variable declarations.
// Category: Compatibility Rewrite
// Status: Experimental
// Introduced: Screenshaver pre-release
// First Observed: 2026-07-11
// Implemented: 2026-07-11
// Last Revised: 2026-09-28
// First Cases: shell/cube-carving shader; Dark Transit
// Struct-member exclusion: Mobius trans in hyper-3 space
// ------------------------------------------------------------
fn glsl_comp_0006_initialize_multi_declarations(
    source: &str,
    applied: &mut Vec<String>,
) -> String {
    let mask = code_mask(source);
    let declaration_regex = Regex::new(
        r"(?m)^([ \t]*)(float|int|vec2|vec3|vec4)\s+([^;\n]+);",
    )
    .expect("GLSL-COMP-0006 declaration regex");
    let identifier_regex = Regex::new(r"^[A-Za-z_]\w*$")
        .expect("GLSL-COMP-0006 identifier regex");

    let mut edits = Vec::new();

    for captures in declaration_regex.captures_iter(&mask) {
        let whole = captures.get(0).expect("GLSL-COMP-0006 complete declaration");

        if is_inside_struct_body(&mask, whole.start()) {
            continue;
        }

        let indentation = captures.get(1).expect("GLSL-COMP-0006 indentation").as_str();
        let variable_type = captures.get(2).expect("GLSL-COMP-0006 variable type").as_str();
        let declarator_match = captures.get(3).expect("GLSL-COMP-0006 declarator list");
        let masked_declarators = declarator_match.as_str();
        let declarator_ranges = split_top_level_declarators(masked_declarators);

        if declarator_ranges.len() < 2 {
            continue;
        }

        let original_declarators =
            &source[declarator_match.start()..declarator_match.end()];

        let mut rewritten_parts = Vec::new();
        let mut initialized_names = Vec::new();
        let mut declaration_is_safe = true;

        for (start, end) in declarator_ranges {
            let masked_part = masked_declarators[start..end].trim();
            let original_part = original_declarators[start..end].trim();

            if has_top_level_assignment(masked_part) {
                rewritten_parts.push(original_part.to_string());
                continue;
            }

            if !identifier_regex.is_match(masked_part) {
                declaration_is_safe = false;
                break;
            }

            rewritten_parts.push(format!(
                "{} = {}",
                original_part,
                zero_value(variable_type)
            ));
            initialized_names.push(masked_part.to_string());
        }

        if !declaration_is_safe || initialized_names.is_empty() {
            continue;
        }

        edits.push(Edit {
            start: whole.start(),
            end: whole.end(),
            replacement: format!(
                "{}{} {};",
                indentation,
                variable_type,
                rewritten_parts.join(", ")
            ),
        });

        for variable_name in initialized_names {
            applied.push(format!(
                "GLSL-COMP-0006:initialize-multi-declarator:{variable_name}"
            ));
        }
    }

    apply_edits(source, edits)
}

// ------------------------------------------------------------
// GLSL-COMP-0007
// Title: Repair malformed vec3(V.z, 0, -V) constructors.
// Category: Compatibility Rewrite
// Status: Experimental
// Introduced: Screenshaver pre-release
// First Observed: 2026-07-11
// Implemented: 2026-07-11
// Last Revised: 2026-07-11
// First Case: Dark Transit
// ------------------------------------------------------------
fn glsl_comp_0007_repair_malformed_vec3(
    source: &str,
    applied: &mut Vec<String>,
) -> String {
    let mask = code_mask(source);
    let regex = Regex::new(
        r"vec3\s*\(\s*([A-Za-z_]\w*)\.z\s*,\s*0(?:\.0)?\s*,\s*-\s*([A-Za-z_]\w*)\s*\)",
    )
    .expect("GLSL-COMP-0007 malformed vec3 regex");

    let mut edits = Vec::new();

    for captures in regex.captures_iter(&mask) {
        let whole = captures.get(0).expect("GLSL-COMP-0007 complete constructor");
        let first_identifier = captures.get(1).expect("GLSL-COMP-0007 first identifier").as_str();
        let second_identifier = captures.get(2).expect("GLSL-COMP-0007 second identifier").as_str();

        if first_identifier != second_identifier {
            continue;
        }

        edits.push(Edit {
            start: whole.start(),
            end: whole.end(),
            replacement: format!(
                "vec3({}.z, 0.0, -{}.x)",
                first_identifier,
                first_identifier
            ),
        });

        applied.push(format!(
            "GLSL-COMP-0007:repair-malformed-vec3:{first_identifier}"
        ));
    }

    apply_edits(source, edits)
}

fn initialize_simple_accumulators(source: &str, applied: &mut Vec<String>) -> String {
    let mask = code_mask(source);
    let regex = Regex::new(
        r"(?m)^([ \t]*)(float|int|vec2|vec3|vec4)\s+([A-Za-z_]\w*)\s*;",
    )
    .expect("simple accumulator declaration regex");

    let mut edits = Vec::new();

    for captures in regex.captures_iter(&mask) {
        let whole = captures.get(0).expect("complete accumulator declaration");
        let indentation = captures.get(1).expect("accumulator indentation").as_str();
        let variable_type = captures.get(2).expect("accumulator type").as_str();
        let variable_name = captures.get(3).expect("accumulator name").as_str();
        let scope_end = end_of_current_scope(&mask, whole.end());
        let tail = &mask[whole.end()..scope_end];
        let compound_use = first_compound_use(tail, variable_name);
        let plain_assignment = first_plain_assignment(tail, variable_name);
        let read_before_write = match (compound_use, plain_assignment) {
            (Some(use_position), Some(assignment_position)) => use_position < assignment_position,
            (Some(_), None) => true,
            _ => false,
        };

        if read_before_write {
            edits.push(Edit {
                start: whole.start(),
                end: whole.end(),
                replacement: format!(
                    "{indentation}{variable_type} {variable_name} = {};",
                    zero_value(variable_type)
                ),
            });
            applied.push(format!("initialize-accumulator:{variable_name}"));
        }
    }

    apply_edits(source, edits)
}

fn initialize_partial_vectors(source: &str, applied: &mut Vec<String>) -> String {
    let mask = code_mask(source);
    let regex = Regex::new(
        r"(?m)^([ \t]*)(vec2|vec3|vec4)\s+([A-Za-z_]\w*)\s*;",
    )
    .expect("partial-vector declaration regex");

    let mut edits = Vec::new();

    for captures in regex.captures_iter(&mask) {
        let whole = captures.get(0).expect("complete partial-vector declaration");
        let indentation = captures.get(1).expect("partial-vector indentation").as_str();
        let variable_type = captures.get(2).expect("partial-vector type").as_str();
        let variable_name = captures.get(3).expect("partial-vector name").as_str();
        let scope_end = end_of_current_scope(&mask, whole.end());
        let tail = &mask[whole.end()..scope_end];

        let component_assignment = Regex::new(&format!(
            r"\b{}\s*\.\s*[xyzwrgba]{{1,4}}\s*=",
            regex::escape(variable_name)
        ))
        .expect("partial-vector component assignment regex")
        .find(tail)
        .map(|matched| matched.start());

        let full_assignment = first_plain_assignment(tail, variable_name);
        let partial_before_full = match (component_assignment, full_assignment) {
            (Some(partial_position), Some(full_position)) => partial_position < full_position,
            (Some(_), None) => true,
            _ => false,
        };

        if partial_before_full {
            edits.push(Edit {
                start: whole.start(),
                end: whole.end(),
                replacement: format!(
                    "{indentation}{variable_type} {variable_name} = {variable_type}(0.0);"
                ),
            });
            applied.push(format!("initialize-partial-vector:{variable_name}"));
        }
    }

    apply_edits(source, edits)
}

fn analyze_channel_usage(
    source: &str,
) -> ShaderChannelUsage {
    let mask =
        code_mask(
            source
        );

    let mut channels =
        [false; 4];

    for (
        index,
        used,
    ) in channels
        .iter_mut()
        .enumerate()
    {
        let channel_name =
            format!(
                "iChannel{index}"
            );

        *used =
            contains_identifier(
                &mask,
                &channel_name,
            );
    }

    ShaderChannelUsage {
        channels,
        requires_mipmaps:
            contains_identifier(
                &mask,
                "textureLod",
            ),
    }
}

fn analyze_warnings(source: &str, warnings: &mut Vec<String>) {
    let mask = code_mask(source);

    if contains_identifier(&mask, "iTimeDelta") {
        warnings.push("uses-iTimeDelta: renderer upload still required".into());
    }
    if contains_identifier(&mask, "iChannelResolution") {
        warnings.push("uses-iChannelResolution: renderer upload still required".into());
    }
    if contains_identifier(&mask, "textureLod") {
        warnings.push("uses-textureLod: channel requires mipmaps".into());
    }

    for index in 0..4 {
        let channel_name = format!("iChannel{index}");
        if contains_identifier(&mask, &channel_name) {
            warnings.push(format!(
                "uses-{channel_name}: valid bound texture required"
            ));
        }
    }

    if Regex::new(r"<\s*(100|128|256|500|1000)\b")
        .expect("high-cost-loop warning regex")
        .is_match(&mask)
    {
        warnings.push("high-cost-loop".into());
    }

    let suspicious_constructor = Regex::new(
        r"vec3\s*\(\s*([A-Za-z_]\w*)\.z\s*,\s*0(?:\.0)?\s*,\s*-\s*([A-Za-z_]\w*)\s*\)",
    )
    .expect("malformed vec3 warning regex");

    for captures in suspicious_constructor.captures_iter(&mask) {
        let first_identifier = captures.get(1).expect("first malformed vec3 identifier").as_str();
        let second_identifier = captures.get(2).expect("second malformed vec3 identifier").as_str();
        if first_identifier == second_identifier {
            warnings.push(format!(
                "malformed-vector-constructor: inspect {}",
                captures.get(0).expect("complete malformed vec3 match").as_str()
            ));
        }
    }

    warnings.sort();
    warnings.dedup();
}

fn analyze_rejection_risks(
    source: &str,
    require_main_image: bool,
    reasons: &mut Vec<String>,
) {
    let mask = code_mask(source);

    if source.len() > MAX_SHADER_SOURCE_BYTES {
        reasons.push(format!(
            "Shader source is too large: {} bytes exceeds {}",
            source.len(),
            MAX_SHADER_SOURCE_BYTES
        ));
    }

    if Regex::new(r"\bwhile\s*\(\s*(true|1)\s*\)")
        .expect("nonterminating while-loop regex")
        .is_match(&mask)
    {
        reasons.push("Potentially nonterminating while loop detected".into());
    }

    if Regex::new(r"\bfor\s*\(\s*;\s*;\s*\)")
        .expect("nonterminating for-loop regex")
        .is_match(&mask)
    {
        reasons.push("Potentially nonterminating for (;;) loop detected".into());
    }

    let constant_loop_bound = Regex::new(r"\bfor\s*\([^;]*;[^;]*<\s*(\d+)\s*;")
        .expect("constant loop-bound regex");

    let mut large_loop_context = None;
    // Keep the additional proof work bounded independently of shader size
    // and number of flagged loops. Fall back to the original rejection when
    // the proof budget is exhausted; oversized source already fails above.
    let mut remaining_loop_proofs = 64usize;
    for captures in constant_loop_bound.captures_iter(&mask) {
        let bound_text = captures.get(1).expect("constant loop bound").as_str();
        if let Ok(bound) = bound_text.parse::<u64>() {
            if bound <= MAX_CONSTANT_LOOP_BOUND { continue; }
            let permitted = if source.len() <= MAX_SHADER_SOURCE_BYTES && remaining_loop_proofs > 0 {
                remaining_loop_proofs -= 1;
                large_loop_context.get_or_insert_with(|| LargeLoopContext::new(source))
                    .permits(&mask, captures.get(0).expect("constant loop header").start(), bound)
            } else { false };
            if !permitted {
                reasons.push(format!(
                    "Constant loop bound {bound} exceeds safety limit {MAX_CONSTANT_LOOP_BOUND}"
                ));
            }
        }
    }

    if require_main_image
        && !Regex::new(r"\bvoid\s+mainImage\s*\(")
            .expect("mainImage requirement regex")
            .is_match(&mask)
    {
        reasons.push("ShaderToy source does not define mainImage()".into());
    }

    if let Some(reason) = conditional_structural_error(source, &mask, require_main_image) {
        reasons.push(reason);
    }

    reasons.sort();
    reasons.dedup();
}

// This is a conservative supplement to, not a replacement for, the existing
// constant-bound heuristic. Only prove exceptions for simple lexical GLSL.
// Do not infer trust from Maker metadata, arbitrary comments or helper names.
const MAX_UNUSED_HELPER_LOOP_BOUND: u64 = 8192;

struct LargeLoopContext {
    lexical: String,
    // None means we cannot safely reason about macro expansion / entrypoints.
    macro_names: Option<Vec<String>>,
}

impl LargeLoopContext {
    fn new(source: &str) -> Self {
        let lexical = mask_comments_and_strings(source);
        let macro_names = simple_loop_macro_names(&lexical);
        Self { lexical, macro_names }
    }

    fn permits(&self, mask: &str, start: usize, bound: u64) -> bool {
        let Some(macros) = &self.macro_names else { return false; };
        if proven_literal_loop_iterations(mask, &self.lexical, start, macros)
            .is_some_and(|iterations| iterations <= MAX_CONSTANT_LOOP_BOUND)
        {
            return true;
        }
        // Keep an independent, small ceiling even for unused code: a driver
        // still has to parse/compile it. Never relax a called helper's limit.
        bound <= MAX_UNUSED_HELPER_LOOP_BOUND
            && inside_proven_unused_helper(mask, &self.lexical, start)
    }
}

fn simple_loop_macro_names(lexical: &str) -> Option<Vec<String>> {
    // GLSL subroutines may be selected by the host without a literal call.
    // Includes, extension-defined dispatch and token pasting defeat this
    // lexical proof. Only accept ordinary version/conditional directives
    // and simple object-like aliases; leave everything else conservative.
    if lexical.contains("##") || contains_identifier(lexical, "subroutine") {
        return None;
    }
    static SIMPLE_DEFINE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let alias = SIMPLE_DEFINE.get_or_init(|| Regex::new(
        r"^([A-Za-z_]\w*)[ \t]+(?:[A-Za-z_]\w*(?:\.[A-Za-z_]\w*)*|\([ \t]*[A-Za-z_]\w*(?:\.[A-Za-z_]\w*)*[ \t]*\)|[0-9]+(?:\.[0-9]*)?)$"
    ).expect("simple object alias regex"));
    let mut macros = Vec::new();
    for line in lexical.lines() {
        if let Some((name, rest)) = preprocessor_directive(line) {
            if line.trim_end().ends_with('\\') { return None; }
            match name {
                "version" | "if" | "ifdef" | "ifndef" | "elif" | "else" | "endif" | "line" => {}
                "define" => macros.push(alias.captures(rest)?.get(1)?.as_str().to_owned()),
                _ => return None,
            }
        }
    }
    Some(macros)
}

fn balanced_body_end(mask: &str, opening: usize) -> Option<usize> {
    if mask.as_bytes().get(opening) != Some(&b'{') { return None; }
    let mut depth = 0usize;
    for (offset, byte) in mask.as_bytes()[opening..].iter().enumerate() {
        if *byte == b'{' { depth += 1; }
        if *byte == b'}' {
            depth = depth.checked_sub(1)?;
            if depth == 0 { return Some(opening + offset + 1); }
        }
    }
    None
}

fn has_directive(text: &str) -> bool {
    text.lines().any(|line| preprocessor_directive(line).is_some())
}

fn token_occurrences(source: &str, name: &str) -> Vec<(usize, usize)> {
    // Word boundaries without regex compilation for each token.
    // GLSL identifiers are ASCII; non-identifier bytes are delimiters.
    let mut result = Vec::new();
    let bytes = source.as_bytes();
    let ident = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let mut i = 0;
    while i < bytes.len() {
        if !ident(bytes[i]) { i += 1; continue; }
        let start = i;
        while i < bytes.len() && ident(bytes[i]) { i += 1; }
        if &bytes[start..i] == name.as_bytes() { result.push((start, i)); }
    }
    result
}

fn counter_may_be_written(body: &str, counter: &str) -> bool {
    for (start, end) in token_occurrences(body, counter) {
        // Include parenthesized lvalues as well as ordinary assignments.
        let before = body[..start].trim_end_matches(|c: char| c.is_whitespace() || c == '(');
        let after = body[end..].trim_start_matches(|c: char| c.is_whitespace() || c == ')');
        if before.ends_with("++") || before.ends_with("--") ||
            ["++", "--", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "<<=", ">>="]
                .iter().any(|prefix| after.starts_with(prefix)) ||
            (after.starts_with('=') && !after.starts_with("=="))
        {
            return true;
        }
    }
    false
}

fn proven_literal_loop_iterations(
    mask: &str, lexical: &str, start: usize, macros: &[String],
) -> Option<u64> {
    // Deliberately limited to a braced loop, a local signed int initialized
    // with a nonnegative literal, a matching < literal comparison, and a
    // positive literal increment (including ++). Otherwise keep old check.
    static HEADER: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let header = HEADER.get_or_init(|| Regex::new(
        r"\Afor\s*\(\s*int\s+([A-Za-z_]\w*)\s*=\s*([0-9]+)\s*;\s*([A-Za-z_]\w*)\s*<\s*([0-9]+)\s*;\s*([^)]*)\)\s*\{"
    ).expect("literal loop header regex"));
    let c = header.captures(&mask[start..])?;
    let counter = c.get(1)?.as_str();
    if c.get(3)?.as_str() != counter { return None; }
    let first = c.get(2)?.as_str().parse::<u64>().ok()?;
    let limit = c.get(4)?.as_str().parse::<u64>().ok()?;
    let update: String = c.get(5)?.as_str().chars().filter(|c| !c.is_whitespace()).collect();
    let step = if update == format!("++{counter}") || update == format!("{counter}++") { 1 }
        else { update.strip_prefix(&format!("{counter}+="))?.parse::<u64>().ok()? };
    let int_max = i32::MAX as u64;
    if step == 0 || first > int_max || limit > int_max || step > int_max { return None; }
    let iterations = if first >= limit { 0 } else { (limit - first).div_ceil(step) };
    // Reject arithmetic overflow on the final counter update.
    if first.checked_add(iterations.checked_mul(step)?)? > int_max { return None; }
    let opening = start + c.get(0)?.end() - 1;
    let end = balanced_body_end(mask, opening)?;
    let whole_loop = &mask[start..end];
    if has_directive(&lexical[start..end]) ||
        macros.iter().any(|name| !token_occurrences(whole_loop, name).is_empty()) ||
        counter_may_be_written(&mask[opening+1..end-1], counter)
    {
        return None;
    }

    // An in/out parameter or a builtin with a mutable argument could write
    // the counter indirectly. Use a deliberately conservative proof: no
    // such user function qualifiers anywhere (ordinary fragment output
    // declarations are harmless), and no relevant mutable builtin in this
    // body. The old upper-bound check remains when proof is unavailable.
    static OUTPUT: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let output = OUTPUT.get_or_init(|| Regex::new(
        r"(?m)^[ \t]*out[ \t]+[A-Za-z_]\w*[ \t]+[A-Za-z_]\w*[ \t]*;"
    ).expect("plain fragment output regex"));
    let without_outputs = output.replace_all(lexical, "");
    if contains_identifier(&without_outputs, "out") || contains_identifier(&without_outputs, "inout") {
        return None;
    }
    static MUTABLE_BUILTIN: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let mutable_builtin = MUTABLE_BUILTIN.get_or_init(|| Regex::new(
        r"\b(?:modf|frexp|uaddCarry|usubBorrow|umulExtended|imulExtended|atomic\w*|imageAtomic\w*)\b"
    ).expect("mutable GLSL builtin regex"));
    if mutable_builtin.is_match(whole_loop) { return None; }
    Some(iterations)
}

fn inside_proven_unused_helper(mask: &str, lexical: &str, loop_start: usize) -> bool {
    // Prove only the simplest dead-code case: the helper's identifier
    // appears exactly once in lexical source (its own definition). Count
    // references in directives too, so macro aliases cannot hide calls.
    // A prototype, overload, call from another helper or any ambiguity
    // prevents exemption. This is not general call-graph elimination.
    static FUNCTION: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let function = FUNCTION.get_or_init(|| Regex::new(
        r"(?m)^[ \t]*[A-Za-z_]\w*\s+([A-Za-z_]\w*)\s*\([^;{}]*\)\s*\{"
    ).expect("simple GLSL function definition regex"));
    for c in function.captures_iter(&mask[..]) {
        let Some(header) = c.get(0) else { continue; };
        if header.end() > loop_start { break; }
        let Some(name) = c.get(1) else { continue; };
        if matches!(name.as_str(), "main" | "mainImage" | "if" | "for" | "while" | "switch") {
            continue;
        }
        let opening = header.end() - 1;
        let Some(end) = balanced_body_end(mask, opening) else { continue; };
        if loop_start >= end { continue; }
        if has_directive(&lexical[header.start()..end]) { continue; }
        // An ordinary function must be at file scope. Flat brace counting
        // is intentionally conservative around conditional definitions.
        let mut depth = 0i32;
        for b in mask[..header.start()].bytes() {
            if b == b'{' { depth += 1; }
            if b == b'}' { depth -= 1; }
        }
        if depth == 0 && token_occurrences(lexical, name.as_str()).len() == 1 {
            return true;
        }
    }
    false
}

// Delimiter validation is a preflight heuristic, not a GLSL preprocessor.
// A conditional block contributes one branch, never the concatenation of
// all of its mutually exclusive alternatives. Evaluate simple version and
// integer tests exactly; keep other macro conditions indeterminate.
//
// The real driver still validates syntax after macro expansion. If we
// cannot resolve a condition, do not reject a shader when any possible
// branch path has balanced delimiters. Source/loop safety scans above
// continue to inspect the original comment-masked source, independently.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
struct DelimiterDepth {
    braces: i32,
    parentheses: i32,
    brackets: i32,
}

impl DelimiterDepth {
    fn feed(&mut self, line: &str) -> Result<(), &'static str> {
        for byte in line.bytes() {
            match byte {
                b'{' => self.braces += 1,
                b'}' => {
                    self.braces -= 1;
                    if self.braces < 0 { return Err("Unbalanced closing brace detected"); }
                }
                b'(' => self.parentheses += 1,
                b')' => {
                    self.parentheses -= 1;
                    if self.parentheses < 0 { return Err("Unbalanced closing parenthesis detected"); }
                }
                b'[' => self.brackets += 1,
                b']' => {
                    self.brackets -= 1;
                    if self.brackets < 0 { return Err("Unbalanced closing bracket detected"); }
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn end_error(self) -> Option<&'static str> {
        if self.braces != 0 { Some("Unbalanced braces detected") }
        else if self.parentheses != 0 { Some("Unbalanced parentheses detected") }
        else if self.brackets != 0 { Some("Unbalanced brackets detected") }
        else { None }
    }
}

fn preprocessor_directive(line: &str) -> Option<(&str, &str)> {
    let directive = line.trim_start().strip_prefix('#')?.trim_start();
    let end = directive.find(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .unwrap_or(directive.len());
    Some((&directive[..end], directive[end..].trim()))
}

pub(crate) fn has_conditional_directives(source: &str) -> bool {
    mask_comments_and_strings(source).lines().any(|line| {
        preprocessor_directive(line).is_some_and(|(name, _)| {
            matches!(name, "if" | "ifdef" | "ifndef")
        })
    })
}

fn known_condition(name: &str, expression: &str, version: u32) -> Option<bool> {
    if name == "ifdef" || name == "ifndef" {
        // __VERSION__ is predefined in GLSL. Other symbols depend on the
        // actual driver and source-defined macros, so leave them unknown.
        return (expression == "__VERSION__").then_some(name == "ifdef");
    }
    let mut text = expression.trim();
    while let Some(inner) = text.strip_prefix('(').and_then(|s| s.strip_suffix(')')) {
        text = inner.trim();
    }
    if let Ok(value) = text.parse::<i64>() {
        return Some(value != 0);
    }
    static COMPARE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let regex = COMPARE.get_or_init(|| {
        Regex::new(r"^(__VERSION__|[0-9]+)\s*(<=|>=|==|!=|<|>)\s*(__VERSION__|[0-9]+)$")
            .expect("GLSL version-condition regex")
    });
    let captures = regex.captures(text)?;
    let operand = |s: &str| if s == "__VERSION__" { Some(i64::from(version)) } else { s.parse().ok() };
    let left = operand(captures.get(1)?.as_str())?;
    let right = operand(captures.get(3)?.as_str())?;
    Some(match captures.get(2)?.as_str() {
        "<" => left < right,
        "<=" => left <= right,
        ">" => left > right,
        ">=" => left >= right,
        "==" => left == right,
        "!=" => left != right,
        _ => return None,
    })
}

#[derive(Default)]
struct ConditionalDepth {
    remaining: Vec<DelimiterDepth>,
    completed: Vec<DelimiterDepth>,
    saw_else: bool,
}

fn partition_branch(active: &mut Vec<DelimiterDepth>, condition: Option<bool>) -> Vec<DelimiterDepth> {
    match condition {
        Some(true) => Vec::new(),
        Some(false) => std::mem::take(active),
        None => active.clone(),
    }
}

fn merge_depths(into: &mut Vec<DelimiterDepth>, from: &mut Vec<DelimiterDepth>) {
    into.append(from);
    into.sort_unstable();
    into.dedup();
}

fn conditional_structural_error(source: &str, ordinary_mask: &str, require_main_image: bool) -> Option<String> {
    let lexical = mask_comments_and_strings(source);
    if !lexical.lines().any(|line| {
        preprocessor_directive(line).is_some_and(|(name, _)| matches!(name, "if" | "ifdef" | "ifndef"))
    }) {
        return structural_error(ordinary_mask);
    }

    // ShaderToy is wrapped in GLSL 330 by this module. A native shader keeps
    // its own #version; GLSL's default in the absence of one is 110.
    let version = if require_main_image { 330 } else {
        lexical.lines().find_map(|line| {
            let (name, rest) = preprocessor_directive(line)?;
            if name == "version" { rest.split_whitespace().next()?.parse::<u32>().ok() }
            else { None }
        }).unwrap_or(110)
    };
    let mut active = vec![DelimiterDepth::default()];
    let mut stack: Vec<ConditionalDepth> = Vec::new();
    let mut closing_error = None;
    let mut in_continuation = false;

    // Bound the heuristic on adversarial or unusually complex source.
    // Limit exhaustion defers delimiter validation to actual GL compilation;
    // it does not bypass the independent source-size or loop safety checks.
    const MAX_DEPTHS: usize = 64;
    const MAX_NESTING: usize = 128;

    for line in lexical.lines() {
        let continuation = line.trim_end().ends_with('\\');
        if in_continuation {
            in_continuation = continuation;
            continue;
        }
        if let Some((name, expression)) = preprocessor_directive(line) {
            in_continuation = continuation;
            match name {
                "if" | "ifdef" | "ifndef" => {
                    if stack.len() >= MAX_NESTING { return None; }
                    let condition = if continuation { None } else { known_condition(name, expression, version) };
                    let remaining = partition_branch(&mut active, condition);
                    stack.push(ConditionalDepth { remaining, ..Default::default() });
                }
                "elif" => {
                    let frame = stack.last_mut()?;
                    if frame.saw_else { return None; }
                    merge_depths(&mut frame.completed, &mut active);
                    active = std::mem::take(&mut frame.remaining);
                    let condition = if continuation { None } else { known_condition(name, expression, version) };
                    frame.remaining = partition_branch(&mut active, condition);
                }
                "else" => {
                    let frame = stack.last_mut()?;
                    if frame.saw_else { return None; }
                    frame.saw_else = true;
                    merge_depths(&mut frame.completed, &mut active);
                    active = std::mem::take(&mut frame.remaining);
                }
                "endif" => {
                    let mut frame = stack.pop()?;
                    merge_depths(&mut active, &mut frame.completed);
                    merge_depths(&mut active, &mut frame.remaining);
                }
                _ => {}
            }
            if active.len() > MAX_DEPTHS || stack.last().is_some_and(|f| f.completed.len() > MAX_DEPTHS) {
                return None;
            }
        } else {
            active.retain_mut(|depth| match depth.feed(line) {
                Ok(()) => true,
                Err(reason) => {
                    closing_error.get_or_insert(reason);
                    false
                }
            });
        }
    }
    if !stack.is_empty() {
        // Malformed preprocessor nesting is diagnosed by the GL compiler.
        return None;
    }
    if active.iter().any(|depth| depth.end_error().is_none()) {
        None
    } else if let Some(depth) = active.first() {
        depth.end_error().map(str::to_owned)
    } else {
        closing_error.map(str::to_owned)
    }
}

fn structural_error(source: &str) -> Option<String> {
    let mut braces = 0_i32;
    let mut parentheses = 0_i32;
    let mut brackets = 0_i32;

    for byte in source.bytes() {
        match byte {
            b'{' => braces += 1,
            b'}' => {
                braces -= 1;
                if braces < 0 {
                    return Some("Unbalanced closing brace detected".into());
                }
            }
            b'(' => parentheses += 1,
            b')' => {
                parentheses -= 1;
                if parentheses < 0 {
                    return Some("Unbalanced closing parenthesis detected".into());
                }
            }
            b'[' => brackets += 1,
            b']' => {
                brackets -= 1;
                if brackets < 0 {
                    return Some("Unbalanced closing bracket detected".into());
                }
            }
            _ => {}
        }
    }

    if braces != 0 {
        Some("Unbalanced braces detected".into())
    } else if parentheses != 0 {
        Some("Unbalanced parentheses detected".into())
    } else if brackets != 0 {
        Some("Unbalanced brackets detected".into())
    } else {
        None
    }
}

fn wrap_shadertoy_main_image(source: &str) -> String {
    format!(
        r#"#version 330 core

out vec4 fragColor;

uniform float iTime;
uniform float iTimeDelta;
uniform vec3 iResolution;
uniform vec3 iChannelResolution[4];
uniform vec4 iMouse;
uniform int iFrame;
uniform sampler2D iChannel0;
uniform sampler2D iChannel1;
uniform sampler2D iChannel2;
uniform sampler2D iChannel3;

{}

void main() {{
    mainImage(fragColor, gl_FragCoord.xy);
    fragColor.a = 1.0;
}}
"#,
        source
    )
}

#[derive(Debug)]
struct Edit {
    start: usize,
    end: usize,
    replacement: String,
}

fn apply_edits(source: &str, mut edits: Vec<Edit>) -> String {
    edits.sort_by(|left, right| right.start.cmp(&left.start));
    let mut output = source.to_string();
    for edit in edits {
        output.replace_range(edit.start..edit.end, &edit.replacement);
    }
    output
}

fn replace_code_identifier(
    source: &str,
    original: &str,
    replacement: &str,
    applied: &mut Vec<String>,
) -> String {
    let mask = code_mask(source);
    let regex = Regex::new(&format!(r"\b{}\b", regex::escape(original)))
        .expect("code-identifier replacement regex");

    let edits = regex
        .find_iter(&mask)
        .map(|matched| Edit {
            start: matched.start(),
            end: matched.end(),
            replacement: replacement.to_string(),
        })
        .collect::<Vec<_>>();

    if !edits.is_empty() {
        applied.push(format!("replace-{original}"));
    }

    apply_edits(source, edits)
}

fn contains_identifier(source: &str, identifier: &str) -> bool {
    Regex::new(&format!(r"\b{}\b", regex::escape(identifier)))
        .expect("identifier-detection regex")
        .is_match(source)
}

fn zero_value(variable_type: &str) -> String {
    match variable_type {
        "float" => "0.0".into(),
        "int" => "0".into(),
        _ => format!("{variable_type}(0.0)"),
    }
}

fn split_top_level_declarators(source: &str) -> Vec<(usize, usize)> {
    let bytes = source.as_bytes();
    let mut ranges = Vec::new();
    let mut range_start = 0;
    let mut parentheses = 0_i32;
    let mut brackets = 0_i32;
    let mut braces = 0_i32;

    for (index, byte) in bytes.iter().enumerate() {
        match byte {
            b'(' => parentheses += 1,
            b')' => parentheses -= 1,
            b'[' => brackets += 1,
            b']' => brackets -= 1,
            b'{' => braces += 1,
            b'}' => braces -= 1,
            b',' if parentheses == 0 && brackets == 0 && braces == 0 => {
                ranges.push((range_start, index));
                range_start = index + 1;
            }
            _ => {}
        }
    }

    ranges.push((range_start, source.len()));
    ranges
}

fn is_inside_struct_body(source: &str, position: usize) -> bool {
    let bytes = source.as_bytes();
    let mut brace_stack = Vec::new();
    let struct_regex = Regex::new(r"\bstruct(?:\s+[A-Za-z_]\w*)?\s*$")
        .expect("GLSL struct-context regex");

    for (index, byte) in bytes[..position].iter().enumerate() {
        match byte {
            b'{' => {
                let prefix = &source[..index];
                let declaration_start = prefix
                    .rfind(|character| matches!(character, ';' | '{' | '}'))
                    .map_or(0, |delimiter| delimiter + 1);
                let declaration_prefix = prefix[declaration_start..].trim();
                brace_stack.push(struct_regex.is_match(declaration_prefix));
            }
            b'}' => {
                brace_stack.pop();
            }
            _ => {}
        }
    }

    brace_stack.last().copied().unwrap_or(false)
}

fn has_top_level_assignment(source: &str) -> bool {
    let bytes = source.as_bytes();
    let mut parentheses = 0_i32;
    let mut brackets = 0_i32;
    let mut braces = 0_i32;

    for byte in bytes {
        match byte {
            b'(' => parentheses += 1,
            b')' => parentheses -= 1,
            b'[' => brackets += 1,
            b']' => brackets -= 1,
            b'{' => braces += 1,
            b'}' => braces -= 1,
            b'=' if parentheses == 0 && brackets == 0 && braces == 0 => {
                return true;
            }
            _ => {}
        }
    }

    false
}

fn end_of_current_scope(mask: &str, start: usize) -> usize {
    let bytes = mask.as_bytes();
    let mut depth = 0_i32;

    for byte in &bytes[..start] {
        match byte {
            b'{' => depth += 1,
            b'}' => depth -= 1,
            _ => {}
        }
    }

    let target_depth = depth;

    for (offset, byte) in bytes[start..].iter().enumerate() {
        match byte {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth < target_depth {
                    return start + offset;
                }
            }
            _ => {}
        }
    }

    mask.len()
}

fn first_compound_use(source: &str, variable_name: &str) -> Option<usize> {
    let escaped_name = regex::escape(variable_name);
    let suffix = Regex::new(&format!(
        r"\b{escaped_name}\s*(\+=|-=|\*=|/=|%=|\+\+|--)"
    ))
    .expect("compound suffix-use regex")
    .find(source)
    .map(|matched| matched.start());

    let prefix = Regex::new(&format!(r"(\+\+|--)\s*\b{escaped_name}\b"))
        .expect("compound prefix-use regex")
        .find(source)
        .map(|matched| matched.start());

    match (suffix, prefix) {
        (Some(first), Some(second)) => Some(first.min(second)),
        (Some(position), None) | (None, Some(position)) => Some(position),
        _ => None,
    }
}

fn first_plain_assignment(source: &str, variable_name: &str) -> Option<usize> {
    let regex = Regex::new(&format!(
        r"\b{}\s*=",
        regex::escape(variable_name)
    ))
    .expect("plain assignment regex");

    for matched in regex.find_iter(source) {
        if source.as_bytes().get(matched.end()).copied() != Some(b'=') {
            return Some(matched.start());
        }
    }

    None
}

fn code_mask(source: &str) -> String {
    let mut output = mask_comments_and_strings(source).into_bytes();
    mask_preprocessor_lines(&mut output);
    String::from_utf8(output).expect("GLSL mask remains UTF-8")
}

fn mask_comments_and_strings(source: &str) -> String {
    #[derive(Clone, Copy)]
    enum State {
        Code,
        LineComment,
        BlockComment,
        String,
    }

    let bytes = source.as_bytes();
    let mut output = bytes.to_vec();
    let mut state = State::Code;
    let mut index = 0;

    while index < bytes.len() {
        match state {
            State::Code => {
                if bytes[index] == b'/'
                    && index + 1 < bytes.len()
                    && bytes[index + 1] == b'/'
                {
                    output[index] = b' ';
                    output[index + 1] = b' ';
                    state = State::LineComment;
                    index += 2;
                } else if bytes[index] == b'/'
                    && index + 1 < bytes.len()
                    && bytes[index + 1] == b'*'
                {
                    output[index] = b' ';
                    output[index + 1] = b' ';
                    state = State::BlockComment;
                    index += 2;
                } else if bytes[index] == b'"' {
                    output[index] = b' ';
                    state = State::String;
                    index += 1;
                } else {
                    index += 1;
                }
            }
            State::LineComment => {
                if bytes[index] == b'\n' {
                    state = State::Code;
                } else {
                    output[index] = b' ';
                }
                index += 1;
            }
            State::BlockComment => {
                if bytes[index] == b'*'
                    && index + 1 < bytes.len()
                    && bytes[index + 1] == b'/'
                {
                    output[index] = b' ';
                    output[index + 1] = b' ';
                    state = State::Code;
                    index += 2;
                } else {
                    if bytes[index] != b'\n' {
                        output[index] = b' ';
                    }
                    index += 1;
                }
            }
            State::String => {
                if bytes[index] == b'\\' && index + 1 < bytes.len() {
                    output[index] = b' ';
                    if bytes[index + 1] != b'\n' {
                        output[index + 1] = b' ';
                    }
                    index += 2;
                } else if bytes[index] == b'"' {
                    output[index] = b' ';
                    state = State::Code;
                    index += 1;
                } else {
                    if bytes[index] != b'\n' {
                        output[index] = b' ';
                    }
                    index += 1;
                }
            }
        }
    }

    String::from_utf8(output).expect("GLSL mask remains UTF-8")
}

fn mask_preprocessor_lines(bytes: &mut [u8]) {
    let mut line_start = 0;

    while line_start < bytes.len() {
        let line_end = bytes[line_start..]
            .iter()
            .position(|byte| *byte == b'\n')
            .map(|offset| line_start + offset)
            .unwrap_or(bytes.len());

        let first_non_whitespace = (line_start..line_end)
            .find(|index| bytes[*index] != b' ' && bytes[*index] != b'\t');

        if let Some(index) = first_non_whitespace {
            if bytes[index] == b'#' {
                bytes[line_start..line_end].fill(b' ');
            }
        }

        line_start = if line_end < bytes.len() {
            line_end + 1
        } else {
            bytes.len()
        };
    }
}


#[cfg(test)]
mod conditional_validation_tests {
    use super::*;

    fn native(source: &str) -> Vec<String> {
        analyze_native_shader(source).1
    }

    #[test]
    fn version_specific_loop_headers_share_body() {
        let body = "#if __VERSION__ < 130\nfor(int i=0;i<10;++i){\n#else\nfor(int i=0;i<5;++i){\n#endif\n}\n";
        for version in [120, 330] {
            let source = format!("#version {version}\nvoid main(){{\n{body}}}\n");
            assert_eq!(structural_error(&code_mask(&source)).as_deref(), Some("Unbalanced braces detected"));
            assert!(native(&source).is_empty());
        }
    }

    #[test]
    fn real_polyomino_helper_passes_both_versions() {
        let module: serde_json::Value = serde_json::from_str(include_str!(
            "../assets/maker/modules/patterns/polyomino_tiling_field_2d.smmod"
        )).unwrap();
        let helper = module["helpers"].as_str().unwrap();
        for version in [120, 330] {
            let source = format!("#version {version}\nuniform vec2 u_resolution;\n{helper}\nvoid main(){{}}");
            assert!(native(&source).is_empty());
        }
    }

    #[test]
    fn selected_branch_still_rejects_real_unbalanced_delimiters() {
        let body = "#if __VERSION__ < 130\nvoid main(){}\n#else\nvoid main(){\n#endif";
        assert!(native(&format!("#version 120\n{body}")).is_empty());
        assert_eq!(native(&format!("#version 330 core\n{body}")), ["Unbalanced braces detected"]);
        for (source, expected) in [
            ("void main(){", "Unbalanced braces detected"),
            ("void main(){}}", "Unbalanced closing brace detected"),
            ("void main(){f(}", "Unbalanced parentheses detected"),
            ("void main(){f);}", "Unbalanced closing parenthesis detected"),
            ("void main(){a[;}", "Unbalanced brackets detected"),
            ("void main(){a];}", "Unbalanced closing bracket detected"),
        ] {
            assert_eq!(native(source), [expected]);
        }
    }

    #[test]
    fn nested_unknown_and_elif_alternatives_preserve_possible_depths() {
        let source = "#version 330 core\nvoid main(){\n#if FEATURE\n{\n#if OTHER\n(\n#else\n(\n#endif\n#elif __VERSION__ >= 330\n{(\n#else\nignored\n#endif\n);}\n}";
        assert!(native(source).is_empty());
        let unknown = "void main(){\n#ifdef FEATURE\n{\n#else\n{\n#endif\n}\n}";
        assert!(native(unknown).is_empty());
        let all_broken = "void main(){\n#ifdef FEATURE\n{\n#else\n{\n#endif\n}";
        assert_eq!(native(all_broken), ["Unbalanced braces detected"]);
        let implicit_else = "void main(){\n#if 0\n{{\n#endif\n}";
        assert!(native(implicit_else).is_empty());
    }

    #[test]
    fn comments_strings_continuations_and_version_are_handled() {
        let source = "#version 330 core\n// #if 0\n/* #else { */\n#define NOTE \\\n   { ( [\n#if (__VERSION__ >= 130)\nvoid main(){}\n#else\nvoid main(){\n#endif";
        assert!(native(source).is_empty());
        let source = "#version 330 core\n# if __VERSION__ < 130\nvoid main(){\n# elif 330 == __VERSION__\nvoid main(){}\n# else\nvoid main(){\n# endif";
        assert!(native(source).is_empty());
    }

    #[test]
    fn shadertoy_uses_wrapper_version_and_safety_checks_are_unchanged() {
        let source = "void mainImage(out vec4 c, vec2 p){\n#if __VERSION__ < 130\n{\n#else\n{\n#endif\nc=vec4(1.0);\n}\n}";
        assert!(preprocess_shader_with_report(source).rejection_reasons.is_empty());
        let source = "#version 330 core\nvoid main(){\n#if FEATURE\n{\n#else\n{\n#endif\nwhile(true){}\nfor(int i=0;i<5000;++i){}\n}\n}";
        let reasons = native(source);
        assert!(reasons.iter().any(|r| r.contains("Potentially nonterminating while loop")));
        assert!(reasons.iter().any(|r| r.contains("exceeds safety limit")));
        assert!(!reasons.iter().any(|r| r.contains("Unbalanced")));
    }
}

#[cfg(test)]
mod large_loop_validation_tests {
    use super::*;

    fn reasons(source: &str) -> Vec<String> { analyze_native_shader(source).1 }
    fn rejects_bound(source: &str, bound: u64) -> bool {
        reasons(source).iter().any(|r| r == &format!("Constant loop bound {bound} exceeds safety limit {MAX_CONSTANT_LOOP_BOUND}"))
    }

    #[test]
    fn literal_stride_counts_iterations_without_increasing_active_limit() {
        let source = "#version 330 core\nout vec4 fragColor;\nvoid main(){int sum=0;for(int block=0;block<4096;block+=64){sum+=block;}fragColor=vec4(float(sum));}";
        assert!(reasons(source).is_empty());
        assert!(reasons("void main(){for(int i=4096;i<4100;++i){}}").is_empty());
        assert!(reasons("void main(){for(int i=0;i<4096;i+=2){}}").is_empty());
        assert!(rejects_bound("void main(){for(int i=0;i<4097;i+=2){}}",4097));
        assert!(rejects_bound("void main(){for(int i=0;i<2049;++i){}}",2049));
        // Counter updates after the last accepted iteration cannot overflow.
        assert!(rejects_bound("void main(){for(int i=2147483645;i<2147483647;i+=4){}}",2147483647));
    }

    #[test]
    fn ambiguous_or_mutable_loop_counters_keep_old_rejection() {
        for source in [
            "void main(){for(int i=0;i<4096;i+=0){}}",
            "void main(){for(int i=0;i<4096;i+=64){i--;}}",
            "void main(){for(int i=0;i<4096;i+=64){(i)=0;}}",
            "void main(){for(int i=0;i<4096;i+=64){--(i);}}",
            "void main(){int j=0;for(int i=0;j<4096;i+=64){}}",
            "void f(inout int a){a=0;}\nvoid main(){for(int i=0;i<4096;i+=64){f(i);}}",
            "void main(){for(int i=0;i<4096;i+=64){float f=frexp(2.0,i);}}",
            "#define RESET i\nvoid main(){for(int i=0;i<4096;i+=64){RESET=0;}}",
            "void main(){for(int i=0;i<4096;i+=64){\n#if FEATURE\ni=0;\n#endif\n}}",
        ] {
            assert!(rejects_bound(source,4096), "{source}: {:?}", reasons(source));
        }
    }

    #[test]
    fn only_proven_unreferenced_helpers_get_the_bounded_exception() {
        let helper = "float expensive(){float a=0.0;for(int i=0;i<4681;++i){a+=float(i);}return a;}\n";
        assert!(reasons(&format!("{helper}void main(){{}}")).is_empty());
        assert!(rejects_bound(&format!("{helper}void main(){{float z=expensive();}}"),4681));
        assert!(rejects_bound(&format!("{helper}float f(){{return expensive();}}\nvoid main(){{float z=f();}}"),4681));
        assert!(rejects_bound(&format!("#define CALL expensive\n{helper}void main(){{float z=CALL();}}"),4681));
        assert!(rejects_bound(&format!("float expensive();\n{helper}void main(){{}}"),4681));
        assert!(rejects_bound(&format!("#extension GL_ARB_shader_subroutine : enable\n{helper}void main(){{}}"),4681));
        assert!(rejects_bound(&format!("subroutine float Func();\n{helper}void main(){{}}"),4681));
        assert!(rejects_bound("float expensive(){for(int i=0;i<8193;++i){}return 0.0;}\nvoid main(){}",8193));
        assert!(rejects_bound("void mainImage(out vec4 c,vec2 p){for(int i=0;i<4681;++i){}c=vec4(1.0);}",4681));
    }

    #[test]
    fn independent_safety_checks_and_previous_conditional_fix_remain() {
        let r = reasons("float unused(){while(true){} return 0.0;}\nvoid main(){for(;;){}}");
        assert!(r.iter().any(|x| x.contains("nonterminating while")));
        assert!(r.iter().any(|x| x.contains("nonterminating for")));
        let r = reasons("void main(){\n#if __VERSION__ < 130\nfor(int i=0;i<5;++i){\n#else\nfor(int i=0;i<2;++i){\n#endif\n}\n}");
        assert!(r.is_empty());
        let many = format!("void main(){{{}}}", "for(int i=0;i<4096;i+=64){}".repeat(65));
        assert!(rejects_bound(&many,4096));
        let oversized = format!("void main(){{for(int i=0;i<4096;i+=64){{}}}}//{}", "x".repeat(MAX_SHADER_SOURCE_BYTES));
        let r = reasons(&oversized);
        assert!(r.iter().any(|reason| reason.contains("Shader source is too large")));
    }
}
