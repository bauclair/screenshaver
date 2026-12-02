//! Historical reader for Screenshaver Database Schema Version 3.
//!
//! This module is permanent compatibility code.  It understands the released
//! Schema-3 SQLite representation and translates its durable semantics into
//! storage-independent MigrationData.
//!
//! The reader never modifies the supplied database connection.
//! Step 17 draft: verify against a populated v003 fixture before installation.

use std::collections::HashMap;

use crate::manage_localization::{format_named_parameters, runtime_text_or_factory_english};

use rusqlite::Connection;

use super::migration_data::{
    MigrationApplicationDefaults,
    MigrationData,
    MigrationDefaultPalette,
    MigrationDefaultTexture,
    MigrationDisplayMode,
    MigrationIdleTimeout,
    MigrationPalette,
    MigrationPlaylist,
    MigrationPlaylistId,
    MigrationPolicy,
    MigrationPolicyId,
    MigrationPolicyTarget,
    MigrationRuntimeConfiguration,
    MigrationShader,
    MigrationShaderId,
    MigrationSource,
    MigrationTargetDefault,
    MigrationTargetDefaults,
    MigrationTexture,
};


const SCHEMA_VERSION: i64 = 3;


pub fn read(
    connection: &Connection,
) -> Result<MigrationData, String> {

    let source =
        read_source_metadata(
            connection,
        )?;

    let (
        shaders,
        shader_ids,
    ) =
        read_shaders(
            connection,
        )?;

    let (
        policies,
        policy_ids,
    ) =
        read_policies(
            connection,
            &shader_ids,
        )?;

    let (
        playlists,
        playlist_ids,
    ) =
        read_playlists(
            connection,
            &policy_ids,
        )?;

    let runtime_configuration =
        read_runtime_configuration(
            connection,
            &policy_ids,
            &playlist_ids,
        )?;

    let application_defaults =
        read_application_defaults(
            connection,
        )?;

    let target_defaults =
        read_target_defaults(
            connection,
        )?;

    Ok(
        MigrationData {
            source,
            shaders,
            policies,
            playlists,
            runtime_configuration,
            application_defaults,
            target_defaults,
        }
    )
}


fn read_source_metadata(
    connection: &Connection,
) -> Result<MigrationSource, String> {

    let row_count: i64 =
        connection
            .query_row(
                "SELECT COUNT(*)
                 FROM schema_metadata",
                [],
                |row| {
                    row.get(0)
                },
            )
            .map_err(
                |error| {
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.read_unable_to_count_schema_3_metadata_rows"),
                        &[
                            ("error", &error.to_string()),
                        ],
                    )
                }
            )?;

    if row_count
        != 1
    {
        return Err(
            format_named_parameters(
                &runtime_text_or_factory_english("database.migration.schema3.row_count"),
                &[
                    ("expected", "1"),
                    ("table", "schema_metadata"),
                    ("count", &row_count.to_string()),
                ],
            )
        );
    }

    let (
        metadata_id,
        schema_version,
        created_by_version,
        last_migrated_by_version,
    ): (
        i64,
        i64,
        String,
        String,
    ) =
        connection
            .query_row(
                "SELECT
                     metadata_id,
                     schema_version,
                     created_by_version,
                     last_migrated_by_version
                 FROM schema_metadata",
                [],
                |row| {
                    Ok(
                        (
                            row.get(0)?,
                            row.get(1)?,
                            row.get(2)?,
                            row.get(3)?,
                        )
                    )
                },
            )
            .map_err(
                |error| {
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.read_field"),
                        &[
                            ("field", "metadata"),
                            ("error", &error.to_string()),
                        ],
                    )
                }
            )?;

    if metadata_id
        != 1
    {
        return Err(
            format_named_parameters(
                &runtime_text_or_factory_english("database.migration.schema3.validation.reader_expected_metadata_id_1_found_value"),
                &[
                    ("value", &metadata_id.to_string()),
                ],
            )
        );
    }

    if schema_version
        != SCHEMA_VERSION
    {
        return Err(
            format_named_parameters(
                &runtime_text_or_factory_english("database.migration.schema3.validation.reader_cannot_read_database_schema_version_value_expected_expected"),
                &[
                    ("value", &schema_version.to_string()),
                    ("expected", &SCHEMA_VERSION.to_string()),
                ],
            )
        );
    }

    Ok(
        MigrationSource {
            schema_version,
            created_by_version,
            last_migrated_by_version,
        }
    )
}


fn read_shaders(
    connection: &Connection,
) -> Result<
    (
        Vec<MigrationShader>,
        HashMap<i64, MigrationShaderId>,
    ),
    String,
> {

    let mut statement =
        connection
            .prepare(
                "SELECT
                     shader_id,
                     shader_added_at,
                     filename,
                     source_path
                 FROM shaders
                 ORDER BY shader_id"
            )
            .map_err(
                |error| {
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.read_unable_to_prepare_schema_3_shader_read"),
                        &[
                            ("error", &error.to_string()),
                        ],
                    )
                }
            )?;

    let mut rows =
        statement
            .query([])
            .map_err(
                |error| {
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.read_unable_to_query_schema_3_shaders"),
                        &[
                            ("error", &error.to_string()),
                        ],
                    )
                }
            )?;

    let mut shaders =
        Vec::new();

    let mut shader_ids =
        HashMap::new();

    while let Some(row) =
        rows
            .next()
            .map_err(
                |error| {
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.read_unable_to_advance_through_schema_3_shaders"),
                        &[
                            ("error", &error.to_string()),
                        ],
                    )
                }
            )?
    {
        let source_shader_id: i64 =
            row
                .get(0)
                .map_err(
                    |error| {
                        format_named_parameters(
                            &runtime_text_or_factory_english("database.migration.schema3.read_field"),
                            &[
                                ("field", "shader_id"),
                                ("error", &error.to_string()),
                            ],
                        )
                    }
                )?;

        let migration_id =
            MigrationShaderId(
                positive_u64(
                    source_shader_id,
                    "shader_id",
                )?
            );

        if shader_ids
            .insert(
                source_shader_id,
                migration_id,
            )
            .is_some()
        {
            return Err(
                format_named_parameters(
                    &runtime_text_or_factory_english("database.migration.schema3.duplicate_id"),
                    &[
                        ("field", "shader_id"),
                        ("id", &source_shader_id.to_string()),
                    ],
                )
            );
        }

        let added_at: String =
            row
                .get(1)
                .map_err(
                    |error| {
                        format_named_parameters(
                            &runtime_text_or_factory_english("database.migration.schema3.shader_field_read"),
                            &[
                                ("field", "shader_added_at"),
                                ("id", &source_shader_id.to_string()),
                                ("error", &error.to_string()),
                            ],
                        )
                    }
                )?;

        let filename: String =
            row
                .get(2)
                .map_err(
                    |error| {
                        format_named_parameters(
                            &runtime_text_or_factory_english("database.migration.schema3.shader_field_read"),
                            &[
                                ("field", "filename"),
                                ("id", &source_shader_id.to_string()),
                                ("error", &error.to_string()),
                            ],
                        )
                    }
                )?;

        let source_path: String =
            row
                .get(3)
                .map_err(
                    |error| {
                        format_named_parameters(
                            &runtime_text_or_factory_english("database.migration.schema3.shader_field_read"),
                            &[
                                ("field", "source_path"),
                                ("id", &source_shader_id.to_string()),
                                ("error", &error.to_string()),
                            ],
                        )
                    }
                )?;

        shaders.push(
            MigrationShader {
                migration_id,
                filename,
                source_path,
                added_at:
                    Some(
                        added_at
                    ),
            }
        );
    }

    Ok(
        (
            shaders,
            shader_ids,
        )
    )
}


fn read_policies(
    connection: &Connection,
    shader_ids: &HashMap<i64, MigrationShaderId>,
) -> Result<
    (
        Vec<MigrationPolicy>,
        HashMap<i64, MigrationPolicyId>,
    ),
    String,
> {

    let mut statement =
        connection
            .prepare(
                "SELECT
                     policy_id,
                     policy_created_at,
                     policy_modified_at,
                     policy_name,
                     shader_id,
                     policy_target,
                     texture_mode,
                     texture_family,
                     texture_primitives,
                     palette_mode,
                     palette_color,
                     rendered_fps,
                     animation_speed,
                     starting_offset,
                     anti_aliasing,
                     dithering,
                     color_precision,
                     render_scale,
                     audiovisual_effect,
                     audio_motion_effect,
                     bloom_intensity,
                     bloom_saturation,
                     bloom_threshold,
                     bloom_frequency_rotation,
                     bloom_frequency_invert,
                     invert_colors,
                     flip_horizontal,
                     flip_vertical,
                     hue_rotation
                 FROM shader_policies
                 ORDER BY policy_id"
            )
            .map_err(
                |error| {
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.read_unable_to_prepare_schema_3_policy_read"),
                        &[
                            ("error", &error.to_string()),
                        ],
                    )
                }
            )?;

    let mut rows =
        statement
            .query([])
            .map_err(
                |error| {
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.read_unable_to_query_schema_3_policies"),
                        &[
                            ("error", &error.to_string()),
                        ],
                    )
                }
            )?;

    let mut policies =
        Vec::new();

    let mut policy_ids =
        HashMap::new();

    while let Some(row) =
        rows
            .next()
            .map_err(
                |error| {
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.read_unable_to_advance_through_schema_3_policies"),
                        &[
                            ("error", &error.to_string()),
                        ],
                    )
                }
            )?
    {
        let source_policy_id: i64 =
            row
                .get(0)
                .map_err(
                    |error| {
                        format_named_parameters(
                            &runtime_text_or_factory_english("database.migration.schema3.read_field"),
                            &[
                                ("field", "policy_id"),
                                ("error", &error.to_string()),
                            ],
                        )
                    }
                )?;

        let migration_id =
            MigrationPolicyId(
                positive_u64(
                    source_policy_id,
                    "policy_id",
                )?
            );

        if policy_ids
            .insert(
                source_policy_id,
                migration_id,
            )
            .is_some()
        {
            return Err(
                format_named_parameters(
                    &runtime_text_or_factory_english("database.migration.schema3.duplicate_id"),
                    &[
                        ("field", "policy_id"),
                        ("id", &source_policy_id.to_string()),
                    ],
                )
            );
        }

        let source_shader_id: i64 =
            row
                .get(4)
                .map_err(
                    |error| {
                        format_named_parameters(
                            &runtime_text_or_factory_english("database.migration.schema3.policy_field_read"),
                            &[
                                ("field", "shader_id"),
                                ("id", &source_policy_id.to_string()),
                                ("error", &error.to_string()),
                            ],
                        )
                    }
                )?;

        let shader =
            shader_ids
                .get(
                    &source_shader_id
                )
                .copied()
                .ok_or_else(
                    || {
                        format_named_parameters(
                            &runtime_text_or_factory_english("database.migration.schema3.policy_missing_reference"),
                            &[
                                ("id", &source_policy_id.to_string()),
                                ("field", "shader_id"),
                                ("reference", &source_shader_id.to_string()),
                            ],
                        )
                    }
                )?;

        let target_text: String =
            row
                .get(5)
                .map_err(
                    |error| {
                        format_named_parameters(
                            &runtime_text_or_factory_english("database.migration.schema3.policy_field_read"),
                            &[
                                ("field", "policy_target"),
                                ("id", &source_policy_id.to_string()),
                                ("error", &error.to_string()),
                            ],
                        )
                    }
                )?;

        let texture_mode: Option<String> =
            row
                .get(6)
                .map_err(
                    |error| {
                        format_named_parameters(
                            &runtime_text_or_factory_english("database.migration.schema3.policy_field_read"),
                            &[
                                ("field", "texture_mode"),
                                ("id", &source_policy_id.to_string()),
                                ("error", &error.to_string()),
                            ],
                        )
                    }
                )?;

        let texture_family: Option<String> =
            row
                .get(7)
                .map_err(
                    |error| {
                        format_named_parameters(
                            &runtime_text_or_factory_english("database.migration.schema3.policy_field_read"),
                            &[
                                ("field", "texture_family"),
                                ("id", &source_policy_id.to_string()),
                                ("error", &error.to_string()),
                            ],
                        )
                    }
                )?;

        let texture_primitives: Option<i64> =
            row
                .get(8)
                .map_err(
                    |error| {
                        format_named_parameters(
                            &runtime_text_or_factory_english("database.migration.schema3.policy_field_read"),
                            &[
                                ("field", "texture_primitives"),
                                ("id", &source_policy_id.to_string()),
                                ("error", &error.to_string()),
                            ],
                        )
                    }
                )?;

        let palette_mode: Option<String> =
            row
                .get(9)
                .map_err(
                    |error| {
                        format_named_parameters(
                            &runtime_text_or_factory_english("database.migration.schema3.policy_field_read"),
                            &[
                                ("field", "palette_mode"),
                                ("id", &source_policy_id.to_string()),
                                ("error", &error.to_string()),
                            ],
                        )
                    }
                )?;

        let palette_color: Option<String> =
            row
                .get(10)
                .map_err(
                    |error| {
                        format_named_parameters(
                            &runtime_text_or_factory_english("database.migration.schema3.policy_field_read"),
                            &[
                                ("field", "palette_color"),
                                ("id", &source_policy_id.to_string()),
                                ("error", &error.to_string()),
                            ],
                        )
                    }
                )?;

        let rendered_fps =
            optional_u32(
                row
                    .get::<_, Option<i64>>(11)
                    .map_err(
                        |error| {
                            format_named_parameters(
                                &runtime_text_or_factory_english("database.migration.schema3.policy_field_read"),
                                &[
                                    ("field", "rendered_fps"),
                                    ("id", &source_policy_id.to_string()),
                                    ("error", &error.to_string()),
                                ],
                            )
                        }
                    )?,
                "rendered_fps",
            )?;

        policies.push(
            MigrationPolicy {
                migration_id,
                shader,

                created_at:
                    Some(
                        row
                            .get(1)
                            .map_err(
                                |error| {
                                    format_named_parameters(
                                        &runtime_text_or_factory_english("database.migration.schema3.policy_field_read"),
                                        &[
                                            ("field", "policy_created_at"),
                                            ("id", &source_policy_id.to_string()),
                                            ("error", &error.to_string()),
                                        ],
                                    )
                                }
                            )?
                    ),

                modified_at:
                    Some(
                        row
                            .get(2)
                            .map_err(
                                |error| {
                                    format_named_parameters(
                                        &runtime_text_or_factory_english("database.migration.schema3.policy_field_read"),
                                        &[
                                            ("field", "policy_modified_at"),
                                            ("id", &source_policy_id.to_string()),
                                            ("error", &error.to_string()),
                                        ],
                                    )
                                }
                            )?
                    ),

                policy_name:
                    row
                        .get(3)
                        .map_err(
                            |error| {
                                format_named_parameters(
                                    &runtime_text_or_factory_english("database.migration.schema3.policy_field_read"),
                                    &[
                                        ("field", "policy_name"),
                                        ("id", &source_policy_id.to_string()),
                                        ("error", &error.to_string()),
                                    ],
                                )
                            }
                        )?,

                target:
                    parse_policy_target(
                        &target_text,
                        source_policy_id,
                    )?,

                texture:
                    parse_policy_texture(
                        texture_mode,
                        texture_family,
                        texture_primitives,
                        source_policy_id,
                    )?,

                palette:
                    parse_policy_palette(
                        palette_mode,
                        palette_color,
                        source_policy_id,
                    )?,

                rendered_fps,

                animation_speed:
                    row
                        .get(12)
                        .map_err(
                            |error| {
                                format_named_parameters(
                                    &runtime_text_or_factory_english("database.migration.schema3.policy_field_read"),
                                    &[
                                        ("field", "animation_speed"),
                                        ("id", &source_policy_id.to_string()),
                                        ("error", &error.to_string()),
                                    ],
                                )
                            }
                        )?,

                starting_offset_seconds:
                    row
                        .get(13)
                        .map_err(
                            |error| {
                                format_named_parameters(
                                    &runtime_text_or_factory_english("database.migration.schema3.policy_field_read"),
                                    &[
                                        ("field", "starting_offset"),
                                        ("id", &source_policy_id.to_string()),
                                        ("error", &error.to_string()),
                                    ],
                                )
                            }
                        )?,

                anti_aliasing:
                    row
                        .get(14)
                        .map_err(
                            |error| {
                                format_named_parameters(
                                    &runtime_text_or_factory_english("database.migration.schema3.policy_field_read"),
                                    &[
                                        ("field", "anti_aliasing"),
                                        ("id", &source_policy_id.to_string()),
                                        ("error", &error.to_string()),
                                    ],
                                )
                            }
                        )?,

                dithering:
                    row
                        .get(15)
                        .map_err(
                            |error| {
                                format_named_parameters(
                                    &runtime_text_or_factory_english("database.migration.schema3.policy_field_read"),
                                    &[
                                        ("field", "dithering"),
                                        ("id", &source_policy_id.to_string()),
                                        ("error", &error.to_string()),
                                    ],
                                )
                            }
                        )?,

                color_precision:
                    row
                        .get(16)
                        .map_err(
                            |error| {
                                format_named_parameters(
                                    &runtime_text_or_factory_english("database.migration.schema3.policy_field_read"),
                                    &[
                                        ("field", "color_precision"),
                                        ("id", &source_policy_id.to_string()),
                                        ("error", &error.to_string()),
                                    ],
                                )
                            }
                        )?,

                render_scale:
                    row
                        .get(17)
                        .map_err(
                            |error| {
                                format_named_parameters(
                                    &runtime_text_or_factory_english("database.migration.schema3.policy_field_read"),
                                    &[
                                        ("field", "render_scale"),
                                        ("id", &source_policy_id.to_string()),
                                        ("error", &error.to_string()),
                                    ],
                                )
                            }
                        )?,

                audiovisual_effect:
                    row
                        .get(18)
                        .map_err(
                            |error| {
                                format_named_parameters(
                                    &runtime_text_or_factory_english("database.migration.schema3.policy_field_read"),
                                    &[
                                        ("field", "audiovisual_effect"),
                                        ("id", &source_policy_id.to_string()),
                                        ("error", &error.to_string()),
                                    ],
                                )
                            }
                        )?,

                audio_motion_effect:
                    row
                        .get(19)
                        .map_err(
                            |error| {
                                format_named_parameters(
                                    &runtime_text_or_factory_english("database.migration.schema3.policy_field_read"),
                                    &[
                                        ("field", "audio_motion_effect"),
                                        ("id", &source_policy_id.to_string()),
                                        ("error", &error.to_string()),
                                    ],
                                )
                            }
                        )?,

                bloom_intensity:
                    row
                        .get(20)
                        .map_err(
                            |error| {
                                format_named_parameters(
                                    &runtime_text_or_factory_english("database.migration.schema3.policy_field_read"),
                                    &[
                                        ("field", "bloom_intensity"),
                                        ("id", &source_policy_id.to_string()),
                                        ("error", &error.to_string()),
                                    ],
                                )
                            }
                        )?,

                bloom_saturation:
                    row
                        .get(21)
                        .map_err(
                            |error| {
                                format_named_parameters(
                                    &runtime_text_or_factory_english("database.migration.schema3.policy_field_read"),
                                    &[
                                        ("field", "bloom_saturation"),
                                        ("id", &source_policy_id.to_string()),
                                        ("error", &error.to_string()),
                                    ],
                                )
                            }
                        )?,

                bloom_threshold:
                    row
                        .get(22)
                        .map_err(
                            |error| {
                                format_named_parameters(
                                    &runtime_text_or_factory_english("database.migration.schema3.policy_field_read"),
                                    &[
                                        ("field", "bloom_threshold"),
                                        ("id", &source_policy_id.to_string()),
                                        ("error", &error.to_string()),
                                    ],
                                )
                            }
                        )?,

                bloom_frequency_rotation:
                    row
                        .get(23)
                        .map_err(
                            |error| {
                                format_named_parameters(
                                    &runtime_text_or_factory_english("database.migration.schema3.policy_field_read"),
                                    &[
                                        ("field", "bloom_frequency_rotation"),
                                        ("id", &source_policy_id.to_string()),
                                        ("error", &error.to_string()),
                                    ],
                                )
                            }
                        )?,

                bloom_frequency_invert:
                    read_bool(
                        row,
                        24,
                        "bloom_frequency_invert",
                        source_policy_id,
                    )?,

                invert_colors:
                    read_bool(
                        row,
                        25,
                        "invert_colors",
                        source_policy_id,
                    )?,

                flip_horizontal:
                    read_bool(
                        row,
                        26,
                        "flip_horizontal",
                        source_policy_id,
                    )?,

                flip_vertical:
                    read_bool(
                        row,
                        27,
                        "flip_vertical",
                        source_policy_id,
                    )?,

                hue_rotation:
                    row
                        .get(28)
                        .map_err(
                            |error| {
                                format_named_parameters(
                                    &runtime_text_or_factory_english("database.migration.schema3.policy_field_read"),
                                    &[
                                        ("field", "hue_rotation"),
                                        ("id", &source_policy_id.to_string()),
                                        ("error", &error.to_string()),
                                    ],
                                )
                            }
                        )?,
            }
        );
    }

    Ok(
        (
            policies,
            policy_ids,
        )
    )
}


fn read_playlists(
    connection: &Connection,
    policy_ids: &HashMap<i64, MigrationPolicyId>,
) -> Result<
    (
        Vec<MigrationPlaylist>,
        HashMap<i64, MigrationPlaylistId>,
    ),
    String,
> {

    let mut statement =
        connection
            .prepare(
                "SELECT
                     playlist_id,
                     playlist_created_at,
                     playlist_modified_at,
                     playlist_name,
                     description
                 FROM playlists
                 ORDER BY playlist_id"
            )
            .map_err(
                |error| {
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.read_unable_to_prepare_schema_3_playlist_read"),
                        &[
                            ("error", &error.to_string()),
                        ],
                    )
                }
            )?;

    let mut rows =
        statement
            .query([])
            .map_err(
                |error| {
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.read_unable_to_query_schema_3_playlists"),
                        &[
                            ("error", &error.to_string()),
                        ],
                    )
                }
            )?;

    let mut playlists =
        Vec::new();

    let mut playlist_ids =
        HashMap::new();

    while let Some(row) =
        rows
            .next()
            .map_err(
                |error| {
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.read_unable_to_advance_through_schema_3_playlists"),
                        &[
                            ("error", &error.to_string()),
                        ],
                    )
                }
            )?
    {
        let source_playlist_id: i64 =
            row
                .get(0)
                .map_err(
                    |error| {
                        format_named_parameters(
                            &runtime_text_or_factory_english("database.migration.schema3.read_field"),
                            &[
                                ("field", "playlist_id"),
                                ("error", &error.to_string()),
                            ],
                        )
                    }
                )?;

        let migration_id =
            MigrationPlaylistId(
                positive_u64(
                    source_playlist_id,
                    "playlist_id",
                )?
            );

        if playlist_ids
            .insert(
                source_playlist_id,
                migration_id,
            )
            .is_some()
        {
            return Err(
                format_named_parameters(
                    &runtime_text_or_factory_english("database.migration.schema3.duplicate_id"),
                    &[
                        ("field", "playlist_id"),
                        ("id", &source_playlist_id.to_string()),
                    ],
                )
            );
        }

        let members =
            read_playlist_members(
                connection,
                source_playlist_id,
                policy_ids,
            )?;

        playlists.push(
            MigrationPlaylist {
                migration_id,

                created_at:
                    Some(
                        row
                            .get(1)
                            .map_err(
                                |error| {
                                    format_named_parameters(
                                        &runtime_text_or_factory_english("database.migration.schema3.playlist_field_read"),
                                        &[
                                            ("field", "playlist_created_at"),
                                            ("id", &source_playlist_id.to_string()),
                                            ("error", &error.to_string()),
                                        ],
                                    )
                                }
                            )?
                    ),

                modified_at:
                    Some(
                        row
                            .get(2)
                            .map_err(
                                |error| {
                                    format_named_parameters(
                                        &runtime_text_or_factory_english("database.migration.schema3.playlist_field_read"),
                                        &[
                                            ("field", "playlist_modified_at"),
                                            ("id", &source_playlist_id.to_string()),
                                            ("error", &error.to_string()),
                                        ],
                                    )
                                }
                            )?
                    ),

                playlist_name:
                    row
                        .get(3)
                        .map_err(
                            |error| {
                                format_named_parameters(
                                    &runtime_text_or_factory_english("database.migration.schema3.playlist_field_read"),
                                    &[
                                        ("field", "playlist_name"),
                                        ("id", &source_playlist_id.to_string()),
                                        ("error", &error.to_string()),
                                    ],
                                )
                            }
                        )?,

                description:
                    row
                        .get(4)
                        .map_err(
                            |error| {
                                format_named_parameters(
                                    &runtime_text_or_factory_english("database.migration.schema3.playlist_field_read"),
                                    &[
                                        ("field", "description"),
                                        ("id", &source_playlist_id.to_string()),
                                        ("error", &error.to_string()),
                                    ],
                                )
                            }
                        )?,

                members,
            }
        );
    }

    Ok(
        (
            playlists,
            playlist_ids,
        )
    )
}


fn read_playlist_members(
    connection: &Connection,
    source_playlist_id: i64,
    policy_ids: &HashMap<i64, MigrationPolicyId>,
) -> Result<Vec<MigrationPolicyId>, String> {

    let mut statement =
        connection
            .prepare(
                "SELECT
                     policy_id,
                     position
                 FROM playlist_members
                 WHERE playlist_id = ?1
                 ORDER BY position"
            )
            .map_err(
                |error| {
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.read_unable_to_prepare_schema_3_playlist_member_read_for_playlist_id"),
                        &[
                            ("id", &source_playlist_id.to_string()),
                            ("error", &error.to_string()),
                        ],
                    )
                }
            )?;

    let mut rows =
        statement
            .query(
                [source_playlist_id]
            )
            .map_err(
                |error| {
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.read_unable_to_query_schema_3_members_for_playlist_id"),
                        &[
                            ("id", &source_playlist_id.to_string()),
                            ("error", &error.to_string()),
                        ],
                    )
                }
            )?;

    let mut members =
        Vec::new();

    // Schema 2 requires playlist positions to be positive and unique, but it
    // does not require them to be contiguous.  Position is ordering metadata;
    // MigrationData preserves the semantic member order rather than the
    // historical numeric position values themselves.
    while let Some(row) =
        rows
            .next()
            .map_err(
                |error| {
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.read_unable_to_advance_through_schema_3_members_for_playlist_id"),
                        &[
                            ("id", &source_playlist_id.to_string()),
                            ("error", &error.to_string()),
                        ],
                    )
                }
            )?
    {
        let source_policy_id: i64 =
            row
                .get(0)
                .map_err(
                    |error| {
                        format_named_parameters(
                            &runtime_text_or_factory_english("database.migration.schema3.playlist_field_read"),
                            &[
                                ("field", "policy_id"),
                                ("id", &source_playlist_id.to_string()),
                                ("error", &error.to_string()),
                            ],
                        )
                    }
                )?;

        let _position: i64 =
            row
                .get(1)
                .map_err(
                    |error| {
                        format_named_parameters(
                            &runtime_text_or_factory_english("database.migration.schema3.playlist_field_read"),
                            &[
                                ("field", "position"),
                                ("id", &source_playlist_id.to_string()),
                                ("error", &error.to_string()),
                            ],
                        )
                    }
                )?;

        let migration_policy_id =
            policy_ids
                .get(
                    &source_policy_id
                )
                .copied()
                .ok_or_else(
                    || {
                        format_named_parameters(
                            &runtime_text_or_factory_english("database.migration.schema3.playlist_missing_reference"),
                            &[
                                ("id", &source_playlist_id.to_string()),
                                ("field", "policy_id"),
                                ("reference", &source_policy_id.to_string()),
                            ],
                        )
                    }
                )?;

        members.push(
            migration_policy_id
        );

    }

    Ok(
        members
    )
}


fn read_runtime_configuration(
    connection: &Connection,
    policy_ids: &HashMap<i64, MigrationPolicyId>,
    playlist_ids: &HashMap<i64, MigrationPlaylistId>,
) -> Result<MigrationRuntimeConfiguration, String> {

    let row_count: i64 =
        connection
            .query_row(
                "SELECT COUNT(*)
                 FROM runtime_targets",
                [],
                |row| {
                    row.get(0)
                },
            )
            .map_err(
                |error| {
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.read_unable_to_count_schema_3_runtime_targets"),
                        &[
                            ("error", &error.to_string()),
                        ],
                    )
                }
            )?;

    if row_count
        != 2
    {
        return Err(
            format_named_parameters(
                &runtime_text_or_factory_english("database.migration.schema3.row_count"),
                &[
                    ("expected", "2"),
                    ("table", "runtime_targets"),
                    ("count", &row_count.to_string()),
                ],
            )
        );
    }

    Ok(
        MigrationRuntimeConfiguration {
            screensaver:
                read_runtime_target(
                    connection,
                    "screensaver",
                    policy_ids,
                    playlist_ids,
                )?,

            wallpaper:
                read_runtime_target(
                    connection,
                    "wallpaper",
                    policy_ids,
                    playlist_ids,
                )?,

            windowshader: read_runtime_target(
                connection,
                "wallpaper",
                policy_ids,
                playlist_ids,
            )?,
        }
    )
}


fn read_runtime_target(
    connection: &Connection,
    target: &str,
    policy_ids: &HashMap<i64, MigrationPolicyId>,
    playlist_ids: &HashMap<i64, MigrationPlaylistId>,
) -> Result<MigrationDisplayMode, String> {

    let (
        display_mode,
        interval_seconds,
        single_policy_id,
        playlist_id,
    ): (
        String,
        Option<i64>,
        Option<i64>,
        Option<i64>,
    ) =
        connection
            .query_row(
                "SELECT
                     display_mode,
                     interval_seconds,
                     single_policy_id,
                     playlist_id
                 FROM runtime_targets
                 WHERE target = ?1",
                [target],
                |row| {
                    Ok(
                        (
                            row.get(0)?,
                            row.get(1)?,
                            row.get(2)?,
                            row.get(3)?,
                        )
                    )
                },
            )
            .map_err(
                |error| {
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.read_unable_to_read_schema_3_runtime_target_target"),
                        &[
                            ("target", &target.to_string()),
                            ("error", &error.to_string()),
                        ],
                    )
                }
            )?;

    match display_mode
        .as_str()
    {
        "single" => {
            if interval_seconds
                    .is_some()
                || playlist_id
                    .is_some()
            {
                return Err(
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.invalid_runtime_fields"),
                        &[
                            ("target", &target.to_string()),
                            ("mode", "Single"),
                        ],
                    )
                );
            }

            let policy =
                map_optional_policy_id(
                    single_policy_id,
                    policy_ids,
                    target,
                )?;

            Ok(
                MigrationDisplayMode::Single {
                    policy,
                }
            )
        }

        "ordered" => {
            if single_policy_id
                    .is_some()
                || playlist_id
                    .is_some()
            {
                return Err(
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.invalid_runtime_fields"),
                        &[
                            ("target", &target.to_string()),
                            ("mode", "Ordered"),
                        ],
                    )
                );
            }

            Ok(
                MigrationDisplayMode::Ordered {
                    interval_seconds:
                        required_positive_u64(
                            interval_seconds,
                            "interval_seconds",
                            target,
                        )?,
                }
            )
        }

        "random" => {
            if single_policy_id
                    .is_some()
                || playlist_id
                    .is_some()
            {
                return Err(
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.invalid_runtime_fields"),
                        &[
                            ("target", &target.to_string()),
                            ("mode", "Random"),
                        ],
                    )
                );
            }

            Ok(
                MigrationDisplayMode::Random {
                    interval_seconds:
                        required_positive_u64(
                            interval_seconds,
                            "interval_seconds",
                            target,
                        )?,
                }
            )
        }

        "playlist" => {
            if single_policy_id
                .is_some()
            {
                return Err(
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.invalid_runtime_fields"),
                        &[
                            ("target", &target.to_string()),
                            ("mode", "Playlist"),
                        ],
                    )
                );
            }

            let playlist =
                map_optional_playlist_id(
                    playlist_id,
                    playlist_ids,
                    target,
                )?;

            Ok(
                MigrationDisplayMode::Playlist {
                    playlist,

                    interval_seconds:
                        required_positive_u64(
                            interval_seconds,
                            "interval_seconds",
                            target,
                        )?,
                }
            )
        }

        _ => {
            Err(
                format_named_parameters(
                    &runtime_text_or_factory_english("database.migration.schema3.runtime_target_unsupported_value"),
                    &[
                        ("id", &target.to_string()),
                        ("field", "display_mode"),
                        ("value", &display_mode.to_string()),
                    ],
                )
            )
        }
    }
}


fn read_application_defaults(
    connection: &Connection,
) -> Result<MigrationApplicationDefaults, String> {

    let row_count: i64 =
        connection
            .query_row(
                "SELECT COUNT(*)
                 FROM app_defaults",
                [],
                |row| {
                    row.get(0)
                },
            )
            .map_err(
                |error| {
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.count_rows"),
                        &[
                            ("table", "app_defaults"),
                            ("error", &error.to_string()),
                        ],
                    )
                }
            )?;

    if row_count
        != 1
    {
        return Err(
            format_named_parameters(
                &runtime_text_or_factory_english("database.migration.schema3.row_count"),
                &[
                    ("expected", "1"),
                    ("table", "app_defaults"),
                    ("count", &row_count.to_string()),
                ],
            )
        );
    }

    connection
        .query_row(
            "SELECT
                 defaults_id,
                 show_splash,
                 screensaver_subtitles,
                 subtitle_placement,
                 wallpaper_notifications,
                 lyrics_enabled,
                 wallpaper_display_format,
                 rendered_fps,
                 anti_aliasing,
                 dithering,
                 color_precision,
                 render_scale,
                 automatic_backups,
                 backup_interval_days,
                 last_backup
             FROM app_defaults",
            [],
            |row| {
                Ok(
                    (
                        row.get::<_, i64>(0)?,
                        row.get::<_, i64>(1)?,
                        row.get::<_, i64>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, i64>(4)?,
                        row.get::<_, i64>(5)?,
                        row.get::<_, String>(6)?,
                        row.get::<_, i64>(7)?,
                        row.get::<_, String>(8)?,
                        row.get::<_, String>(9)?,
                        row.get::<_, String>(10)?,
                        row.get::<_, f64>(11)?,
                        row.get::<_, i64>(12)?,
                        row.get::<_, i64>(13)?,
                        row.get::<_, String>(14)?,
                    )
                )
            },
        )
        .map_err(
            |error| {
                format_named_parameters(
                    &runtime_text_or_factory_english("database.migration.schema3.read_unable_to_read_schema_3_application_defaults"),
                    &[
                        ("error", &error.to_string()),
                    ],
                )
            }
        )
        .and_then(
            |(
                defaults_id,
                show_splash,
                screensaver_subtitles,
                subtitle_placement,
                wallpaper_notifications,
                lyrics_enabled,
                wallpaper_display_format,
                rendered_fps,
                anti_aliasing,
                dithering,
                color_precision,
                render_scale,
                automatic_backups,
                backup_interval_days,
                last_backup,
            )| {
                if defaults_id
                    != 1
                {
                    return Err(
                        format_named_parameters(
                            &runtime_text_or_factory_english("database.migration.schema3.validation.reader_expected_app_defaults_defaults_id_1_found_value"),
                            &[
                                ("value", &defaults_id.to_string()),
                            ],
                        )
                    );
                }

                Ok(
                    MigrationApplicationDefaults {
                        show_splash:
                            integer_bool(
                                show_splash,
                                "app_defaults.show_splash",
                            )?,

                        screensaver_subtitles:
                            integer_bool(
                                screensaver_subtitles,
                                "app_defaults.screensaver_subtitles",
                            )?,

                        subtitle_placement,

                        wallpaper_notifications:
                            integer_bool(
                                wallpaper_notifications,
                                "app_defaults.wallpaper_notifications",
                            )?,

                        lyrics_enabled:
                            integer_bool(
                                lyrics_enabled,
                                "app_defaults.lyrics_enabled",
                            )?,

                        wallpaper_display_format,

                        rendered_fps:
                            positive_u32(
                                rendered_fps,
                                "app_defaults.rendered_fps",
                            )?,

                        anti_aliasing,
                        dithering,
                        color_precision,
                        render_scale,

                        automatic_backups:
                            integer_bool(
                                automatic_backups,
                                "app_defaults.automatic_backups",
                            )?,

                        backup_interval_days:
                            positive_u32(
                                backup_interval_days,
                                "app_defaults.backup_interval_days",
                            )?,

                        last_backup:
                            Some(
                                last_backup
                            ),
                    }
                )
            }
        )
}


fn read_target_defaults(
    connection: &Connection,
) -> Result<MigrationTargetDefaults, String> {

    let row_count: i64 =
        connection
            .query_row(
                "SELECT COUNT(*)
                 FROM target_defaults",
                [],
                |row| {
                    row.get(0)
                },
            )
            .map_err(
                |error| {
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.count_rows"),
                        &[
                            ("table", "target_defaults"),
                            ("error", &error.to_string()),
                        ],
                    )
                }
            )?;

    if row_count
        != 2
    {
        return Err(
            format_named_parameters(
                &runtime_text_or_factory_english("database.migration.schema3.row_count"),
                &[
                    ("expected", "2"),
                    ("table", "target_defaults"),
                    ("count", &row_count.to_string()),
                ],
            )
        );
    }

    Ok(
        MigrationTargetDefaults {
            screensaver:
                read_target_default(
                    connection,
                    "screensaver",
                )?,

            wallpaper:
                read_target_default(
                    connection,
                    "wallpaper",
                )?,

            windowshader: read_target_default(
                connection,
                "wallpaper",
            )?,
        }
    )
}


fn read_target_default(
    connection: &Connection,
    target: &str,
) -> Result<MigrationTargetDefault, String> {

    let (
        idle_timeout_value,
        idle_timeout_unit,
        animation_speed,
        texture_mode,
        texture_family,
        texture_primitives,
        palette_mode,
        palette_color,
    ): (
        Option<i64>,
        Option<String>,
        f64,
        String,
        Option<String>,
        i64,
        String,
        Option<String>,
    ) =
        connection
            .query_row(
                "SELECT
                     idle_timeout_value,
                     idle_timeout_unit,
                     animation_speed,
                     texture_mode,
                     texture_family,
                     texture_primitives,
                     palette_mode,
                     palette_color
                 FROM target_defaults
                 WHERE target = ?1",
                [target],
                |row| {
                    Ok(
                        (
                            row.get(0)?,
                            row.get(1)?,
                            row.get(2)?,
                            row.get(3)?,
                            row.get(4)?,
                            row.get(5)?,
                            row.get(6)?,
                            row.get(7)?,
                        )
                    )
                },
            )
            .map_err(
                |error| {
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.read_unable_to_read_schema_3_target_defaults_for_target"),
                        &[
                            ("target", &target.to_string()),
                            ("error", &error.to_string()),
                        ],
                    )
                }
            )?;

    let idle_timeout =
        match target
        {
            "screensaver" => {
                match (
                    idle_timeout_value,
                    idle_timeout_unit,
                )
                {
                    (
                        Some(value),
                        Some(unit),
                    ) => {
                        MigrationIdleTimeout::Value {
                            value:
                                positive_u64(
                                    value,
                                    "target_defaults.idle_timeout_value",
                                )?,

                            unit,
                        }
                    }

                    _ => {
                        return Err(
                            runtime_text_or_factory_english("database.migration.schema3.validation.screensaver_target_defaults_require_both_idle_timeout_value_and_unit")
                        );
                    }
                }
            }

            "wallpaper" => {
                if idle_timeout_value
                        .is_some()
                    || idle_timeout_unit
                        .is_some()
                {
                    return Err(
                        runtime_text_or_factory_english("database.migration.schema3.validation.wallpaper_target_defaults_must_not_contain_an_idle_timeout")
                    );
                }

                MigrationIdleTimeout::NotApplicable
            }

            _ => {
                return Err(
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.validation.reader_does_not_recognize_target_default_target_target"),
                        &[
                            ("target", &target.to_string()),
                        ],
                    )
                );
            }
        };

    let texture_primitives =
        positive_u32(
            texture_primitives,
            "target_defaults.texture_primitives",
        )?;

    let texture =
        match texture_mode
            .as_str()
        {
            "random" => {
                if texture_family
                    .is_some()
                {
                    return Err(
                        format_named_parameters(
                            &runtime_text_or_factory_english("database.migration.schema3.validation.target_defaults_for_target_use_random_texture_mode_but_contain_a_texture_family"),
                            &[
                                ("target", &target.to_string()),
                            ],
                        )
                    );
                }

                MigrationDefaultTexture::Random
            }

            "specific" => {
                let family =
                    texture_family
                        .ok_or_else(
                            || {
                                format_named_parameters(
                                    &runtime_text_or_factory_english("database.migration.schema3.validation.target_defaults_for_target_use_specific_texture_mode_without_a_texture_family"),
                                    &[
                                        ("target", &target.to_string()),
                                    ],
                                )
                            }
                        )?;

                MigrationDefaultTexture::Specific {
                    family,
                    primitives:
                        texture_primitives,
                }
            }

            _ => {
                return Err(
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.validation.target_defaults_for_target_contain_unsupported_texture_mode_value"),
                        &[
                            ("target", &target.to_string()),
                            ("value", &texture_mode.to_string()),
                        ],
                    )
                );
            }
        };

    let palette =
        match palette_mode
            .as_str()
        {
            "random" => {
                if palette_color
                    .is_some()
                {
                    return Err(
                        format_named_parameters(
                            &runtime_text_or_factory_english("database.migration.schema3.validation.target_defaults_for_target_use_random_palette_mode_but_contain_a_palette_color"),
                            &[
                                ("target", &target.to_string()),
                            ],
                        )
                    );
                }

                MigrationDefaultPalette::Random
            }

            "specific" => {
                let color =
                    palette_color
                        .ok_or_else(
                            || {
                                format_named_parameters(
                                    &runtime_text_or_factory_english("database.migration.schema3.validation.target_defaults_for_target_use_specific_palette_mode_without_a_palette_color"),
                                    &[
                                        ("target", &target.to_string()),
                                    ],
                                )
                            }
                        )?;

                MigrationDefaultPalette::Specific {
                    color,
                }
            }

            _ => {
                return Err(
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.validation.target_defaults_for_target_contain_unsupported_palette_mode_value"),
                        &[
                            ("target", &target.to_string()),
                            ("value", &palette_mode.to_string()),
                        ],
                    )
                );
            }
        };

    Ok(
        MigrationTargetDefault {
            idle_timeout,
            animation_speed,
            texture,
            texture_primitives,
            palette,
        }
    )
}


fn parse_policy_target(
    value: &str,
    source_policy_id: i64,
) -> Result<MigrationPolicyTarget, String> {

    match value
    {
        "unassigned" => {
            Ok(
                MigrationPolicyTarget::Unassigned
            )
        }

        "screensaver" => {
            Ok(
                MigrationPolicyTarget::Screensaver
            )
        }

        "wallpaper" => {
            Ok(
                MigrationPolicyTarget::Wallpaper
            )
        }

        _ => {
            Err(
                format_named_parameters(
                    &runtime_text_or_factory_english("database.migration.schema3.policy_unsupported_value"),
                    &[
                        ("id", &source_policy_id.to_string()),
                        ("field", "policy_target"),
                        ("value", &value.to_string()),
                    ],
                )
            )
        }
    }
}


fn parse_policy_texture(
    mode: Option<String>,
    family: Option<String>,
    primitives: Option<i64>,
    source_policy_id: i64,
) -> Result<MigrationTexture, String> {

    match mode
        .as_deref()
    {
        None => {
            if family
                    .is_some()
                || primitives
                    .is_some()
            {
                return Err(
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.validation.policy_id_inherits_texture_settings_but_contains_texture_specific_values"),
                        &[
                            ("id", &source_policy_id.to_string()),
                        ],
                    )
                );
            }

            Ok(
                MigrationTexture::Inherit
            )
        }

        Some("random") => {
            if family
                    .is_some()
                || primitives
                    .is_some()
            {
                return Err(
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.validation.policy_id_uses_random_texture_mode_but_contains_texture_specific_values"),
                        &[
                            ("id", &source_policy_id.to_string()),
                        ],
                    )
                );
            }

            Ok(
                MigrationTexture::Random
            )
        }

        Some("specific") => {
            let family =
                family
                    .ok_or_else(
                        || {
                            format_named_parameters(
                                &runtime_text_or_factory_english("database.migration.schema3.validation.policy_id_uses_specific_texture_mode_without_a_texture_family"),
                                &[
                                    ("id", &source_policy_id.to_string()),
                                ],
                            )
                        }
                    )?;

            let primitives =
                primitives
                    .ok_or_else(
                        || {
                            format_named_parameters(
                                &runtime_text_or_factory_english("database.migration.schema3.validation.policy_id_uses_specific_texture_mode_without_a_primitive_count"),
                                &[
                                    ("id", &source_policy_id.to_string()),
                                ],
                            )
                        }
                    )?;

            Ok(
                MigrationTexture::Specific {
                    family,

                    primitives:
                        positive_u32(
                            primitives,
                            "shader_policies.texture_primitives",
                        )?,
                }
            )
        }

        Some(other) => {
            Err(
                format_named_parameters(
                    &runtime_text_or_factory_english("database.migration.schema3.policy_unsupported_value"),
                    &[
                        ("id", &source_policy_id.to_string()),
                        ("field", "texture_mode"),
                        ("value", &other.to_string()),
                    ],
                )
            )
        }
    }
}


fn parse_policy_palette(
    mode: Option<String>,
    color: Option<String>,
    source_policy_id: i64,
) -> Result<MigrationPalette, String> {

    match mode
        .as_deref()
    {
        None => {
            if color
                .is_some()
            {
                return Err(
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.validation.policy_id_inherits_palette_settings_but_contains_a_palette_color"),
                        &[
                            ("id", &source_policy_id.to_string()),
                        ],
                    )
                );
            }

            Ok(
                MigrationPalette::Inherit
            )
        }

        Some("random") => {
            if color
                .is_some()
            {
                return Err(
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.validation.policy_id_uses_random_palette_mode_but_contains_a_palette_color"),
                        &[
                            ("id", &source_policy_id.to_string()),
                        ],
                    )
                );
            }

            Ok(
                MigrationPalette::Random
            )
        }

        Some("specific") => {
            let color =
                color
                    .ok_or_else(
                        || {
                            format_named_parameters(
                                &runtime_text_or_factory_english("database.migration.schema3.validation.policy_id_uses_specific_palette_mode_without_a_palette_color"),
                                &[
                                    ("id", &source_policy_id.to_string()),
                                ],
                            )
                        }
                    )?;

            Ok(
                MigrationPalette::Specific {
                    color,
                }
            )
        }

        Some(other) => {
            Err(
                format_named_parameters(
                    &runtime_text_or_factory_english("database.migration.schema3.policy_unsupported_value"),
                    &[
                        ("id", &source_policy_id.to_string()),
                        ("field", "palette_mode"),
                        ("value", &other.to_string()),
                    ],
                )
            )
        }
    }
}


fn map_optional_policy_id(
    source_policy_id: Option<i64>,
    policy_ids: &HashMap<i64, MigrationPolicyId>,
    target: &str,
) -> Result<Option<MigrationPolicyId>, String> {

    source_policy_id
        .map(
            |source_policy_id| {
                policy_ids
                    .get(
                        &source_policy_id
                    )
                    .copied()
                    .ok_or_else(
                        || {
                            format_named_parameters(
                                &runtime_text_or_factory_english("database.migration.schema3.runtime_target_missing_reference"),
                                &[
                                    ("id", &target.to_string()),
                                    ("field", "policy_id"),
                                    ("reference", &source_policy_id.to_string()),
                                ],
                            )
                        }
                    )
            }
        )
        .transpose()
}


fn map_optional_playlist_id(
    source_playlist_id: Option<i64>,
    playlist_ids: &HashMap<i64, MigrationPlaylistId>,
    target: &str,
) -> Result<Option<MigrationPlaylistId>, String> {

    source_playlist_id
        .map(
            |source_playlist_id| {
                playlist_ids
                    .get(
                        &source_playlist_id
                    )
                    .copied()
                    .ok_or_else(
                        || {
                            format_named_parameters(
                                &runtime_text_or_factory_english("database.migration.schema3.runtime_target_missing_reference"),
                                &[
                                    ("id", &target.to_string()),
                                    ("field", "playlist_id"),
                                    ("reference", &source_playlist_id.to_string()),
                                ],
                            )
                        }
                    )
            }
        )
        .transpose()
}


fn required_positive_u64(
    value: Option<i64>,
    field_name: &str,
    target: &str,
) -> Result<u64, String> {

    let value =
        value
            .ok_or_else(
                || {
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.validation.runtime_target_target_requires_field"),
                        &[
                            ("target", &target.to_string()),
                            ("field", &field_name.to_string()),
                        ],
                    )
                }
            )?;

    positive_u64(
        value,
        field_name,
    )
}


fn positive_u64(
    value: i64,
    field_name: &str,
) -> Result<u64, String> {

    if value
        <= 0
    {
        return Err(
            format_named_parameters(
                &runtime_text_or_factory_english("database.migration.schema3.validation.field_must_be_positive_found_value"),
                &[
                    ("field", &field_name.to_string()),
                    ("value", &value.to_string()),
                ],
            )
        );
    }

    u64::try_from(
        value
    )
    .map_err(
        |_| {
            format_named_parameters(
                &runtime_text_or_factory_english("database.migration.schema3.validation.field_value_value_cannot_be_represented_by_the_migration_model"),
                &[
                    ("field", &field_name.to_string()),
                    ("value", &value.to_string()),
                ],
            )
        }
    )
}


fn positive_u32(
    value: i64,
    field_name: &str,
) -> Result<u32, String> {

    if value
        <= 0
    {
        return Err(
            format_named_parameters(
                &runtime_text_or_factory_english("database.migration.schema3.validation.field_must_be_positive_found_value"),
                &[
                    ("field", &field_name.to_string()),
                    ("value", &value.to_string()),
                ],
            )
        );
    }

    u32::try_from(
        value
    )
    .map_err(
        |_| {
            format_named_parameters(
                &runtime_text_or_factory_english("database.migration.schema3.validation.field_value_value_cannot_be_represented_by_the_migration_model"),
                &[
                    ("field", &field_name.to_string()),
                    ("value", &value.to_string()),
                ],
            )
        }
    )
}


fn optional_u32(
    value: Option<i64>,
    field_name: &str,
) -> Result<Option<u32>, String> {

    value
        .map(
            |value| {
                positive_u32(
                    value,
                    field_name,
                )
            }
        )
        .transpose()
}


fn integer_bool(
    value: i64,
    field_name: &str,
) -> Result<bool, String> {

    match value
    {
        0 => {
            Ok(
                false
            )
        }

        1 => {
            Ok(
                true
            )
        }

        _ => {
            Err(
                format_named_parameters(
                    &runtime_text_or_factory_english("database.migration.schema3.validation.field_must_be_0_or_1_found_value"),
                    &[
                        ("field", &field_name.to_string()),
                        ("value", &value.to_string()),
                    ],
                )
            )
        }
    }
}


fn read_bool(
    row: &rusqlite::Row<'_>,
    column_index: usize,
    field_name: &str,
    source_policy_id: i64,
) -> Result<bool, String> {

    let value: i64 =
        row
            .get(column_index)
            .map_err(
                |error| {
                    format_named_parameters(
                        &runtime_text_or_factory_english("database.migration.schema3.policy_field_read"),
                        &[
                            ("field", &field_name.to_string()),
                            ("id", &source_policy_id.to_string()),
                            ("error", &error.to_string()),
                        ],
                    )
                }
            )?;

    integer_bool(
        value,
        &format!(
            "shader_policies.{}",
            field_name,
        ),
    )
}
