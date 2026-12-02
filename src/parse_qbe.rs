//! Semantic model and contextual rules for Policy List Query By Example.
//!
//! This module deliberately does not access SQLite and does not draw egui
//! controls.  It is the single authority for:
//! - queryable fields,
//! - context-valid operators,
//! - value-editor kinds,
//! - simple/compound query classification,
//! - blank/default QBE state,
//! - structural validation.
//!
//! SQL construction will be added here after the UI semantics are approved.
//! query_database.rs will remain responsible for executing the resulting
//! parameterized database query.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QbeField {
    PolicyName,
    PlaylistName,
    ShaderAddedDate,
    PolicyCreatedDate,
    PolicyModifiedDate,
    PlaylistCreatedDate,
    PlaylistModifiedDate,
    ShaderFilename,
    ShaderType,
    PolicyTarget,
    Status,
    Texture,
    Palette,
    RenderedFps,
    AnimationSpeed,
    StartingOffset,
    RenderScale,
    AntiAliasing,
    Dithering,
    ColorPrecision,
    BloomMode,
    AudioMotionEffect,
    BloomFrequencyInvert,
}


impl QbeField {

    pub const ALL: &'static [Self] = &[
        Self::PolicyName,
        Self::PlaylistName,
        Self::ShaderAddedDate,
        Self::PolicyCreatedDate,
        Self::PolicyModifiedDate,
        Self::PlaylistCreatedDate,
        Self::PlaylistModifiedDate,
        Self::ShaderFilename,
        Self::ShaderType,
        Self::PolicyTarget,
        Self::Status,
        Self::Texture,
        Self::Palette,
        Self::RenderedFps,
        Self::AnimationSpeed,
        Self::StartingOffset,
        Self::RenderScale,
        Self::AntiAliasing,
        Self::Dithering,
        Self::ColorPrecision,
        Self::BloomMode,
        Self::AudioMotionEffect,
        Self::BloomFrequencyInvert,
    ];


    pub fn label(
        self,
    ) -> String {

        match self {
            Self::PolicyName =>
                crate::manage_localization::runtime_text("qbe.field.policy_name"),

            Self::PlaylistName =>
                crate::manage_localization::runtime_text("qbe.field.playlist_name"),

            Self::ShaderAddedDate =>
                crate::manage_localization::runtime_text("qbe.field.shader_added_date"),

            Self::PolicyCreatedDate =>
                crate::manage_localization::runtime_text("qbe.field.policy_created_date"),

            Self::PolicyModifiedDate =>
                crate::manage_localization::runtime_text("qbe.field.policy_modified_date"),

            Self::PlaylistCreatedDate =>
                crate::manage_localization::runtime_text("qbe.field.playlist_created_date"),

            Self::PlaylistModifiedDate =>
                crate::manage_localization::runtime_text("qbe.field.playlist_modified_date"),

            Self::ShaderFilename =>
                crate::manage_localization::runtime_text("qbe.field.shader_filename"),

            Self::ShaderType =>
                crate::manage_localization::runtime_text("qbe.field.shader_type"),

            Self::PolicyTarget =>
                crate::manage_localization::runtime_text("qbe.field.policy_target"),

            Self::Status =>
                crate::manage_localization::runtime_text("qbe.field.status"),

            Self::Texture =>
                crate::manage_localization::runtime_text("qbe.field.texture"),

            Self::Palette =>
                crate::manage_localization::runtime_text("qbe.field.palette"),

            Self::RenderedFps =>
                crate::manage_localization::runtime_text("qbe.field.rendered_fps"),

            Self::AnimationSpeed =>
                crate::manage_localization::runtime_text("qbe.field.animation_speed"),

            Self::StartingOffset =>
                crate::manage_localization::runtime_text("qbe.field.starting_offset"),

            Self::RenderScale =>
                crate::manage_localization::runtime_text("qbe.field.render_scale"),

            Self::AntiAliasing =>
                crate::manage_localization::runtime_text("qbe.field.anti_aliasing"),

            Self::Dithering =>
                crate::manage_localization::runtime_text("qbe.field.dithering"),

            Self::ColorPrecision =>
                crate::manage_localization::runtime_text("qbe.field.color_precision"),

            Self::BloomMode =>
                crate::manage_localization::runtime_text("qbe.field.audiovisual_effect"),

            Self::AudioMotionEffect =>
                crate::manage_localization::runtime_text_or_factory_english("qbe.field.audio_motion_effect"),

            Self::BloomFrequencyInvert =>
                crate::manage_localization::runtime_text("qbe.field.invert_frequency_mapping"),
        }
    }
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QbeOperator {
    Is,
    Eq,
    Ne,
    Like,
    NotLike,
    Lt,
    Le,
    Gt,
    Ge,
}


impl QbeOperator {

    pub fn label(
        self,
    ) -> String {

        match self {
            Self::Is =>
                crate::manage_localization::runtime_text("qbe.operator.is"),

            Self::Eq =>
                crate::manage_localization::runtime_text("qbe.operator.eq"),

            Self::Ne =>
                crate::manage_localization::runtime_text("qbe.operator.ne"),

            Self::Like =>
                crate::manage_localization::runtime_text("qbe.operator.like"),

            Self::NotLike =>
                crate::manage_localization::runtime_text("qbe.operator.not_like"),

            Self::Lt =>
                crate::manage_localization::runtime_text("qbe.operator.lt"),

            Self::Le =>
                crate::manage_localization::runtime_text("qbe.operator.le"),

            Self::Gt =>
                crate::manage_localization::runtime_text("qbe.operator.gt"),

            Self::Ge =>
                crate::manage_localization::runtime_text("qbe.operator.ge"),
        }
    }
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QbeConditional {
    And,
    Or,
}


impl QbeConditional {

    pub const ALL: &'static [Self] = &[
        Self::And,
        Self::Or,
    ];


    pub fn label(
        self,
    ) -> String {

        match self {
            Self::And =>
                crate::manage_localization::runtime_text("qbe.conditional.and"),

            Self::Or =>
                crate::manage_localization::runtime_text("qbe.conditional.or"),
        }
    }

    pub const fn sql_token(
        self,
    ) -> &'static str {

        match self {
            Self::And =>
                "AND",

            Self::Or =>
                "OR",
        }
    }
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QbeQueryKind {
    Empty,
    Simple,
    Compound,
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QbeValueKind {
    Boolean,
    Text,
    Integer,
    Decimal,
    Date,
    ShaderType,
    PolicyTarget,
    PlaylistName,
    TextureName,
    PaletteName,
    Status,
    AntiAliasing,
    Dithering,
    ColorPrecision,
    BloomMode,
    AudioMotionEffect,
}


#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QbeClause {
    pub field: Option<QbeField>,
    pub operator: Option<QbeOperator>,
    pub value: String,
}


impl QbeClause {

    pub fn clear(
        &mut self,
    ) {

        *self =
            Self::default();
    }


    pub fn is_blank(
        &self,
    ) -> bool {

        self.field.is_none()
            && self.operator.is_none()
            && self.value.trim().is_empty()
    }


    pub fn is_complete(
        &self,
    ) -> bool {

        let (
            Some(field),
            Some(operator),
        ) = (
            self.field,
            self.operator,
        )
        else {
            return false;
        };


        operator_is_valid(
            field,
            operator,
        )
            && !self.value.trim().is_empty()
    }


    pub fn normalize_after_field_change(
        &mut self,
    ) {

        let Some(field) =
            self.field
        else {
            self.operator =
                None;

            self.value.clear();

            return;
        };


        if let Some(operator) =
            self.operator
        {
            if !operator_is_valid(
                field,
                operator,
            ) {
                self.operator =
                    None;

                self.value.clear();
            }
        }
    }


    pub fn normalize_after_operator_change(
        &mut self,
    ) {

        let (
            Some(field),
            Some(operator),
        ) = (
            self.field,
            self.operator,
        )
        else {
            self.value.clear();

            return;
        };


        if !operator_is_valid(
            field,
            operator,
        ) {
            self.operator =
                None;

            self.value.clear();
        }
    }
}


#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QbeState {
    pub first: QbeClause,
    pub conditional: Option<QbeConditional>,
    pub second: QbeClause,
}


impl QbeState {

    pub fn clear(
        &mut self,
    ) {

        *self =
            Self::default();
    }


    pub fn normalize(
        &mut self,
    ) {

        self.first
            .normalize_after_field_change();

        self.first
            .normalize_after_operator_change();


        if !self.first.is_complete() {
            self.conditional =
                None;

            self.second.clear();

            return;
        }


        if self.conditional.is_none() {
            self.second.clear();

            return;
        }


        self.second
            .normalize_after_field_change();

        self.second
            .normalize_after_operator_change();
    }
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QbeValidationError {
    FirstFieldMissing,
    FirstOperatorMissing,
    FirstValueMissing,
    FirstOperatorInvalid,
    SecondFieldMissing,
    SecondOperatorMissing,
    SecondValueMissing,
    SecondOperatorInvalid,
}


impl QbeValidationError {

    pub fn message(
        self,
    ) -> String {

        match self {
            Self::FirstFieldMissing =>
                crate::manage_localization::runtime_text("qbe.validation.first_item_blank"),

            Self::FirstOperatorMissing =>
                crate::manage_localization::runtime_text("qbe.validation.first_operator_blank"),

            Self::FirstValueMissing =>
                crate::manage_localization::runtime_text("qbe.validation.first_value_blank"),

            Self::FirstOperatorInvalid =>
                crate::manage_localization::runtime_text("qbe.validation.first_operator_invalid"),

            Self::SecondFieldMissing =>
                crate::manage_localization::runtime_text("qbe.validation.second_item_blank"),

            Self::SecondOperatorMissing =>
                crate::manage_localization::runtime_text("qbe.validation.second_operator_blank"),

            Self::SecondValueMissing =>
                crate::manage_localization::runtime_text("qbe.validation.second_value_blank"),

            Self::SecondOperatorInvalid =>
                crate::manage_localization::runtime_text("qbe.validation.second_operator_invalid"),
        }
    }
}


const TEXT_OPERATORS: &[QbeOperator] = &[
    QbeOperator::Eq,
    QbeOperator::Ne,
    QbeOperator::Like,
    QbeOperator::NotLike,
];

const NUMERIC_OPERATORS: &[QbeOperator] = &[
    QbeOperator::Eq,
    QbeOperator::Ne,
    QbeOperator::Lt,
    QbeOperator::Le,
    QbeOperator::Gt,
    QbeOperator::Ge,
];

const ENUM_OPERATORS: &[QbeOperator] = &[
    QbeOperator::Eq,
    QbeOperator::Ne,
];

const BOOLEAN_OPERATORS: &[QbeOperator] = &[
    QbeOperator::Is,
];

const CONTEXTUAL_RESOURCE_OPERATORS: &[QbeOperator] = &[
    QbeOperator::Is,
    QbeOperator::Eq,
    QbeOperator::Ne,
    QbeOperator::Like,
    QbeOperator::NotLike,
];


pub const fn operators_for(
    field: QbeField,
) -> &'static [QbeOperator] {

    match field {
        QbeField::PolicyName
        | QbeField::ShaderFilename =>
            TEXT_OPERATORS,

        QbeField::PlaylistName =>
            TEXT_OPERATORS,

        QbeField::RenderedFps
        | QbeField::AnimationSpeed
        | QbeField::StartingOffset
        | QbeField::RenderScale
        | QbeField::ShaderAddedDate
        | QbeField::PolicyCreatedDate
        | QbeField::PolicyModifiedDate
        | QbeField::PlaylistCreatedDate
        | QbeField::PlaylistModifiedDate =>
            NUMERIC_OPERATORS,

        QbeField::Texture
        | QbeField::Palette =>
            CONTEXTUAL_RESOURCE_OPERATORS,

        QbeField::ShaderType
        | QbeField::PolicyTarget
        | QbeField::Status
        | QbeField::AntiAliasing
        | QbeField::Dithering
        | QbeField::ColorPrecision
        | QbeField::BloomMode
        | QbeField::AudioMotionEffect =>
            ENUM_OPERATORS,

        QbeField::BloomFrequencyInvert =>
            BOOLEAN_OPERATORS,
    }
}


pub fn operator_is_valid(
    field: QbeField,
    operator: QbeOperator,
) -> bool {

    operators_for(
        field
    )
    .contains(
        &operator
    )
}


pub const fn value_kind_for(
    field: QbeField,
    operator: QbeOperator,
) -> QbeValueKind {

    match (
        field,
        operator,
    ) {
        // Pattern searches accept arbitrary text rather than a catalog selection.
        (
            QbeField::PlaylistName
            | QbeField::Texture
            | QbeField::Palette,
            QbeOperator::Like | QbeOperator::NotLike,
        ) => {
            QbeValueKind::Text
        }

        (
            QbeField::Texture
            | QbeField::Palette,
            QbeOperator::Is,
        ) => {
            QbeValueKind::Boolean
        }

        (
            QbeField::Texture,
            _,
        ) => {
            QbeValueKind::TextureName
        }

        (
            QbeField::Palette,
            _,
        ) => {
            QbeValueKind::PaletteName
        }

        (
            QbeField::ShaderType,
            _,
        ) => {
            QbeValueKind::ShaderType
        }

        (
            QbeField::PolicyTarget,
            _,
        ) => {
            QbeValueKind::PolicyTarget
        }

        (
            QbeField::PlaylistName,
            _,
        ) => {
            QbeValueKind::PlaylistName
        }

        (
            QbeField::Status,
            _,
        ) => {
            QbeValueKind::Status
        }

        (
            QbeField::ShaderAddedDate
            | QbeField::PolicyCreatedDate
            | QbeField::PolicyModifiedDate
            | QbeField::PlaylistCreatedDate
            | QbeField::PlaylistModifiedDate,
            _,
        ) => {
            QbeValueKind::Date
        }


        (
            QbeField::RenderedFps,
            _,
        ) => {
            QbeValueKind::Integer
        }

        (
            QbeField::AnimationSpeed
            | QbeField::StartingOffset
            | QbeField::RenderScale,
            _,
        ) => {
            QbeValueKind::Decimal
        }

        (
            QbeField::AntiAliasing,
            _,
        ) => {
            QbeValueKind::AntiAliasing
        }

        (
            QbeField::Dithering,
            _,
        ) => {
            QbeValueKind::Dithering
        }

        (
            QbeField::ColorPrecision,
            _,
        ) => {
            QbeValueKind::ColorPrecision
        }

        (
            QbeField::BloomMode,
            _,
        ) => {
            QbeValueKind::BloomMode
        }

        (
            QbeField::AudioMotionEffect,
            _,
        ) => {
            QbeValueKind::AudioMotionEffect
        }

        (
            QbeField::BloomFrequencyInvert,
            _,
        ) => {
            QbeValueKind::Boolean
        }

        (
            QbeField::PolicyName
            | QbeField::ShaderFilename,
            _,
        ) => {
            QbeValueKind::Text
        }
    }
}


pub fn query_kind(
    state: &QbeState,
) -> QbeQueryKind {

    if state.first.is_blank()
        && state.conditional.is_none()
        && state.second.is_blank()
    {
        QbeQueryKind::Empty
    } else if state.conditional.is_some() {
        QbeQueryKind::Compound
    } else {
        QbeQueryKind::Simple
    }
}


pub fn validate(
    state: &QbeState,
) -> Result<QbeQueryKind, QbeValidationError> {

    if state.first.field.is_none() {
        return Err(
            QbeValidationError::FirstFieldMissing
        );
    }


    let first_field =
        state.first.field
            .expect(
                "first field checked above"
            );


    if state.first.operator.is_none() {
        return Err(
            QbeValidationError::FirstOperatorMissing
        );
    }


    let first_operator =
        state.first.operator
            .expect(
                "first operator checked above"
            );


    if !operator_is_valid(
        first_field,
        first_operator,
    ) {
        return Err(
            QbeValidationError::FirstOperatorInvalid
        );
    }


    if state.first.value.trim().is_empty() {
        return Err(
            QbeValidationError::FirstValueMissing
        );
    }


    if state.conditional.is_none() {
        return Ok(
            QbeQueryKind::Simple
        );
    }


    if state.second.field.is_none() {
        return Err(
            QbeValidationError::SecondFieldMissing
        );
    }


    let second_field =
        state.second.field
            .expect(
                "second field checked above"
            );


    if state.second.operator.is_none() {
        return Err(
            QbeValidationError::SecondOperatorMissing
        );
    }


    let second_operator =
        state.second.operator
            .expect(
                "second operator checked above"
            );


    if !operator_is_valid(
        second_field,
        second_operator,
    ) {
        return Err(
            QbeValidationError::SecondOperatorInvalid
        );
    }


    if state.second.value.trim().is_empty() {
        return Err(
            QbeValidationError::SecondValueMissing
        );
    }


    Ok(
        QbeQueryKind::Compound
    )
}

// ============================================================
// PARAMETERIZED SQL CONSTRUCTION
// ============================================================

#[derive(Clone, Debug, PartialEq)]
pub enum QbeSqlParameter {
    Text(String),
    Integer(i64),
    Real(f64),
}


#[derive(Clone, Debug, PartialEq)]
pub struct QbeSql {
    /// SQL boolean expression without the leading WHERE keyword.
    ///
    /// query_database.rs owns the canonical SELECT/JOIN statement and may
    /// append `WHERE {where_clause}` when this string is non-empty.
    pub where_clause: String,

    /// Positional bind values in the exact order of the `?` placeholders
    /// appearing in where_clause.
    pub parameters: Vec<QbeSqlParameter>,

    pub kind: QbeQueryKind,
}


#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QbeParseError {
    Validation(QbeValidationError),
    InvalidBoolean(String),
    InvalidInteger(String),
    InvalidDecimal(String),
    InvalidDate(String),
    InvalidShaderType(String),
    InvalidPolicyTarget(String),
    InvalidStatus(String),
    InvalidAntiAliasing(String),
    InvalidDithering(String),
    InvalidColorPrecision(String),
    InvalidBloomMode(String),
    InvalidAudioMotionEffect(String),
}


impl QbeParseError {

    pub fn message(
        &self,
    ) -> String {

        match self {
            Self::Validation(error) =>
                error.message(),

            Self::InvalidBoolean(value) =>
                crate::manage_localization::runtime_text_with_params(
                    "qbe.error.invalid_boolean",
                    &[("value", value.as_str())],
                ),

            Self::InvalidInteger(value) =>
                crate::manage_localization::runtime_text_with_params(
                    "qbe.error.invalid_integer",
                    &[("value", value.as_str())],
                ),

            Self::InvalidDecimal(value) =>
                crate::manage_localization::runtime_text_with_params(
                    "qbe.error.invalid_decimal",
                    &[("value", value.as_str())],
                ),

            Self::InvalidDate(value) =>
                crate::manage_localization::runtime_text_with_params(
                    "qbe.error.invalid_date",
                    &[("value", value.as_str())],
                ),

            Self::InvalidShaderType(value) =>
                crate::manage_localization::runtime_text_with_params(
                    "qbe.error.invalid_shader_type",
                    &[("value", value.as_str())],
                ),

            Self::InvalidPolicyTarget(value) =>
                crate::manage_localization::runtime_text_with_params(
                    "qbe.error.invalid_policy_target",
                    &[("value", value.as_str())],
                ),

            Self::InvalidStatus(value) =>
                crate::manage_localization::runtime_text_with_params(
                    "qbe.error.invalid_status",
                    &[("value", value.as_str())],
                ),

            Self::InvalidAntiAliasing(value) =>
                crate::manage_localization::runtime_text_with_params(
                    "qbe.error.invalid_anti_aliasing",
                    &[("value", value.as_str())],
                ),

            Self::InvalidDithering(value) =>
                crate::manage_localization::runtime_text_with_params(
                    "qbe.error.invalid_dithering",
                    &[("value", value.as_str())],
                ),

            Self::InvalidColorPrecision(value) =>
                crate::manage_localization::runtime_text_with_params(
                    "qbe.error.invalid_color_precision",
                    &[("value", value.as_str())],
                ),

            Self::InvalidAudioMotionEffect(value) =>
                crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("qbe.error.invalid_audio_motion_effect"), &[("value", value.as_str())]),

            Self::InvalidBloomMode(value) =>
                crate::manage_localization::runtime_text_with_params(
                    "qbe.error.invalid_audiovisual_effect",
                    &[("value", value.as_str())],
                ),
        }
    }
}


impl From<QbeValidationError> for QbeParseError {

    fn from(
        value: QbeValidationError,
    ) -> Self {

        Self::Validation(value)
    }
}


pub fn build_sql(
    state: &QbeState,
) -> Result<QbeSql, QbeParseError> {

    let kind =
        validate(
            state
        )?;


    let first =
        build_clause_sql(
            &state.first
        )?;


    let mut where_clause =
        first.sql;

    let mut parameters =
        first.parameters;


    if kind == QbeQueryKind::Compound {
        let conditional =
            state.conditional
                .expect(
                    "compound QBE must have a conditional"
                );

        if conditional == QbeConditional::And
            && is_playlist_field(state.first.field.expect("validated first field"))
            && is_playlist_field(state.second.field.expect("validated second field"))
        {
            let correlated = build_correlated_playlist_compound(&state.first, &state.second)?;
            where_clause = correlated.sql;
            parameters = correlated.parameters;
        } else {
            let second =
                build_clause_sql(
                    &state.second
                )?;

            where_clause =
                format!(
                    "({}) {} ({})",
                    where_clause,
                    conditional.sql_token(),
                    second.sql,
                );

            parameters.extend(
                second.parameters
            );
        }
    }


    Ok(
        QbeSql {
            where_clause,
            parameters,
            kind,
        }
    )
}


#[derive(Clone, Debug)]
struct ClauseSql {
    sql: String,
    parameters: Vec<QbeSqlParameter>,
}


fn is_playlist_field(field: QbeField) -> bool {
    matches!(field, QbeField::PlaylistName | QbeField::PlaylistCreatedDate | QbeField::PlaylistModifiedDate)
}

fn build_playlist_inner_condition(clause: &QbeClause) -> Result<(String, Vec<QbeSqlParameter>, bool), QbeParseError> {
    let field = clause.field.ok_or(QbeValidationError::FirstFieldMissing)?;
    let operator = clause.operator.ok_or(QbeValidationError::FirstOperatorMissing)?;
    let value = clause.value.trim();
    match field {
        QbeField::PlaylistName => {
            let (comparison, parameter, negate) = match operator {
                QbeOperator::Eq => ("LOWER(pl_qbe.playlist_name) = LOWER(?)", value.to_string(), false),
                QbeOperator::Ne => ("LOWER(pl_qbe.playlist_name) = LOWER(?)", value.to_string(), true),
                QbeOperator::Like => ("LOWER(pl_qbe.playlist_name) LIKE LOWER(?)", format!("%{}%", value), false),
                QbeOperator::NotLike => ("LOWER(pl_qbe.playlist_name) LIKE LOWER(?)", format!("%{}%", value), true),
                _ => return Err(QbeParseError::Validation(QbeValidationError::FirstOperatorInvalid)),
            };
            Ok((comparison.to_string(), vec![QbeSqlParameter::Text(parameter)], negate))
        }
        QbeField::PlaylistCreatedDate | QbeField::PlaylistModifiedDate => {
            let column = if field == QbeField::PlaylistCreatedDate { "pl_qbe.playlist_created_at" } else { "pl_qbe.playlist_modified_at" };
            let canonical = parse_qbe_date(value)?;
            let op = numeric_sql_operator(operator)?;
            Ok((format!("date({}, 'localtime') {} ?", column, op), vec![QbeSqlParameter::Text(canonical)], false))
        }
        _ => unreachable!("playlist correlation called with non-playlist field"),
    }
}

fn build_correlated_playlist_compound(first: &QbeClause, second: &QbeClause) -> Result<ClauseSql, QbeParseError> {
    let (first_sql, mut parameters, first_negate) = build_playlist_inner_condition(first)?;
    let (second_sql, second_parameters, second_negate) = build_playlist_inner_condition(second)?;
    parameters.extend(second_parameters);
    // Negative playlist-name operators retain their existing "no matching playlist" semantics.
    // Correlation is only meaningful when both conditions describe one candidate playlist row.
    if first_negate || second_negate {
        let a = build_clause_sql(first)?;
        let b = build_clause_sql(second)?;
        let mut p = a.parameters;
        p.extend(b.parameters);
        return Ok(ClauseSql { sql: format!("({}) AND ({})", a.sql, b.sql), parameters: p });
    }
    Ok(ClauseSql {
        sql: format!(
            "EXISTS (\n                 SELECT 1\n                 FROM playlist_members AS pm_qbe\n                 JOIN playlists AS pl_qbe\n                   ON pl_qbe.playlist_id = pm_qbe.playlist_id\n                 WHERE pm_qbe.policy_id = p.policy_id\n                   AND ({})\n                   AND ({})\n             )",
            first_sql, second_sql,
        ),
        parameters,
    })
}

fn build_clause_sql(
    clause: &QbeClause,
) -> Result<ClauseSql, QbeParseError> {

    let field =
        clause.field
            .ok_or(
                QbeValidationError::FirstFieldMissing
            )?;

    let operator =
        clause.operator
            .ok_or(
                QbeValidationError::FirstOperatorMissing
            )?;

    let value =
        clause.value.trim();


    match field {
        QbeField::PolicyName => {
            build_text_column_clause(
                "p.policy_name",
                operator,
                value,
            )
        }


        QbeField::PlaylistName => {
            build_playlist_name_clause(
                operator,
                value,
            )
        }


        QbeField::ShaderAddedDate => {
            build_date_column_clause("s.shader_added_at", operator, value)
        }

        QbeField::PolicyCreatedDate => {
            build_date_column_clause("p.policy_created_at", operator, value)
        }

        QbeField::PolicyModifiedDate => {
            build_date_column_clause("p.policy_modified_at", operator, value)
        }

        QbeField::PlaylistCreatedDate => {
            build_playlist_date_clause("pl_qbe.playlist_created_at", operator, value)
        }

        QbeField::PlaylistModifiedDate => {
            build_playlist_date_clause("pl_qbe.playlist_modified_at", operator, value)
        }


        QbeField::ShaderFilename => {
            build_text_column_clause(
                "s.filename",
                operator,
                value,
            )
        }


        QbeField::ShaderType => {
            let canonical =
                canonical_shader_type(
                    value
                )?;

            build_enum_column_clause(
                "s.shader_type",
                operator,
                canonical,
            )
        }


        QbeField::PolicyTarget => {
            let canonical =
                canonical_policy_target(
                    value
                )?;

            build_enum_column_clause(
                "p.policy_target",
                operator,
                canonical,
            )
        }


        QbeField::Status => {
            build_status_clause(
                operator,
                value,
            )
        }


        QbeField::Texture => {
            build_texture_clause(
                operator,
                value,
            )
        }


        QbeField::Palette => {
            build_palette_clause(
                operator,
                value,
            )
        }


        QbeField::RenderedFps => {
            build_integer_column_clause(
                "COALESCE(p.rendered_fps, ad_qbe.rendered_fps)",
                operator,
                value,
            )
        }


        QbeField::AnimationSpeed => {
            build_real_column_clause(
                "COALESCE(p.animation_speed, td_qbe.animation_speed)",
                operator,
                value,
                2,
            )
        }


        QbeField::StartingOffset => {
            build_real_column_clause(
                "COALESCE(p.starting_offset, 0.0)",
                operator,
                value,
                3,
            )
        }


        QbeField::RenderScale => {
            build_real_column_clause(
                "COALESCE(p.render_scale, ad_qbe.render_scale)",
                operator,
                value,
                2,
            )
        }


        QbeField::AntiAliasing => {
            let canonical =
                canonical_anti_aliasing(
                    value
                )?;

            build_enum_column_clause(
                "COALESCE(p.anti_aliasing, ad_qbe.anti_aliasing)",
                operator,
                canonical,
            )
        }


        QbeField::Dithering => {
            let canonical =
                canonical_dithering(
                    value
                )?;

            build_enum_column_clause(
                "COALESCE(p.dithering, ad_qbe.dithering)",
                operator,
                canonical,
            )
        }


        QbeField::ColorPrecision => {
            let canonical =
                canonical_color_precision(
                    value
                )?;

            build_enum_column_clause(
                "COALESCE(p.color_precision, ad_qbe.color_precision)",
                operator,
                canonical,
            )
        }


        QbeField::BloomMode => {
            let canonical =
                canonical_bloom_mode(
                    value
                )?;

            build_enum_column_clause(
                "p.audiovisual_effect",
                operator,
                canonical,
            )
        }

        QbeField::AudioMotionEffect => {
            let canonical = canonical_audio_motion_effect(value)?;
            build_enum_column_clause(
                "p.audio_motion_effect",
                operator,
                canonical,
            )
        }

        QbeField::BloomFrequencyInvert => {
            let enabled = parse_boolean(value)?;

            if operator != QbeOperator::Is {
                return Err(
                    QbeParseError::Validation(
                        QbeValidationError::FirstOperatorInvalid
                    )
                );
            }

            Ok(
                ClauseSql {
                    sql:
                        "p.bloom_frequency_invert = ?"
                            .to_string(),

                    parameters:
                        vec![
                            QbeSqlParameter::Integer(
                                if enabled { 1 } else { 0 }
                            )
                        ],
                }
            )
        }
    }
}


fn build_text_column_clause(
    column: &str,
    operator: QbeOperator,
    value: &str,
) -> Result<ClauseSql, QbeParseError> {

    let sql_operator =
        match operator {
            QbeOperator::Eq =>
                "=",

            QbeOperator::Ne =>
                "<>",

            QbeOperator::Like =>
                "LIKE",

            QbeOperator::NotLike =>
                "NOT LIKE",

            _ => {
                return Err(
                    QbeParseError::Validation(
                        QbeValidationError::FirstOperatorInvalid
                    )
                );
            }
        };


    let parameter =
        if matches!(
            operator,
            QbeOperator::Like
                | QbeOperator::NotLike
        ) {
            format!(
                "%{}%",
                value,
            )
        } else {
            value.to_string()
        };


    Ok(
        ClauseSql {
            sql:
                format!(
                    "LOWER({}) {} LOWER(?)",
                    column,
                    sql_operator,
                ),

            parameters:
                vec![
                    QbeSqlParameter::Text(
                        parameter
                    )
                ],
        }
    )
}


fn build_enum_column_clause(
    column: &str,
    operator: QbeOperator,
    canonical_value: String,
) -> Result<ClauseSql, QbeParseError> {

    let sql_operator =
        match operator {
            QbeOperator::Eq =>
                "=",

            QbeOperator::Ne =>
                "<>",

            _ => {
                return Err(
                    QbeParseError::Validation(
                        QbeValidationError::FirstOperatorInvalid
                    )
                );
            }
        };


    Ok(
        ClauseSql {
            sql:
                format!(
                    "LOWER(COALESCE({}, '')) {} LOWER(?)",
                    column,
                    sql_operator,
                ),

            parameters:
                vec![
                    QbeSqlParameter::Text(
                        canonical_value
                    )
                ],
        }
    )
}


fn build_integer_column_clause(
    column: &str,
    operator: QbeOperator,
    value: &str,
) -> Result<ClauseSql, QbeParseError> {

    let parsed =
        value.parse::<i64>()
            .map_err(
                |_| {
                    QbeParseError::InvalidInteger(
                        value.to_string()
                    )
                }
            )?;


    Ok(
        ClauseSql {
            sql:
                format!(
                    "{} {} ?",
                    column,
                    numeric_sql_operator(
                        operator
                    )?,
                ),

            parameters:
                vec![
                    QbeSqlParameter::Integer(
                        parsed
                    )
                ],
        }
    )
}


fn build_real_column_clause(
    column: &str,
    operator: QbeOperator,
    value: &str,
    decimal_places: u32,
) -> Result<ClauseSql, QbeParseError> {

    let parsed =
        value.parse::<f64>()
            .map_err(
                |_| {
                    QbeParseError::InvalidDecimal(
                        value.to_string()
                    )
                }
            )?;


    if !parsed.is_finite() {
        return Err(
            QbeParseError::InvalidDecimal(
                value.to_string()
            )
        );
    }


    Ok(
        ClauseSql {
            sql:
                format!(
                    "ROUND({}, {}) {} ROUND(?, {})",
                    column,
                    decimal_places,
                    numeric_sql_operator(
                        operator
                    )?,
                    decimal_places,
                ),

            parameters:
                vec![
                    QbeSqlParameter::Real(
                        parsed
                    )
                ],
        }
    )
}


fn numeric_sql_operator(
    operator: QbeOperator,
) -> Result<&'static str, QbeParseError> {

    match operator {
        QbeOperator::Eq =>
            Ok("="),

        QbeOperator::Ne =>
            Ok("<>"),

        QbeOperator::Lt =>
            Ok("<"),

        QbeOperator::Le =>
            Ok("<="),

        QbeOperator::Gt =>
            Ok(">"),

        QbeOperator::Ge =>
            Ok(">="),

        _ => {
            Err(
                QbeParseError::Validation(
                    QbeValidationError::FirstOperatorInvalid
                )
            )
        }
    }
}


fn parse_qbe_date(value: &str) -> Result<String, QbeParseError> {
    let parts: Vec<&str> = value.split('/').collect();
    if parts.len() != 3 {
        return Err(QbeParseError::InvalidDate(value.to_string()));
    }
    let month = parts[0].parse::<u32>().ok();
    let day = parts[1].parse::<u32>().ok();
    let year = parts[2].parse::<i32>().ok();
    let (Some(month), Some(day), Some(year)) = (month, day, year) else {
        return Err(QbeParseError::InvalidDate(value.to_string()));
    };
    if parts[2].len() != 4 || year < 1 || month < 1 || month > 12 {
        return Err(QbeParseError::InvalidDate(value.to_string()));
    }
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    };
    if day < 1 || day > max_day {
        return Err(QbeParseError::InvalidDate(value.to_string()));
    }
    Ok(format!("{:04}-{:02}-{:02}", year, month, day))
}

fn build_date_column_clause(
    column: &str,
    operator: QbeOperator,
    value: &str,
) -> Result<ClauseSql, QbeParseError> {
    let canonical = parse_qbe_date(value)?;
    let sql_operator = numeric_sql_operator(operator)?;
    Ok(ClauseSql {
        sql: format!("date({}, 'localtime') {} ?", column, sql_operator),
        parameters: vec![QbeSqlParameter::Text(canonical)],
    })
}

fn build_playlist_date_clause(
    column: &str,
    operator: QbeOperator,
    value: &str,
) -> Result<ClauseSql, QbeParseError> {
    let canonical = parse_qbe_date(value)?;
    let sql_operator = numeric_sql_operator(operator)?;
    Ok(ClauseSql {
        sql: format!(
            "EXISTS (\n                 SELECT 1\n                 FROM playlist_members AS pm_qbe\n                 JOIN playlists AS pl_qbe\n                   ON pl_qbe.playlist_id = pm_qbe.playlist_id\n                 WHERE pm_qbe.policy_id = p.policy_id\n                   AND date({}, 'localtime') {} ?\n             )",
            column, sql_operator,
        ),
        parameters: vec![QbeSqlParameter::Text(canonical)],
    })
}

fn build_playlist_name_clause(
    operator: QbeOperator,
    value: &str,
) -> Result<ClauseSql, QbeParseError> {

    let (
        comparison_sql,
        parameter,
        negate_exists,
    ) =
        match operator {
            QbeOperator::Eq => {
                (
                    "LOWER(pl_qbe.playlist_name) = LOWER(?)",
                    value.to_string(),
                    false,
                )
            }

            QbeOperator::Ne => {
                (
                    "LOWER(pl_qbe.playlist_name) = LOWER(?)",
                    value.to_string(),
                    true,
                )
            }

            QbeOperator::Like => {
                (
                    "LOWER(pl_qbe.playlist_name) LIKE LOWER(?)",
                    format!(
                        "%{}%",
                        value,
                    ),
                    false,
                )
            }

            QbeOperator::NotLike => {
                (
                    "LOWER(pl_qbe.playlist_name) LIKE LOWER(?)",
                    format!(
                        "%{}%",
                        value,
                    ),
                    true,
                )
            }

            _ => {
                return Err(
                    QbeParseError::Validation(
                        QbeValidationError::FirstOperatorInvalid
                    )
                );
            }
        };


    let exists_sql =
        format!(
            "EXISTS (
                 SELECT 1
                 FROM playlist_members AS pm_qbe
                 JOIN playlists AS pl_qbe
                   ON pl_qbe.playlist_id = pm_qbe.playlist_id
                 WHERE pm_qbe.policy_id = p.policy_id
                   AND {}
             )",
            comparison_sql,
        );


    Ok(
        ClauseSql {
            sql:
                if negate_exists {
                    format!(
                        "NOT ({})",
                        exists_sql,
                    )
                } else {
                    exists_sql
                },

            parameters:
                vec![
                    QbeSqlParameter::Text(
                        parameter
                    )
                ],
        }
    )
}


fn build_texture_clause(
    operator: QbeOperator,
    value: &str,
) -> Result<ClauseSql, QbeParseError> {

    if operator == QbeOperator::Is {
        let enabled =
            parse_boolean(
                value
            )?;


        // Texture "is true/false" describes whether the underlying shader
        // actually consumes one or more texture channels.  It intentionally
        // does not inspect p.texture_mode, because NULL there means "inherit"
        // rather than "shader does not use textures."
        return Ok(
            ClauseSql {
                sql:
                    if enabled {
                        "COALESCE(s.channel_usage_mask, 0) <> 0"
                            .to_string()
                    } else {
                        "COALESCE(s.channel_usage_mask, 0) = 0"
                            .to_string()
                    },

                parameters:
                    Vec::new(),
            }
        );
    }


    // Resolve the configured mode first. A random mode must take precedence
    // over any stale family value, and an inherited mode uses target_defaults.
    // Unassigned policies have no target defaults and remain unresolved.
    build_text_column_clause(
        "CASE
             WHEN COALESCE(p.texture_mode, td_qbe.texture_mode) = 'random'
               THEN 'random'
             WHEN COALESCE(p.texture_mode, td_qbe.texture_mode) = 'specific'
               THEN COALESCE(
                    CASE WHEN p.texture_mode IS NOT NULL THEN p.texture_family END,
                    td_qbe.texture_family
               )
             ELSE NULL
         END",
        operator,
        value,
    )
}


fn build_palette_clause(
    operator: QbeOperator,
    value: &str,
) -> Result<ClauseSql, QbeParseError> {

    if operator == QbeOperator::Is {
        let enabled =
            parse_boolean(
                value
            )?;


        return Ok(
            ClauseSql {
                sql:
                    if enabled {
                        "p.palette_mode IS NOT NULL"
                            .to_string()
                    } else {
                        "p.palette_mode IS NULL"
                            .to_string()
                    },

                parameters:
                    Vec::new(),
            }
        );
    }


    // The mode is authoritative: a stale color cannot override Random.
    // Inherited policies resolve against the matching target default.
    build_text_column_clause(
        "CASE
             WHEN COALESCE(p.palette_mode, td_qbe.palette_mode) = 'random'
               THEN 'random'
             WHEN COALESCE(p.palette_mode, td_qbe.palette_mode) = 'specific'
               THEN CASE WHEN p.palette_mode IS NOT NULL
                         THEN p.palette_color ELSE td_qbe.palette_color END
             ELSE NULL
         END",
        operator,
        value,
    )
}


fn build_status_clause(
    operator: QbeOperator,
    value: &str,
) -> Result<ClauseSql, QbeParseError> {

    let predicate =
        match value
            .trim()
            .to_ascii_lowercase()
            .as_str()
        {
            "ok"
            | "valid" => {
                "s.file_status = 'present' AND s.validation_status = 'valid'"
            }

            "rejected" => {
                "s.validation_status = 'rejected'
                 AND COALESCE(lower(s.validation_reason), '') <> 'compile_error'"
            }

            "compile error"
            | "compile_error" => {
                "s.validation_status = 'rejected'
                 AND lower(COALESCE(s.validation_reason, '')) = 'compile_error'"
            }

            "missing" => {
                "s.file_status = 'missing'"
            }

            "unreadable" => {
                "s.file_status = 'unreadable'"
            }

            _ => {
                return Err(
                    QbeParseError::InvalidStatus(
                        value.to_string()
                    )
                );
            }
        };


    let sql =
        match operator {
            QbeOperator::Eq => {
                format!(
                    "({})",
                    predicate,
                )
            }

            QbeOperator::Ne => {
                format!(
                    "NOT ({})",
                    predicate,
                )
            }

            _ => {
                return Err(
                    QbeParseError::Validation(
                        QbeValidationError::FirstOperatorInvalid
                    )
                );
            }
        };


    Ok(
        ClauseSql {
            sql,
            parameters:
                Vec::new(),
        }
    )
}


fn parse_boolean(
    value: &str,
) -> Result<bool, QbeParseError> {

    match value
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "true" =>
            Ok(true),

        "false" =>
            Ok(false),

        _ => {
            Err(
                QbeParseError::InvalidBoolean(
                    value.to_string()
                )
            )
        }
    }
}


fn canonical_shader_type(
    value: &str,
) -> Result<String, QbeParseError> {

    match compact_key(
        value
    )
    .as_str()
    {
        "native"
        | "nativeglsl" =>
            Ok(
                "native".to_string()
            ),

        "isf" =>
            Ok(
                "isf".to_string()
            ),

        "shadertoy" =>
            Ok(
                "shadertoy".to_string()
            ),

        _ => {
            Err(
                QbeParseError::InvalidShaderType(
                    value.to_string()
                )
            )
        }
    }
}


fn canonical_policy_target(
    value: &str,
) -> Result<String, QbeParseError> {

    match compact_key(
        value
    )
    .as_str()
    {
        "screensaver" =>
            Ok(
                "screensaver".to_string()
            ),

        "wallpaper" =>
            Ok(
                "wallpaper".to_string()
            ),

        "windowshader" =>
            Ok(
                "windowshader".to_string()
            ),

        "unassigned" =>
            Ok(
                "unassigned".to_string()
            ),

        _ => {
            Err(
                QbeParseError::InvalidPolicyTarget(
                    value.to_string()
                )
            )
        }
    }
}


fn canonical_anti_aliasing(
    value: &str,
) -> Result<String, QbeParseError> {

    match compact_key(
        value
    )
    .as_str()
    {
        "off" =>
            Ok(
                "off".to_string()
            ),

        "fxaa" =>
            Ok(
                "fxaa".to_string()
            ),

        _ => {
            Err(
                QbeParseError::InvalidAntiAliasing(
                    value.to_string()
                )
            )
        }
    }
}


fn canonical_dithering(
    value: &str,
) -> Result<String, QbeParseError> {

    match compact_key(
        value
    )
    .as_str()
    {
        "off" =>
            Ok(
                "off".to_string()
            ),

        "subtle" =>
            Ok(
                "subtle".to_string()
            ),

        _ => {
            Err(
                QbeParseError::InvalidDithering(
                    value.to_string()
                )
            )
        }
    }
}


fn canonical_color_precision(
    value: &str,
) -> Result<String, QbeParseError> {

    match compact_key(
        value
    )
    .as_str()
    {
        "automatic"
        | "auto" =>
            Ok(
                "auto".to_string()
            ),

        "high"
        | "highprecision" =>
            Ok(
                "high".to_string()
            ),

        "standard"
        | "standardprecision" =>
            Ok(
                "standard".to_string()
            ),

        _ => {
            Err(
                QbeParseError::InvalidColorPrecision(
                    value.to_string()
                )
            )
        }
    }
}


fn canonical_audio_motion_effect(value: &str) -> Result<String, QbeParseError> {
    match compact_key(value).as_str() {
        "off" => Ok("off".to_string()),
        "wooferfromhell" => Ok("woofer_from_hell".to_string()),
        "fftmirrorwarp" => Ok("fft_mirror_warp".to_string()),
        "polarpropeller" => Ok("polar_propeller".to_string()),
        _ => Err(QbeParseError::InvalidAudioMotionEffect(value.to_string())),
    }
}

fn canonical_bloom_mode(
    value: &str,
) -> Result<String, QbeParseError> {

    match compact_key(
        value
    )
    .as_str()
    {
        "off" =>
            Ok(
                "off".to_string()
            ),

        "audio"
        | "audiobloom" =>
            Ok(
                "audio_bloom".to_string()
            ),

        "spectral"
        | "spectralbloom" =>
            Ok(
                "spectral_bloom".to_string()
            ),

        "loudness"
        | "loudnessbloom" =>
            Ok(
                "loudness_bloom".to_string()
            ),

        _ => {
            Err(
                QbeParseError::InvalidBloomMode(
                    value.to_string()
                )
            )
        }
    }
}


fn compact_key(
    value: &str,
) -> String {

    value
        .trim()
        .chars()
        .filter(
            |character| {
                !character.is_whitespace()
                    && *character != '-'
                    && *character != '_'
            }
        )
        .flat_map(
            |character| {
                character.to_lowercase()
            }
        )
        .collect()
}

