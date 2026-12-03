#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Maker,
    Run,

    RunRendererStatus,

    Start,

    Stop,

    Help,

    Version,

    CompareDatabases {
        database_a: String,
        database_b: String,
        exclude_metadata: bool,
        exclude_local_config: bool,
    },

    TestWallpaperProtocol,

    TestKdeWallpaper { shader_path: Option<String> },

    TestLibdecor,

    TestLibdecorBridge,

    TestPlaylists,

    TestLyrics,

    TestMateLock,

    TestLyricTranslation {
        locale: String,
    },

    TestLocalization,
    Localization { locale: String },

    AuditTranslation {
        locale: Option<String>,
        module: Option<String>,
        all_locales: bool,
        online: bool,
    },

    TestSchemaReader {
        database_path: Option<String>,
    },

    TestSchemaReconstruction {
        source_path: String,
        destination_path: String,
    },

    TestSchemaMigrationFailures {
        fixture_path: String,
        work_directory: String,
    },

    TestDatabaseCutoverRecovery,

    TestMigrationCoordinator {
        database_path: Option<String>,
    },

    BenchmarkRender {
        shader_path: String,
    },

    TestAudioMotion {
        shader_path: String,
    },

    TestReverseAnimation {
        shader_path: String,
    },

    Control {
        shader_name: Option<String>,
        show_renderer_status: bool,
    },

    ConstructLockScreenKde,

    ConstructLockScreenXfce,

    ConstructLockScreenMate,

    ResetIdleTimeout {
        value: String,
    },
}




pub fn parse() -> Result<Command, String> {

    let args =
        std::env::args()
            .skip(1)
            .collect::<Vec<_>>();


    if args.is_empty() {

        return Ok(
            Command::Run
        );
    }


    match args[0].as_str() {
        "--maker" => {
            require_no_extra_arguments(&args, "--maker")?;
            Ok(Command::Maker)
        }


        "--show-renderer-status" => {
            require_no_extra_arguments(&args, "--show-renderer-status")?;
            Ok(Command::RunRendererStatus)
        }

        "--start" => {

            require_no_extra_arguments(
                &args,
                "--start",
            )?;


            Ok(
                Command::Start
            )
        }


        "--stop" => {

            require_no_extra_arguments(
                &args,
                "--stop",
            )?;


            Ok(
                Command::Stop
            )
        }


        "-h"
        | "--help" => {

            require_no_extra_arguments(
                &args,
                args[0].as_str(),
            )?;


            Ok(
                Command::Help
            )
        }


        "-V"
        | "--version" => {

            require_no_extra_arguments(
                &args,
                args[0].as_str(),
            )?;


            Ok(
                Command::Version
            )
        }


        "--compare-databases" => {

            parse_compare_databases(
                &args[1..]
            )
        }


        "--test-libdecor" => {
            match args.as_slice() {
                [_] => Ok(Command::TestLibdecor),
                [_, mode] if mode == "bridge" => Ok(Command::TestLibdecorBridge),
                _ => Err("--test-libdecor accepts only the optional argument 'bridge'".to_string()),
            }
        }

        "--test-kde-wallpaper" => {
            if args.len() > 2 {
                return Err("--test-kde-wallpaper accepts at most one shader path".into());
            }
            let shader_path = args.get(1).map(|s| s.trim().to_string());
            if shader_path.as_deref().is_some_and(|s| s.is_empty() || s.starts_with('-')) {
                return Err("--test-kde-wallpaper requires a valid shader path".into());
            }
            Ok(Command::TestKdeWallpaper { shader_path })
        }

        "--test-wallpaper-protocol" => {
            require_no_extra_arguments(&args, "--test-wallpaper-protocol")?;
            Ok(Command::TestWallpaperProtocol)
        }

        "--test-playlists" => {

            require_no_extra_arguments(
                &args,
                "--test-playlists",
            )?;


            Ok(
                Command::TestPlaylists
            )
        }


        "--test-mate-lock" => {
            require_no_extra_arguments(&args, "--test-mate-lock")?;
            Ok(Command::TestMateLock)
        }

        "--test-lyrics" => {

            require_no_extra_arguments(
                &args,
                "--test-lyrics",
            )?;


            Ok(
                Command::TestLyrics
            )
        }


        "--test-lyric-translation" => {
            if args.len() != 2 {
                return Err("--test-lyric-translation requires exactly one target locale (for example, fr-FR)".to_string());
            }
            let locale = args[1].trim();
            if !valid_translation_locale(locale) {
                return Err(format!("Invalid lyric translation locale: '{}'. Expected a language code such as fr or fr-FR.", locale));
            }
            Ok(Command::TestLyricTranslation { locale: locale.to_string() })
        }

        "--localization" => {
            if args.len() != 2 || args[1].trim().is_empty() {
                return Err(localization_usage_error());
            }
            Ok(Command::Localization { locale: args[1].trim().to_owned() })
        }

        "--test-localization" => {

            require_no_extra_arguments(
                &args,
                "--test-localization",
            )?;


            Ok(
                Command::TestLocalization
            )
        }


        "--audit-translation" => {

            parse_audit_translation(
                &args[1..]
            )
        }


        "--test-schema-reader" => {

            parse_test_schema_reader(
                &args[1..]
            )
        }


        "--test-schema-reconstruction" => {

            parse_test_schema_reconstruction(
                &args[1..]
            )
        }


        "--test-schema-migration-failures" => {

            parse_test_schema_migration_failures(
                &args[1..]
            )
        }


        "--test-database-cutover-recovery" => {

            require_no_extra_arguments(
                &args,
                "--test-database-cutover-recovery",
            )?;


            Ok(
                Command::TestDatabaseCutoverRecovery
            )
        }


        "--test-migration-coordinator" => {

            parse_test_migration_coordinator(
                &args[1..]
            )
        }


        "--benchmark-render" => {

            parse_benchmark_render(
                &args[1..]
            )
        }


        "--test-audio-motion" => {

            parse_test_audio_motion(
                &args[1..]
            )
        }


        "--test-reverse-animation" => {

            parse_test_reverse_animation(
                &args[1..]
            )
        }


        "--reset-idle-timeout" => {

            parse_reset_idle_timeout(
                &args[1..]
            )
        }


        "--effects" => {

            parse_control(
                &args[1..]
            )
        }


        "--construct-lock-screen-kde" => {

            parse_construct_lock_screen_kde(
                &args[1..]
            )
        }


        "--construct-lock-screen-mate" => {
            require_no_extra_arguments(&args, "--construct-lock-screen-mate")?;
            Ok(Command::ConstructLockScreenMate)
        }

        "--construct-lock-screen-xfce" => {

            require_no_extra_arguments(
                &args,
                "--construct-lock-screen-xfce",
            )?;


            Ok(
                Command::ConstructLockScreenXfce
            )
        }


        option
            if option.starts_with('-') =>
        {

            Err(
                format!(
                    "Unknown option: {}",
                    option
                )
            )
        }


        argument => {

            Err(
                format!(
                    "Unexpected argument: {}",
                    argument
                )
            )
        }
    }
}



fn valid_translation_locale(locale: &str) -> bool {
    let mut parts = locale.split('-');
    let Some(language) = parts.next() else { return false; };
    if !(2..=3).contains(&language.len()) || !language.bytes().all(|c| c.is_ascii_alphabetic()) {
        return false;
    }
    match (parts.next(), parts.next()) {
        (None, None) => true,
        (Some(region), None) => (region.len() == 2 && region.bytes().all(|c| c.is_ascii_alphabetic()))
            || (region.len() == 3 && region.bytes().all(|c| c.is_ascii_digit())),
        _ => false,
    }
}

fn parse_audit_translation(
    args: &[String],
) -> Result<Command, String> {
    let mut online = false;
    let mut positional = Vec::new();

    for argument in args {
        let value = argument.trim();
        if value == "--online" {
            if online {
                return Err("--audit-translation accepts --online only once".to_string());
            }
            online = true;
        } else {
            positional.push(value);
        }
    }

    if positional.len() > 2 {
        return Err(
            "--audit-translation accepts at most a locale (or --all), a module, and optional --online"
                .to_string()
        );
    }

    let all_locales = positional.first().map(|value| *value == "--all").unwrap_or(false);

    if online && all_locales {
        return Err(
            "--audit-translation cannot use --online together with --all; online evaluation must be run for one locale at a time"
                .to_string()
        );
    }

    let locale = if all_locales {
        None
    } else {
        match positional.first() {
            Some(value) => {
                if value.is_empty() || value.starts_with('-') {
                    return Err(
                        "--audit-translation accepts an optional locale such as es-US, or --all, followed by an optional module and --online"
                            .to_string()
                    );
                }
                Some((*value).to_string())
            }
            None => None,
        }
    };

    let module = match positional.get(1) {
        Some(value) => {
            if value.is_empty() || value.starts_with('-') {
                return Err(
                    "--audit-translation MODULE must name a Rust source module such as import_data"
                        .to_string()
                );
            }
            Some((*value).to_string())
        }
        None => None,
    };

    Ok(Command::AuditTranslation {
        locale,
        module,
        all_locales,
        online,
    })
}

fn parse_compare_databases(
    args: &[String],
) -> Result<Command, String> {

    let mut exclude_metadata = false;
    let mut exclude_local_config = false;
    let mut database_paths = Vec::new();

    for argument in args {
        if argument == "--exclude-metadata" {
            if exclude_metadata {
                return Err(
                    "--compare-databases accepts --exclude-metadata only once"
                        .to_string()
                );
            }

            exclude_metadata = true;
            continue;
        }

        if argument == "--exclude-local-config" {
            if exclude_local_config {
                return Err(
                    "--compare-databases accepts --exclude-local-config only once"
                        .to_string()
                );
            }

            exclude_local_config = true;
            continue;
        }

        if argument.starts_with('-') {
            return Err(
                format!(
                    "Unknown --compare-databases option: {}",
                    argument
                )
            );
        }

        let value = argument.trim();

        if value.is_empty() {
            return Err(
                "--compare-databases requires two valid database paths"
                    .to_string()
            );
        }

        database_paths.push(
            value.to_string()
        );
    }

    if database_paths.len() != 2 {
        return Err(
            "--compare-databases requires exactly two database paths, with optional --exclude-metadata and/or --exclude-local-config"
                .to_string()
        );
    }

    Ok(
        Command::CompareDatabases {
            database_a: database_paths[0].clone(),
            database_b: database_paths[1].clone(),
            exclude_metadata,
            exclude_local_config,
        }
    )
}


fn parse_test_schema_reader(
    args: &[String],
) -> Result<Command, String> {

    if args.len() > 1 {
        return Err(
            "--test-schema-reader accepts at most one database path"
                .to_string()
        );
    }

    let database_path =
        match args.first() {
            Some(value) => {
                let value = value.trim();

                if value.is_empty() || value.starts_with('-') {
                    return Err(
                        "--test-schema-reader accepts an optional database path"
                            .to_string()
                    );
                }

                Some(value.to_string())
            }

            None => None,
        };

    Ok(
        Command::TestSchemaReader {
            database_path,
        }
    )
}


fn parse_test_schema_reconstruction(
    args: &[String],
) -> Result<Command, String> {

    if args.len() != 2 {
        return Err(
            "--test-schema-reconstruction requires exactly two database paths: SOURCE DESTINATION"
                .to_string()
        );
    }

    let source_path =
        args[0].trim();

    let destination_path =
        args[1].trim();

    if source_path.is_empty()
        || source_path.starts_with('-')
        || destination_path.is_empty()
        || destination_path.starts_with('-')
    {
        return Err(
            "--test-schema-reconstruction requires valid SOURCE and DESTINATION database paths"
                .to_string()
        );
    }

    Ok(
        Command::TestSchemaReconstruction {
            source_path:
                source_path.to_string(),

            destination_path:
                destination_path.to_string(),
        }
    )
}


fn parse_test_schema_migration_failures(
    args: &[String],
) -> Result<Command, String> {

    if args.len() != 2 {
        return Err(
            "--test-schema-migration-failures requires exactly two paths: FIXTURE WORK_DIRECTORY"
                .to_string()
        );
    }

    let fixture_path =
        args[0].trim();

    let work_directory =
        args[1].trim();

    if fixture_path.is_empty()
        || fixture_path.starts_with('-')
        || work_directory.is_empty()
        || work_directory.starts_with('-')
    {
        return Err(
            "--test-schema-migration-failures requires valid FIXTURE and WORK_DIRECTORY paths"
                .to_string()
        );
    }

    Ok(
        Command::TestSchemaMigrationFailures {
            fixture_path:
                fixture_path.to_string(),

            work_directory:
                work_directory.to_string(),
        }
    )
}


fn parse_test_migration_coordinator(
    args: &[String],
) -> Result<Command, String> {

    if args.len() > 1 {
        return Err(
            "--test-migration-coordinator accepts at most one Schema-1 database path"
                .to_string()
        );
    }

    let database_path =
        match args.first() {
            Some(value) => {
                let value = value.trim();

                if value.is_empty()
                    || value.starts_with('-')
                {
                    return Err(
                        "--test-migration-coordinator accepts an optional Schema-1 database path"
                            .to_string()
                    );
                }

                Some(
                    value.to_string()
                )
            }

            None => None,
        };

    Ok(
        Command::TestMigrationCoordinator {
            database_path,
        }
    )
}


fn parse_benchmark_render(
    args: &[String],
) -> Result<Command, String> {

    if args.len() != 1 {
        return Err(
            "--benchmark-render requires exactly one shader filename or path"
                .to_string()
        );
    }

    let shader_path =
        args[0].trim();

    if shader_path.is_empty()
        || shader_path.starts_with('-')
    {
        return Err(
            "--benchmark-render requires a valid shader filename or path"
                .to_string()
        );
    }

    Ok(
        Command::BenchmarkRender {
            shader_path:
                shader_path.to_string(),
        }
    )
}


fn parse_test_audio_motion(
    args: &[String],
) -> Result<Command, String> {

    if args.len() != 1 {
        return Err(
            "--test-audio-motion requires exactly one shader filename or path"
                .to_string()
        );
    }

    let shader_path =
        args[0].trim();

    if shader_path.is_empty()
        || shader_path.starts_with('-')
    {
        return Err(
            "--test-audio-motion requires a valid shader filename or path"
                .to_string()
        );
    }

    Ok(
        Command::TestAudioMotion {
            shader_path:
                shader_path.to_string(),
        }
    )
}



fn parse_test_reverse_animation(
    args: &[String],
) -> Result<Command, String> {

    if args.len() != 1 {
        return Err(
            "--test-reverse-animation requires exactly one shader filename or path"
                .to_string()
        );
    }

    let shader_path =
        args[0].trim();

    if shader_path.is_empty()
        || shader_path.starts_with('-')
    {
        return Err(
            "--test-reverse-animation requires a valid shader filename or path"
                .to_string()
        );
    }

    Ok(
        Command::TestReverseAnimation {
            shader_path:
                shader_path.to_string(),
        }
    )
}


fn parse_reset_idle_timeout(
    args: &[String],
) -> Result<Command, String> {

    if args.len() != 1 {
        return Err(
            "--reset-idle-timeout requires exactly one duration (for example: 60s, 2m, or 1h)"
                .to_string()
        );
    }

    let value = args[0].trim();

    if value.is_empty() || value.starts_with('-') {
        return Err(
            "--reset-idle-timeout requires a positive duration (for example: 60s, 2m, or 1h)"
                .to_string()
        );
    }

    Ok(
        Command::ResetIdleTimeout {
            value: value.to_string(),
        }
    )
}


fn parse_control(
    args: &[String],
) -> Result<Command, String> {

    let show_renderer_status = args.iter().any(|arg| arg == "--show-renderer-status");
    if args.iter().filter(|arg| arg.as_str() == "--show-renderer-status").count() > 1 {
        return Err("--show-renderer-status may appear only once".to_string());
    }
    let args = args.iter().filter(|arg| arg.as_str() != "--show-renderer-status").cloned().collect::<Vec<_>>();
    if args.len() > 1 {

        return Err(
            "--effects accepts at most one shader filename or path"
                .to_string()
        );
    }


    let shader_name =
        match args.first() {

            Some(value) => {

                let value =
                    value.trim();


                if value.is_empty()
                    || value.starts_with('-')
                {

                    return Err(
                        "--effects accepts an optional shader filename or path"
                            .to_string()
                    );
                }


                Some(
                    value.to_string()
                )
            }


            None => {
                None
            }
        };


    Ok(
        Command::Control {
            shader_name,
            show_renderer_status,
        }
    )
}


fn parse_construct_lock_screen_kde(
    args: &[String],
) -> Result<Command, String> {

    if !args.is_empty() {

        return Err(
            "--construct-lock-screen-kde does not accept additional arguments"
                .to_string()
        );
    }


    Ok(
        Command::ConstructLockScreenKde
    )
}

fn require_no_extra_arguments(
    args: &[String],
    option: &str,
) -> Result<(), String> {

    if args.len()
        == 1
    {

        return Ok(());
    }


    Err(
        format!(
            "{} does not accept additional arguments",
            option
        )
    )
}


pub fn print_version() {

    println!(
        "Screenshaver {}",
        env!(
            "CARGO_PKG_VERSION"
        )
    );
}


pub fn print_help() {

    println!(
        "Screenshaver {}\n\
         A modern cross-desktop screensaver for Linux.\n\
         \n\
         Usage:\n\
             screenshaver [OPTION]\n\
         \n\
         Available options:\n\
         \n\
             --maker\n\
                 Launch Screenshaver Maker, the shader composition editor.\n\
             --start\n\
                 Start Screenshaver normally. Equivalent to launching without an option.\n\
         \n\
             --stop\n\
                 Stop the running Screenshaver program, regardless of its current state.\n\
         \n\
             -h, --help\n\
                 Display this help information.\n\
         \n\
             -V, --version\n\
                 Display the Screenshaver version.\n\
         \n\
             --effects [PATH]\n\
                 Open the Screenshaver Effects Manager.\n\
                 If PATH is supplied, preload that shader for policy editing.\n\
                 Combine --effects with --show-renderer-status to enable the diagnostic.\n\
         \n\
             --show-renderer-status\n\
                  Start Screenshaver with the temporary four-pipeline renderer-status diagnostic.\n\
         \n\
             --reset-idle-timeout <DURATION>\n\
                 Reset the database-backed screensaver idle timeout and exit.\n\
                 Examples: 60s, 2m, 1h. When screen locking is enabled,\n\
                 values below 60 seconds are stored as 60 seconds.\n\
         \n\
             --compare-databases <DATABASE_A> <DATABASE_B> [--exclude-metadata] [--exclude-local-config]\n\
                 Perform a comprehensive, read-only comparison of two Screenshaver databases.\n\
                 --exclude-metadata compares portable semantic data without local IDs/timestamps.\n\
                 --exclude-local-config omits runtime targets and application/target defaults.\n\
                 The two exclusion options may be used independently or together.\n\
         \n\
             --benchmark-render <SHADER_PATH>\n\
                 Benchmark a shader using Screenshaver rendering-path variants.\n\
                 Reports FPS, low-FPS, and frame-time statistics for comparison.\n\
         \n\
         Temporary development/setup options:\n\
         \n\
             --test-audio-motion <SHADER_PATH>\n\
                  Run the experimental audio-motion shader harness.\n\
                  Press Esc or close the test window to exit.\n\
         \n\
             --test-reverse-animation <SHADER_PATH>\n\
                 Render one shader at exactly -1.0x animation speed for 60 seconds.\n\
                 Press Esc to stop the test and return to the command line.\n\
                 Test load failures do not change shader validation/rejection state.\n\
         \n\
              --test-libdecor\n\
                  Open an isolated Wayland libdecor window (build with --features libdecor-test).\n\
         \n\
             --test-wallpaper-protocol\n\
                  Run isolated wallpaper pause/resume protocol checks and exit.\n\
         \n\
              --test-kde-wallpaper [SHADER_PATH]\n\
                   Run the native KDE Plasma shared-memory wallpaper producer test.\n\
                   Press Ctrl+C to stop; no Python runtime is required.\n\
         \n\
             --test-playlists\n\
                 Run developer Playlist database-management tests and exit.\n\
         \n\
             --test-mate-lock\n\
                  Temporarily test native MATE/X11 lock and GLX presentation.\n\
         \n\
             --test-lyrics\n\
                 Run the synchronized-lyrics development test and exit.\n\
         \n\
             --test-lyric-translation <LOCALE>\n\
                 Translate synchronized lyrics from the playing MPRIS track.\n\
                 Set SCREENSHAVER_M2M100_MODEL to test offline translation (see docs/LYRICS_OFFLINE_TEST.md).\n\
         \n\
             --localization <LOCALE>\n\
                 Persist the interface language and exit.\n\
         \n\
             --test-localization\n\
                 Test locale selection, translation lookup, and English fallback.\n\
         \n\
             --audit-translation [LOCALE|--all] [MODULE]\n\
                 Audit Rust source for user-facing English text not covered by localization.\n\
                 If LOCALE is omitted, use the database interface language.\n\
                 Use --all to audit every locale supported by the current Screenshaver build.\n\
                 If MODULE is supplied, scan only that Rust module while still auditing the selected locale catalog(s).\n\
         \n\
             --test-schema-reader [DATABASE_PATH]\n\
                 Read a Schema-1 database through the historical migration reader and exit.\n\
                 If DATABASE_PATH is omitted, use the normal Screenshaver database.\n\
                 Opens the selected database read-only and bypasses normal database preparation.\n\
         \n\
             --test-database-cutover-recovery\n\
             --test-migration-coordinator\n\
                  Exercise database migration cutover/recovery filesystem states and exit.\n\
                  Uses only a disposable temporary directory; the live database is not accessed.\n\
         \n\
             --construct-lock-screen-kde\n\
                 Construct/install the KDE lock-screen integration.\n\
                 Temporary development/setup command.\n\
         \n\
             --construct-lock-screen-mate\n\
                 Register and verify the MATE lock-screen theme without selecting it.\n\
                 Requires the trusted presenter to be installed separately.\n\
         \n\
             --construct-lock-screen-xfce\n\
                 Construct/configure the Xfce lock-screen integration.\n\
                 Temporary development/setup command.\n\
         \n\
         Examples:\n\
             screenshaver --start\n\
             screenshaver --stop\n\
             screenshaver --effects\n\
             screenshaver --maker\n\
             screenshaver --effects \"Heartfelt.glsl\"\n\
         \n\
         Configuration:\n\
             ~/.config/screenshaver/\n\
             ~/.config/screenshaver/screenshaver.toml\n\
             ~/.config/screenshaver/shaders/\n\
             ~/.config/screenshaver/screenshaver.log\n\
         \n\
         Project status:\n\
             Screenshaver is under active development.",
        env!(
            "CARGO_PKG_VERSION"
        )
    );
}


fn localization_usage_error() -> String {
    const KEY: &str = "cli.localization.locale_required";
    let localized = (|| -> Option<String> {
        let connection = rusqlite::Connection::open_with_flags(
            crate::locate_paths::database_path(),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        ).ok()?;
        let locale = crate::language_preferences::interface_locale(&connection).ok()?;
        let catalog = crate::manage_localization::Localization::load(&connection, &locale).ok()?;
        catalog.text(&connection, KEY).ok().filter(|text| !text.is_empty())
    })();
    localized.unwrap_or_else(|| crate::manage_localization::runtime_text_or_factory_english(KEY))
}

pub fn print_error(
    error: &str,
) {

    eprintln!(
        "Screenshaver {}\n\n\
         {}\n\n\
         Run 'screenshaver --help' to view available options.",
        env!(
            "CARGO_PKG_VERSION"
        ),
        error,
    );
}
