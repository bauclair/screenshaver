// Canonical Screenshaver localization keys.
//
// This is the authoritative English fallback catalog.  Locale modules must
// translate these stable keys rather than redefining English text or context.

use super::FactoryTranslationKey;

pub(crate) const TRANSLATION_KEYS: &[FactoryTranslationKey] = &[
    FactoryTranslationKey { key: "maker.module_library", english_text: "Module Library", translator_context: "Maker panel heading." },
    FactoryTranslationKey { key: "maker.shader_discovery", english_text: "Shader Discovery", translator_context: "Maker panel heading." },
    FactoryTranslationKey { key: "maker.live_preview", english_text: "Live Shader Preview", translator_context: "Maker panel heading." },
    FactoryTranslationKey { key: "maker.node_graph", english_text: "Node Graph", translator_context: "Maker panel heading." },
    FactoryTranslationKey { key: "language.tab", english_text: "Language", translator_context: "Interface language selection and confirmation." },
    FactoryTranslationKey { key: "language.help", english_text: "Select an interface language. Confirm the preview within 20 seconds to save it.", translator_context: "Interface language selection and confirmation." },
    FactoryTranslationKey { key: "language.confirm", english_text: "Keep this interface language?", translator_context: "Interface language selection and confirmation." },
    FactoryTranslationKey { key: "language.revert_in", english_text: "Automatic reversion in seconds", translator_context: "Interface language selection and confirmation." },
    FactoryTranslationKey { key: "language.keep", english_text: "Keep language", translator_context: "Interface language selection and confirmation." },
    FactoryTranslationKey { key: "language.revert", english_text: "Revert", translator_context: "Interface language selection and confirmation." },
    FactoryTranslationKey { key: "lyrics.no_translation", english_text: "No translation", translator_context: "Lyrics configuration control." },
    FactoryTranslationKey { key: "lyrics.translation_language", english_text: "Translation language", translator_context: "Lyrics configuration control." },
    FactoryTranslationKey { key: "lyrics.show_original", english_text: "Show original lyrics alongside translation", translator_context: "Lyrics configuration control." },
    FactoryTranslationKey {
        key: "app.name",
        english_text: "Screenshaver",
        translator_context: "Application name.",
    },
    FactoryTranslationKey {
        key: "target.screensaver",
        english_text: "Screensaver",
        translator_context: "User-facing name of the screensaver runtime target.",
    },
    FactoryTranslationKey {
        key: "target.wallpaper",
        english_text: "Wallpaper",
        translator_context: "User-facing name of the wallpaper runtime target.",
    },

    FactoryTranslationKey {
        key: "warning.desktop_icon_compatibility_title",
        english_text: "Desktop Icon Compatibility Warning",
        translator_context: "Title of the LXDE/X11 warning dialog explaining that PCManFM-managed desktop icons will be obscured while animated wallpaper rendering is active.",
    },

    FactoryTranslationKey {
        key: "warning.screen_locking_unavailable_title",
        english_text: "Screen Locking Unavailable",
        translator_context: "Title of the LXDE/X11 warning dialog explaining that Screenshaver secure screen locking is unavailable in that desktop environment.",
    },


    FactoryTranslationKey {
        key: "backup.directory_create_failed",
        english_text: "Unable to create Screenshaver backup directory '{path}': {error}",
        translator_context: "Error creating the backup directory. {path} and {error} are supplied values and must remain unchanged.",
    },

    FactoryTranslationKey {
        key: "backup.configuration_unavailable",
        english_text: "Backup configuration unavailable: {error}",
        translator_context: "Control Center message when backup configuration cannot be loaded. {error} is supplied error text and must remain unchanged.",
    },

    FactoryTranslationKey {
        key: "backup.heading",
        english_text: "Full Backups",
        translator_context: "Heading for full Screenshaver backup settings.",
    },

    FactoryTranslationKey {
        key: "backup.schedule_prefix",
        english_text: "Make full Screenshaver backups every",
        translator_context: "Checkbox label immediately before the numeric backup interval and the unit label.",
    },

    FactoryTranslationKey {
        key: "backup.days",
        english_text: "days",
        translator_context: "Unit label following the numeric full-backup interval.",
    },

    FactoryTranslationKey {
        key: "backup.configuration_saved",
        english_text: "Backup configuration saved.",
        translator_context: "Status message after backup settings are saved successfully.",
    },

    FactoryTranslationKey {
        key: "backup.last_reference",
        english_text: "Last backup reference: {reference}",
        translator_context: "Backup settings informational text. {reference} is stored backup reference data and must remain unchanged.",
    },

    FactoryTranslationKey {
        key: "backup.folder",
        english_text: "Backup folder: {path}",
        translator_context: "Backup settings informational text. {path} is a filesystem path and must remain unchanged.",
    },

    FactoryTranslationKey {
        key: "backup.now",
        english_text: "Backup Now",
        translator_context: "Button that immediately creates a full Screenshaver backup.",
    },

    FactoryTranslationKey {
        key: "backup.creating",
        english_text: "Creating full Screenshaver backup...",
        translator_context: "Status message while a full Screenshaver backup is being created.",
    },

    FactoryTranslationKey {
        key: "backup.created",
        english_text: "Backup created: {path}",
        translator_context: "Status message shown after a backup is created. {path} is the backup path and must remain unchanged.",
    },

    FactoryTranslationKey {
        key: "backup.failed",
        english_text: "Backup failed: {error}",
        translator_context: "Status message shown when backup creation fails. {error} is externally supplied error text and must remain unchanged.",
    },

    FactoryTranslationKey {
        key: "backup.restore",
        english_text: "Restore from Backup",
        translator_context: "Button for restoring Screenshaver from a backup.",
    },



// Restore from Backup.
    FactoryTranslationKey {
        key: "backup.restore.archive_open_failed",
        english_text: "Unable to open backup archive '{path}': {error}",
        translator_context: "Restore from Backup user-facing message. {path}, {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.cancel",
        english_text: "Cancel Restore",
        translator_context: "Restore from Backup user-facing message.",
    },
    FactoryTranslationKey {
        key: "backup.restore.cancelled",
        english_text: "Restore cancelled. No live Screenshaver files were changed.",
        translator_context: "Restore from Backup user-facing message.",
    },
    FactoryTranslationKey {
        key: "backup.restore.configuration_directory_prepare_failed",
        english_text: "Unable to prepare Screenshaver configuration directory '{path}': {error}",
        translator_context: "Restore from Backup user-facing message. {path}, {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.confirm",
        english_text: "Confirm Restore",
        translator_context: "Restore from Backup user-facing message.",
    },
    FactoryTranslationKey {
        key: "backup.restore.confirmation_explanation",
        english_text: "The selected backup has passed verification. Confirming will replace the current Screenshaver database and managed shaders. A verified rollback copy of the current installation will be created before cutover.",
        translator_context: "Restore from Backup user-facing message.",
    },
    FactoryTranslationKey {
        key: "backup.restore.copy_failed",
        english_text: "Unable to copy '{source}' to '{destination}': {error}",
        translator_context: "Restore from Backup user-facing message. {source}, {destination}, {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.database_cutover_begin_failed",
        english_text: "Unable to begin database restore cutover: {error}",
        translator_context: "Restore from Backup user-facing message. {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.database_cutover_prepare_failed",
        english_text: "Unable to prepare restored database for cutover: {error}",
        translator_context: "Restore from Backup user-facing message. {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.database_install_failed_retained",
        english_text: "Unable to install restored database; original database was retained: {error}",
        translator_context: "Restore from Backup user-facing message. {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.database_open_failed",
        english_text: "Unable to open restore database '{path}': {error}",
        translator_context: "Restore from Backup user-facing message. {path}, {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.database_rollback_failed",
        english_text: "Unable to restore pre-restore database: {error}",
        translator_context: "Restore from Backup user-facing message. {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.directory_create_failed",
        english_text: "Unable to create restore directory '{path}': {error}",
        translator_context: "Restore from Backup user-facing message. {path}, {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.directory_entry_read_failed",
        english_text: "Unable to read directory entry in '{path}': {error}",
        translator_context: "Restore from Backup user-facing message. {path}, {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.directory_enumerate_failed",
        english_text: "Unable to enumerate '{path}': {error}",
        translator_context: "Restore from Backup user-facing message. {path}, {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.duplicate_member",
        english_text: "Backup archive contains duplicate member '{member}'; restore was refused",
        translator_context: "Restore from Backup user-facing message. {member} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.entry_inspect_failed",
        english_text: "Unable to inspect '{path}': {error}",
        translator_context: "Restore from Backup user-facing message. {path}, {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.export_not_backup",
        english_text: "Selected Screenshaver archive is an export, not a full backup",
        translator_context: "Restore from Backup user-facing message.",
    },
    FactoryTranslationKey {
        key: "backup.restore.failed",
        english_text: "Backup restore failed: {error}",
        translator_context: "Restore from Backup user-facing message. {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.failed_database_preserve_failed",
        english_text: "Unable to preserve failed restored database: {error}",
        translator_context: "Restore from Backup user-facing message. {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.failed_shader_directory_preserve_failed",
        english_text: "Unable to preserve failed restored shader directory: {error}",
        translator_context: "Restore from Backup user-facing message. {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.final_validation_and_rollback_failed",
        english_text: "Restored database failed final validation: {error}. Automatic rollback also failed: {rollback_error}",
        translator_context: "Restore from Backup user-facing message. {error}, {rollback_error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.final_validation_failed_rolled_back",
        english_text: "Restored database failed final validation; pre-restore state was restored: {error}",
        translator_context: "Restore from Backup user-facing message. {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.installing",
        english_text: "Installing verified Screenshaver backup...",
        translator_context: "Restore from Backup user-facing message.",
    },
    FactoryTranslationKey {
        key: "backup.restore.invalid_managed_shader_member",
        english_text: "Backup contains an invalid managed-shader member '{member}'",
        translator_context: "Restore from Backup user-facing message. {member} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.live_database_missing",
        english_text: "Live database '{path}' does not exist; restore was refused",
        translator_context: "Restore from Backup user-facing message. {path} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.managed_shader_stage_failed",
        english_text: "Unable to stage managed shader '{filename}': {error}",
        translator_context: "Restore from Backup user-facing message. {filename}, {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.manifest_member_missing",
        english_text: "Backup manifest references missing archive member '{member}'",
        translator_context: "Restore from Backup user-facing message. {member} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.manifest_parse_failed",
        english_text: "Unable to parse backup manifest: {error}",
        translator_context: "Restore from Backup user-facing message. {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.member_sha256_failed",
        english_text: "Backup archive member '{member}' failed SHA-256 verification",
        translator_context: "Restore from Backup user-facing message. {member} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.package_sha256_failed",
        english_text: "Backup archive failed package SHA-256 verification",
        translator_context: "Restore from Backup user-facing message.",
    },
    FactoryTranslationKey {
        key: "backup.restore.path_remove_failed",
        english_text: "Unable to remove '{path}': {error}",
        translator_context: "Restore from Backup user-facing message. {path}, {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.ready_to_install",
        english_text: "Restore is ready to install",
        translator_context: "Restore from Backup user-facing message.",
    },
    FactoryTranslationKey {
        key: "backup.restore.rollback_directory_create_failed",
        english_text: "Unable to create restore rollback directory: {error}",
        translator_context: "Restore from Backup user-facing message. {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.rollback_snapshot_create_failed",
        english_text: "Unable to create pre-restore database snapshot '{path}': {error}",
        translator_context: "Restore from Backup user-facing message. {path}, {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.schema_mismatch",
        english_text: "Backup manifest reports database schema {manifest_schema}, but the staged database reports schema {database_schema}",
        translator_context: "Restore from Backup user-facing message. {manifest_schema}, {database_schema} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.selected_backup",
        english_text: "Backup: {path}",
        translator_context: "Restore from Backup user-facing message. {path} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.shader_cutover_begin_failed",
        english_text: "Unable to begin managed-shader restore; original database was restored: {error}",
        translator_context: "Restore from Backup user-facing message. {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.shader_install_and_rollback_failed",
        english_text: "Unable to install restored managed shaders: {error}. Automatic rollback also failed: {rollback_error}",
        translator_context: "Restore from Backup user-facing message. {error}, {rollback_error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.shader_install_failed_rolled_back",
        english_text: "Unable to install restored managed shaders; pre-restore state was restored: {error}",
        translator_context: "Restore from Backup user-facing message. {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.snapshot_missing_from_manifest",
        english_text: "Backup manifest does not identify a database snapshot",
        translator_context: "Restore from Backup user-facing message.",
    },
    FactoryTranslationKey {
        key: "backup.restore.snapshot_payload_missing",
        english_text: "Backup archive does not contain its declared database snapshot",
        translator_context: "Restore from Backup user-facing message.",
    },
    FactoryTranslationKey {
        key: "backup.restore.staged_database_write_failed",
        english_text: "Unable to write staged restore database '{path}': {error}",
        translator_context: "Restore from Backup user-facing message. {path}, {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.staged_shader_directory_create_failed",
        english_text: "Unable to create staged managed-shader directory '{path}': {error}",
        translator_context: "Restore from Backup user-facing message. {path}, {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.staged_successfully",
        english_text: "Backup verified and staged successfully: {archive} | created {created} | Screenshaver {version} | database schema {source_schema} -> {staged_schema} | managed shaders {shader_count} | staging {staging}. No live Screenshaver files were changed.",
        translator_context: "Restore from Backup user-facing message. {archive}, {created}, {version}, {source_schema}, {staged_schema}, {shader_count}, {staging} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.staging_create_failed",
        english_text: "Unable to create restore staging directory '{path}': {error}",
        translator_context: "Restore from Backup user-facing message. {path}, {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.staging_failed",
        english_text: "Backup restore staging failed: {error}",
        translator_context: "Restore from Backup user-facing message. {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.stale_staging_remove_failed",
        english_text: "Unable to remove stale restore staging directory '{path}': {error}",
        translator_context: "Restore from Backup user-facing message. {path}, {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.success",
        english_text: "Backup restored successfully. The restored database and managed shaders passed final validation. Close the Effects Manager so Screenshaver can reload the restored configuration.",
        translator_context: "Restore from Backup user-facing message.",
    },
    FactoryTranslationKey {
        key: "backup.restore.unsafe_member",
        english_text: "Backup archive contains an unsafe member path '{member}'; restore was refused",
        translator_context: "Restore from Backup user-facing message. {member} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.unsupported_filesystem_entry",
        english_text: "Restore refused to copy unsupported filesystem entry '{path}'",
        translator_context: "Restore from Backup user-facing message. {path} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.unsupported_format",
        english_text: "Unsupported Screenshaver backup format '{format}' version {version}",
        translator_context: "Restore from Backup user-facing message. {format}, {version} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.unsupported_snapshot_path",
        english_text: "Backup manifest contains an unsupported database snapshot path '{path}'",
        translator_context: "Restore from Backup user-facing message. {path} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.zip_member_inspect_failed",
        english_text: "Unable to inspect backup ZIP member {index}: {error}",
        translator_context: "Restore from Backup user-facing message. {index}, {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.zip_member_read_failed",
        english_text: "Unable to read backup ZIP member '{member}': {error}",
        translator_context: "Restore from Backup user-facing message. {member}, {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "backup.restore.zip_read_failed",
        english_text: "Unable to read backup ZIP archive: {error}",
        translator_context: "Restore from Backup user-facing message. {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "database.restore.historical_staged_replace_failed",
        english_text: "Unable to replace historical staged restore database '{path}': {error}",
        translator_context: "Restore from Backup user-facing message. {path}, {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "database.restore.reconstructed_promote_failed",
        english_text: "Unable to promote reconstructed staged restore database '{source}' to '{destination}': {error}",
        translator_context: "Restore from Backup user-facing message. {source}, {destination}, {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "database.restore.reconstruction_failed",
        english_text: "Staged restore database reconstruction from schema {source_schema} to schema {destination_schema} failed: {error}",
        translator_context: "Restore from Backup user-facing message. {source_schema}, {destination_schema}, {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "database.restore.reconstruction_validation_failed",
        english_text: "Staged restore database reconstructed from schema {source_schema} failed validation: {error}",
        translator_context: "Restore from Backup user-facing message. {source_schema}, {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "database.restore.staged_database_missing",
        english_text: "Unable to prepare staged restore database because '{path}' does not exist",
        translator_context: "Restore from Backup user-facing message. {path} are supplied values and must remain unchanged.",
    },

    FactoryTranslationKey {
        key: "tab.appearance",
        english_text: "Appearance",
        translator_context: "Configuration nested-tab label.",
    },

    FactoryTranslationKey {
        key: "tab.rendering",
        english_text: "Rendering",
        translator_context: "Configuration nested-tab label.",
    },

    FactoryTranslationKey {
        key: "tab.lyrics",
        english_text: "Lyrics",
        translator_context: "Configuration nested-tab label.",
    },

    FactoryTranslationKey {
        key: "tab.data_io",
        english_text: "Data I/O",
        translator_context: "Configuration nested-tab label.",
    },

    FactoryTranslationKey {
        key: "config.unavailable",
        english_text: "Configuration is not available.",
        translator_context: "Message when configuration data cannot be loaded.",
    },

    FactoryTranslationKey {
        key: "config.save",
        english_text: "Save Configuration",
        translator_context: "Button that saves Control Center configuration.",
    },

    FactoryTranslationKey {
        key: "config.saving",
        english_text: "Saving configuration...",
        translator_context: "Status while configuration is being saved.",
    },

    FactoryTranslationKey {
        key: "common.cancel",
        english_text: "Cancel",
        translator_context: "Generic cancel button.",
    },

    FactoryTranslationKey {
        key: "config.discarded",
        english_text: "Configuration changes discarded.",
        translator_context: "Status after configuration edits are discarded.",
    },

    FactoryTranslationKey {
        key: "data_io.heading",
        english_text: "Data I/O",
        translator_context: "Data import/export and backup page heading.",
    },

    FactoryTranslationKey {
        key: "data_io.description",
        english_text: "Create recovery backups or import/export portable Screenshaver data.",
        translator_context: "Description of the Data I/O page.",
    },

    FactoryTranslationKey {
        key: "data_io.portable_data",
        english_text: "Portable Data",
        translator_context: "Heading for portable import/export data.",
    },

    FactoryTranslationKey {
        key: "data_io.import",
        english_text: "Import...",
        translator_context: "Button opening the import wizard.",
    },

    FactoryTranslationKey {
        key: "data_io.export",
        english_text: "Export...",
        translator_context: "Button opening the export wizard.",
    },

    FactoryTranslationKey {
        key: "appearance.heading",
        english_text: "Appearance Defaults",
        translator_context: "Appearance configuration heading.",
    },

    FactoryTranslationKey {
        key: "appearance.show_splash",
        english_text: "Show splash screen",
        translator_context: "Checkbox controlling the splash screen.",
    },

    FactoryTranslationKey {
        key: "appearance.screensaver_subtitles",
        english_text: "Screensaver subtitles",
        translator_context: "Checkbox controlling screensaver subtitles.",
    },

    FactoryTranslationKey {
        key: "appearance.subtitle_placement",
        english_text: "Subtitle placement:",
        translator_context: "Label for subtitle placement.",
    },

    FactoryTranslationKey {
        key: "appearance.wallpaper_notifications",
        english_text: "Wallpaper Notifications",
        translator_context: "Checkbox controlling wallpaper notifications.",
    },

    FactoryTranslationKey {
        key: "placement.top_left",
        english_text: "Top left",
        translator_context: "Displayed subtitle placement option; stored token remains top:left.",
    },

    FactoryTranslationKey {
        key: "placement.top_center",
        english_text: "Top center",
        translator_context: "Displayed subtitle placement option; stored token remains top:center.",
    },

    FactoryTranslationKey {
        key: "placement.top_right",
        english_text: "Top right",
        translator_context: "Displayed subtitle placement option; stored token remains top:right.",
    },

    FactoryTranslationKey {
        key: "placement.bottom_left",
        english_text: "Bottom left",
        translator_context: "Displayed subtitle placement option; stored token remains bottom:left.",
    },

    FactoryTranslationKey {
        key: "placement.bottom_center",
        english_text: "Bottom center",
        translator_context: "Displayed subtitle placement option; stored token remains bottom:center.",
    },

    FactoryTranslationKey {
        key: "placement.bottom_right",
        english_text: "Bottom right",
        translator_context: "Displayed subtitle placement option; stored token remains bottom:right.",
    },

    FactoryTranslationKey {
        key: "target.screensaver_settings",
        english_text: "Screensaver Settings and Defaults",
        translator_context: "Screensaver configuration page heading.",
    },

    FactoryTranslationKey {
        key: "target.wallpaper_settings",
        english_text: "Wallpaper Settings and Defaults",
        translator_context: "Wallpaper configuration page heading.",
    },

    FactoryTranslationKey {
        key: "common.enabled",
        english_text: "Enabled",
        translator_context: "Generic enabled checkbox label.",
    },

    FactoryTranslationKey {
        key: "target.display_format",
        english_text: "Display Format:",
        translator_context: "Wallpaper display-format label.",
    },

    FactoryTranslationKey {
        key: "target.display_format_help",
        english_text: "Selects whether wallpaper is presented full-screen or in a normal desktop-managed window.",
        translator_context: "Help for wallpaper display format.",
    },

    FactoryTranslationKey {
        key: "target.full_screen",
        english_text: "Full-screen",
        translator_context: "Displayed wallpaper format; stored enum remains unchanged.",
    },

    FactoryTranslationKey {
        key: "target.windowshader",
        english_text: "Windowshader",
        translator_context: "Displayed windowshader wallpaper format.",
    },

    FactoryTranslationKey {
        key: "target.mode",
        english_text: "Mode:",
        translator_context: "Runtime display mode label.",
    },

    FactoryTranslationKey {
        key: "mode.ordered",
        english_text: "Ordered",
        translator_context: "Displayed ordered mode; stored token remains ordered.",
    },

    FactoryTranslationKey {
        key: "mode.random",
        english_text: "Random",
        translator_context: "Displayed random mode; stored token remains random.",
    },

    FactoryTranslationKey {
        key: "mode.single",
        english_text: "Single",
        translator_context: "Displayed single mode; stored token remains single.",
    },

    FactoryTranslationKey {
        key: "mode.playlist",
        english_text: "Playlist",
        translator_context: "Displayed playlist mode; stored token remains playlist.",
    },

    FactoryTranslationKey {
        key: "target.policy",
        english_text: "Policy:",
        translator_context: "Policy selector label.",
    },

    FactoryTranslationKey {
        key: "target.select_policy",
        english_text: "<select policy>",
        translator_context: "Placeholder for an unselected policy.",
    },

    FactoryTranslationKey {
        key: "target.single_policy_selected",
        english_text: "Single {target} policy selected: {name}.",
        translator_context: "Status after selecting a single policy. {target} is localized target text; {name} is user-authored and unchanged.",
    },

    FactoryTranslationKey {
        key: "target.no_eligible_policies",
        english_text: "No eligible policies",
        translator_context: "Disabled selector text when no policies are eligible.",
    },

    FactoryTranslationKey {
        key: "target.playlist",
        english_text: "Playlist:",
        translator_context: "Playlist selector label.",
    },

    FactoryTranslationKey {
        key: "target.select_playlist",
        english_text: "<select playlist>",
        translator_context: "Placeholder for an unselected playlist.",
    },

    FactoryTranslationKey {
        key: "target.no_playlists",
        english_text: "No playlists available",
        translator_context: "Disabled selector text when no playlists exist.",
    },

    FactoryTranslationKey {
        key: "target.playlist_selected",
        english_text: "{target} playlist selected: {name}.",
        translator_context: "Status after selecting a playlist. {target} is localized target text; {name} is user-authored and unchanged.",
    },

    FactoryTranslationKey {
        key: "target.playlists_unavailable",
        english_text: "Unable to load playlists",
        translator_context: "Disabled selector text when playlists cannot be loaded.",
    },

    FactoryTranslationKey {
        key: "target.interval",
        english_text: "Interval:",
        translator_context: "Display interval label.",
    },

    FactoryTranslationKey {
        key: "unit.seconds_lower",
        english_text: "seconds",
        translator_context: "Lowercase seconds unit label.",
    },

    FactoryTranslationKey {
        key: "target.idle_timeout",
        english_text: "Idle timeout:",
        translator_context: "Screensaver idle timeout label.",
    },

    FactoryTranslationKey {
        key: "unit.seconds",
        english_text: "Seconds",
        translator_context: "Seconds unit option.",
    },

    FactoryTranslationKey {
        key: "unit.minutes",
        english_text: "Minutes",
        translator_context: "Minutes unit option.",
    },

    FactoryTranslationKey {
        key: "unit.hours",
        english_text: "Hours",
        translator_context: "Hours unit option.",
    },

    FactoryTranslationKey {
        key: "target.animation_speed",
        english_text: "Animation speed:",
        translator_context: "Animation speed label.",
    },

    FactoryTranslationKey {
        key: "target.texture",
        english_text: "Texture:",
        translator_context: "Texture selector label.",
    },

    FactoryTranslationKey {
        key: "common.random",
        english_text: "Random",
        translator_context: "Displayed random option; stored token remains random.",
    },

    FactoryTranslationKey {
        key: "target.texture_catalog_unavailable",
        english_text: "Texture catalog unavailable",
        translator_context: "Disabled text when texture catalog cannot load.",
    },

    FactoryTranslationKey {
        key: "target.texture_choices_failed",
        english_text: "Unable to load texture choices: {error}",
        translator_context: "Status when texture choices cannot load; {error} remains unchanged.",
    },

    FactoryTranslationKey {
        key: "target.palette",
        english_text: "Palette:",
        translator_context: "Palette selector label.",
    },

    FactoryTranslationKey {
        key: "target.texture_primitives",
        english_text: "Texture primitives:",
        translator_context: "Texture primitive-count label.",
    },

    FactoryTranslationKey {
        key: "target.single_policy_required",
        english_text: "Select a shader policy for Single {target} display mode.",
        translator_context: "Status requiring a policy for Single mode; {target} is localized.",
    },

    FactoryTranslationKey {
        key: "lyrics.heading",
        english_text: "Lyrics",
        translator_context: "Lyrics configuration heading.",
    },

    FactoryTranslationKey {
        key: "lyrics.display",
        english_text: "Display synchronized song lyrics (windowshader only)",
        translator_context: "Checkbox enabling synchronized lyrics.",
    },

    FactoryTranslationKey {
        key: "lyrics.display_help",
        english_text: "Displays synchronized lyrics for the currently playing song over the windowshader. Lyrics are obtained automatically when available.",
        translator_context: "Help for synchronized lyrics.",
    },

    FactoryTranslationKey {
        key: "rendering.heading",
        english_text: "Rendering Defaults",
        translator_context: "Rendering defaults heading.",
    },

    FactoryTranslationKey {
        key: "rendering.fps",
        english_text: "Rendered FPS:",
        translator_context: "Rendered FPS label.",
    },

    FactoryTranslationKey {
        key: "rendering.anti_aliasing",
        english_text: "Anti-aliasing:",
        translator_context: "Anti-aliasing label.",
    },

    FactoryTranslationKey {
        key: "rendering.dithering",
        english_text: "Dithering:",
        translator_context: "Dithering label.",
    },

    FactoryTranslationKey {
        key: "rendering.color_precision",
        english_text: "Color precision:",
        translator_context: "Color precision label.",
    },

    FactoryTranslationKey {
        key: "rendering.render_scale",
        english_text: "Render scale:",
        translator_context: "Render scale label.",
    },

    FactoryTranslationKey {
        key: "rendering.off",
        english_text: "Off",
        translator_context: "Displayed disabled rendering option; stored token remains off.",
    },

    FactoryTranslationKey {
        key: "rendering.fxaa",
        english_text: "FXAA",
        translator_context: "FXAA rendering option.",
    },

    FactoryTranslationKey {
        key: "rendering.subtle",
        english_text: "Subtle",
        translator_context: "Displayed subtle dithering option; stored token remains subtle.",
    },

    FactoryTranslationKey {
        key: "rendering.auto",
        english_text: "Automatic",
        translator_context: "Displayed automatic precision option; stored token remains auto.",
    },

    FactoryTranslationKey {
        key: "rendering.standard",
        english_text: "Standard",
        translator_context: "Displayed standard precision option; stored token remains standard.",
    },

    FactoryTranslationKey {
        key: "rendering.high",
        english_text: "High",
        translator_context: "Displayed high precision option; stored token remains high.",
    },

    FactoryTranslationKey {
        key: "target.palette_unavailable",
        english_text: "Curated palette unavailable",
        translator_context: "Disabled text when curated palette cannot load.",
    },

    FactoryTranslationKey {
        key: "target.palette_choices_failed",
        english_text: "Unable to load curated palette choices: {error}",
        translator_context: "Status when curated palette choices cannot load.",
    },

    FactoryTranslationKey {
        key: "target.palette_selected",
        english_text: "{target} default palette selected: {name}.",
        translator_context: "Status after choosing a default palette. {name} is factory palette description and remains verbatim for now.",
    },


    FactoryTranslationKey {
        key: "post.tab.visual_quality",
        english_text: "Visual Quality",
        translator_context: "Post-Processing nested-tab label.",
    },

    FactoryTranslationKey {
        key: "post.tab.image_transforms",
        english_text: "Image Transforms",
        translator_context: "Post-Processing nested-tab label.",
    },

    FactoryTranslationKey {
        key: "post.tab.audiovisual",
        english_text: "Audiovisual",
        translator_context: "Post-Processing nested-tab label.",
    },

    FactoryTranslationKey {
        key: "post.tab.audio_motion",
        english_text: "Audio Motion",
        translator_context: "Post-Processing nested-tab label.",
    },

    FactoryTranslationKey {
        key: "post.common.unchanged",
        english_text: "Unchanged",
        translator_context: "Bulk-edit option that leaves a value unchanged.",
    },

    FactoryTranslationKey {
        key: "post.common.enabled",
        english_text: "Enabled",
        translator_context: "Bulk-edit boolean enabled option.",
    },

    FactoryTranslationKey {
        key: "post.common.disabled",
        english_text: "Disabled",
        translator_context: "Bulk-edit boolean disabled option.",
    },

    FactoryTranslationKey {
        key: "post.common.off",
        english_text: "Off",
        translator_context: "Disabled effect option.",
    },

    FactoryTranslationKey {
        key: "post.visual.anti_aliasing",
        english_text: "Anti-Aliasing:",
        translator_context: "Post-processing anti-aliasing label.",
    },

    FactoryTranslationKey {
        key: "post.visual.anti_aliasing_help",
        english_text: "Controls edge smoothing for the rendered shader.",
        translator_context: "Help for anti-aliasing.",
    },

    FactoryTranslationKey {
        key: "post.visual.dithering",
        english_text: "Dithering:",
        translator_context: "Post-processing dithering label.",
    },

    FactoryTranslationKey {
        key: "post.visual.dithering_help",
        english_text: "Controls subtle dithering used to reduce visible color banding.",
        translator_context: "Help for dithering.",
    },

    FactoryTranslationKey {
        key: "post.visual.subtle",
        english_text: "Subtle",
        translator_context: "Subtle dithering option.",
    },

    FactoryTranslationKey {
        key: "post.visual.color_precision",
        english_text: "Color Precision:",
        translator_context: "Post-processing color-precision label.",
    },

    FactoryTranslationKey {
        key: "post.visual.color_precision_help",
        english_text: "Selects the color precision used by post-processing.",
        translator_context: "Help for color precision.",
    },

    FactoryTranslationKey {
        key: "post.visual.automatic",
        english_text: "Automatic",
        translator_context: "Automatic color precision option.",
    },

    FactoryTranslationKey {
        key: "post.visual.standard_precision",
        english_text: "Standard Precision",
        translator_context: "Standard color precision option.",
    },

    FactoryTranslationKey {
        key: "post.visual.high_precision",
        english_text: "High Precision",
        translator_context: "High color precision option.",
    },

    FactoryTranslationKey {
        key: "post.transform.invert_colors",
        english_text: "Invert Colors",
        translator_context: "Invert-colors control.",
    },

    FactoryTranslationKey {
        key: "post.transform.invert_colors_help",
        english_text: "Inverts the final rendered colors.",
        translator_context: "Help for invert colors.",
    },

    FactoryTranslationKey {
        key: "post.transform.flip_horizontal",
        english_text: "Flip Horizontal",
        translator_context: "Horizontal flip control.",
    },

    FactoryTranslationKey {
        key: "post.transform.flip_horizontal_help",
        english_text: "Mirrors the final image horizontally.",
        translator_context: "Help for horizontal flip.",
    },

    FactoryTranslationKey {
        key: "post.transform.flip_vertical",
        english_text: "Flip Vertical",
        translator_context: "Vertical flip control.",
    },

    FactoryTranslationKey {
        key: "post.transform.flip_vertical_help",
        english_text: "Mirrors the final image vertically.",
        translator_context: "Help for vertical flip.",
    },

    FactoryTranslationKey {
        key: "post.transform.hue_rotation",
        english_text: "Hue Rotation:",
        translator_context: "Hue-rotation slider label.",
    },

    FactoryTranslationKey {
        key: "post.transform.hue_rotation_help",
        english_text: "Rotates the displayed shader colors around the hue wheel.",
        translator_context: "Help for hue rotation.",
    },

    FactoryTranslationKey {
        key: "post.audio.effect",
        english_text: "Audiovisual Effect:",
        translator_context: "Audiovisual effect selector label.",
    },

    FactoryTranslationKey {
        key: "post.audio.effect_help",
        english_text: "Selects the audio-driven post-processing effect: Off, Audio Bloom, Spectral Bloom, or Loudness Bloom.",
        translator_context: "Help for audiovisual effect selector.",
    },

    FactoryTranslationKey {
        key: "post.audio.audio_bloom",
        english_text: "Audio Bloom",
        translator_context: "Audio Bloom effect name.",
    },

    FactoryTranslationKey {
        key: "post.audio.spectral_bloom",
        english_text: "Spectral Bloom",
        translator_context: "Spectral Bloom effect name.",
    },

    FactoryTranslationKey {
        key: "post.audio.loudness_bloom",
        english_text: "Loudness Bloom",
        translator_context: "Loudness Bloom effect name.",
    },

    FactoryTranslationKey {
        key: "post.audio.bloom_intensity",
        english_text: "Bloom Intensity:",
        translator_context: "Bloom intensity slider label.",
    },

    FactoryTranslationKey {
        key: "post.audio.bloom_intensity_help",
        english_text: "Controls the strength of the selected Bloom mode.",
        translator_context: "Help for bloom intensity.",
    },

    FactoryTranslationKey {
        key: "post.audio.bloom_saturation",
        english_text: "Bloom Saturation:",
        translator_context: "Bloom saturation slider label.",
    },

    FactoryTranslationKey {
        key: "post.audio.bloom_saturation_help",
        english_text: "Boosts bloom color saturation from the neutral 1.0 level up to 2.0 without changing the displayed shader colors.",
        translator_context: "Help for bloom saturation.",
    },

    FactoryTranslationKey {
        key: "post.audio.bloom_threshold",
        english_text: "Bloom Threshold:",
        translator_context: "Bloom threshold slider label.",
    },

    FactoryTranslationKey {
        key: "post.audio.bloom_threshold_help",
        english_text: "Controls the brightness threshold used to extract bloom.",
        translator_context: "Help for bloom threshold.",
    },

    FactoryTranslationKey {
        key: "post.audio.frequency_rotation",
        english_text: "Frequency Rotation:",
        translator_context: "Frequency rotation slider label.",
    },

    FactoryTranslationKey {
        key: "post.audio.frequency_rotation_help",
        english_text: "Rotates Audio/Spectral frequency-to-color mapping. Disabled for Loudness Bloom.",
        translator_context: "Help for frequency rotation.",
    },

    FactoryTranslationKey {
        key: "post.audio.invert_frequency",
        english_text: "Invert Frequency Mapping",
        translator_context: "Invert-frequency-mapping control.",
    },

    FactoryTranslationKey {
        key: "post.audio.invert_frequency_help",
        english_text: "Reverses Audio/Spectral low-to-high color-frequency mapping. Disabled for Loudness Bloom.",
        translator_context: "Help for inverted frequency mapping.",
    },

    FactoryTranslationKey {
        key: "post.motion.effect",
        english_text: "Audio Motion Effect:",
        translator_context: "Audio Motion effect selector label.",
    },

    FactoryTranslationKey {
        key: "post.motion.effect_help",
        english_text: "Selects an audio-driven full-frame motion effect. Woofer from Hell uses LRCMUX vocal timing for inverse-cone motion. FFT Mirror Warp uses a mirrored 48-channel FFT trace. Polar Propeller uses the same 48-channel FFT response in a rotating radial deformation.",
        translator_context: "Help for Audio Motion selector. Product/effect names and LRCMUX/FFT remain unchanged.",
    },

    FactoryTranslationKey {
        key: "post.motion.woofer",
        english_text: "Woofer from Hell",
        translator_context: "Audio Motion effect name; localize this user-visible feature name.",
    },

    FactoryTranslationKey {
        key: "post.motion.fft_mirror",
        english_text: "FFT Mirror Warp",
        translator_context: "Audio Motion effect name; localize this user-visible feature name.",
    },

    FactoryTranslationKey {
        key: "post.motion.polar_propeller",
        english_text: "Polar Propeller",
        translator_context: "Audio Motion effect name; localize this user-visible feature name.",
    },

    FactoryTranslationKey {
        key: "post.bulk.exclude",
        english_text: "Click to exclude this value from Bulk Edit",
        translator_context: "Tooltip for removing a value from Bulk Edit.",
    },

    FactoryTranslationKey {
        key: "post.bulk.include",
        english_text: "Click to include this value in Bulk Edit",
        translator_context: "Tooltip for adding a value to Bulk Edit.",
    },
    FactoryTranslationKey {
        key: "export.window_title",
        english_text: "Export Screenshaver Data",
        translator_context: "Export wizard window title.",
    },
    FactoryTranslationKey {
        key: "export.stage.select_focus",
        english_text: "Select Export Focus",
        translator_context: "Export wizard stage/page label.",
    },
    FactoryTranslationKey {
        key: "export.stage.select_data",
        english_text: "Select Data",
        translator_context: "Export wizard stage label.",
    },
    FactoryTranslationKey {
        key: "export.destination",
        english_text: "Destination",
        translator_context: "Export wizard destination stage/heading.",
    },
    FactoryTranslationKey {
        key: "export.review_confirm",
        english_text: "Review & Confirm",
        translator_context: "Export wizard review stage/heading.",
    },
    FactoryTranslationKey {
        key: "export.results",
        english_text: "Results",
        translator_context: "Export wizard results stage/heading.",
    },
    FactoryTranslationKey {
        key: "export.policies",
        english_text: "Policies",
        translator_context: "Export wizard category label.",
    },
    FactoryTranslationKey {
        key: "export.shaders",
        english_text: "Shaders",
        translator_context: "Export wizard category label.",
    },
    FactoryTranslationKey {
        key: "export.playlists",
        english_text: "Playlists",
        translator_context: "Export wizard category label.",
    },
    FactoryTranslationKey {
        key: "export.select_policies",
        english_text: "Select Policies",
        translator_context: "Export wizard selectable policy category.",
    },
    FactoryTranslationKey {
        key: "export.select_shaders",
        english_text: "Select Shaders",
        translator_context: "Export wizard selectable shader category.",
    },
    FactoryTranslationKey {
        key: "export.select_playlists",
        english_text: "Select Playlists",
        translator_context: "Export wizard selectable playlist category.",
    },
    FactoryTranslationKey {
        key: "export.focus",
        english_text: "Export Focus:",
        translator_context: "Export wizard focus selector label.",
    },
    FactoryTranslationKey {
        key: "export.focus_heading",
        english_text: "Export Focus",
        translator_context: "Export wizard review heading.",
    },
    FactoryTranslationKey {
        key: "export.focus_help",
        english_text: "Select the type of Screenshaver data that will drive this export. Policies lets you choose policies and automatically includes their required shaders and related playlists. Shaders lets you choose shaders and automatically includes their associated policies and playlists. Playlists lets you choose playlists and automatically includes their member policies and required shaders. Automatically included items are read-only.",
        translator_context: "Export wizard help text explaining how the selected export focus determines automatically included policies, shaders, and playlists.",
    },
    FactoryTranslationKey {
        key: "export.destination_help",
        english_text: "Choose the directory where the portable Screenshaver export archive will be created.",
        translator_context: "Tooltip/help for export destination.",
    },
    FactoryTranslationKey {
        key: "export.select_all",
        english_text: "Select All",
        translator_context: "Export wizard selection button.",
    },
    FactoryTranslationKey {
        key: "export.clear_all",
        english_text: "Clear All",
        translator_context: "Export wizard selection button.",
    },
    FactoryTranslationKey {
        key: "export.selected_count",
        english_text: "{selected} of {total} selected",
        translator_context: "Export selection count. Parameters are numeric.",
    },
    FactoryTranslationKey {
        key: "export.policies_included",
        english_text: "Policies Included ({count})",
        translator_context: "Read-only included policy count.",
    },
    FactoryTranslationKey {
        key: "export.shaders_included",
        english_text: "Shaders Included ({count})",
        translator_context: "Read-only included shader count.",
    },
    FactoryTranslationKey {
        key: "export.playlists_included",
        english_text: "Playlists Included ({count})",
        translator_context: "Read-only included playlist count.",
    },
    FactoryTranslationKey {
        key: "export.resolve_failed",
        english_text: "Unable to resolve effective export policies: {error}",
        translator_context: "Export selection error; error is supplied text.",
    },
    FactoryTranslationKey {
        key: "export.policies_resolved",
        english_text: "{count} included policies resolved and validated for portable export.",
        translator_context: "Export selection validation status.",
    },
    FactoryTranslationKey {
        key: "export.select_at_least_one",
        english_text: "Select at least one {type} to continue.",
        translator_context: "Export selection requirement; type is localized category text.",
    },
    FactoryTranslationKey {
        key: "export.destination_folder",
        english_text: "Destination Folder:",
        translator_context: "Export destination folder label.",
    },
    FactoryTranslationKey {
        key: "export.browse",
        english_text: "Browse...",
        translator_context: "Browse for export destination button.",
    },
    FactoryTranslationKey {
        key: "export.filename",
        english_text: "Export Filename:",
        translator_context: "Export filename label.",
    },
    FactoryTranslationKey {
        key: "export.filename_invalid",
        english_text: "Enter a filename without directory separators.",
        translator_context: "Export filename validation message.",
    },
    FactoryTranslationKey {
        key: "export.filename_exists",
        english_text: "That filename already exists. Export will use: {filename}",
        translator_context: "Collision-safe export filename notice.",
    },
    FactoryTranslationKey {
        key: "export.contents",
        english_text: "Export Contents",
        translator_context: "Export review heading.",
    },
    FactoryTranslationKey {
        key: "export.policies_colon",
        english_text: "Policies:",
        translator_context: "Export review/result label.",
    },
    FactoryTranslationKey {
        key: "export.shaders_colon",
        english_text: "Shaders:",
        translator_context: "Export review/result label.",
    },
    FactoryTranslationKey {
        key: "export.playlists_colon",
        english_text: "Playlists:",
        translator_context: "Export review/result label.",
    },
    FactoryTranslationKey {
        key: "export.format_name",
        english_text: "Screenshaver Export Format 1",
        translator_context: "User-visible name of Screenshaver portable export format; Screenshaver remains unchanged.",
    },

    FactoryTranslationKey {
        key: "export.format",
        english_text: "Export Format",
        translator_context: "Export review heading.",
    },
    FactoryTranslationKey {
        key: "export.review_safety",
        english_text: "No Screenshaver configuration will be changed. Export creates a portable copy of the items shown above.",
        translator_context: "Export review safety statement.",
    },
    FactoryTranslationKey {
        key: "export.export_colon",
        english_text: "Export:",
        translator_context: "Export result label.",
    },
    FactoryTranslationKey {
        key: "export.passed",
        english_text: "PASSED",
        translator_context: "Successful export status.",
    },
    FactoryTranslationKey {
        key: "export.failed",
        english_text: "FAILED",
        translator_context: "Failed export status.",
    },
    FactoryTranslationKey {
        key: "export.archive",
        english_text: "Archive: {path}",
        translator_context: "Successful export archive path; path must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.result_counts",
        english_text: "Policies: {policies}    Shaders: {shaders}    Playlists: {playlists}",
        translator_context: "Successful export counts.",
    },
    FactoryTranslationKey {
        key: "export.no_archive_installed",
        english_text: "No completed export archive was installed.",
        translator_context: "Failed export result note.",
    },
    FactoryTranslationKey {
        key: "export.not_run",
        english_text: "Export has not been run.",
        translator_context: "Export results placeholder.",
    },
    FactoryTranslationKey {
        key: "export.back",
        english_text: "< Back",
        translator_context: "Export wizard navigation button.",
    },
    FactoryTranslationKey {
        key: "export.action",
        english_text: "Export",
        translator_context: "Export wizard action button.",
    },
    FactoryTranslationKey {
        key: "export.next",
        english_text: "Next >",
        translator_context: "Export wizard navigation button.",
    },
    FactoryTranslationKey {
        key: "export.finish",
        english_text: "Finish",
        translator_context: "Export wizard completion button.",
    },
    FactoryTranslationKey {
        key: "import.window_title",
        english_text: "Import Screenshaver Data",
        translator_context: "Import wizard window title.",
    },
    FactoryTranslationKey {
        key: "import.stage.select_archive",
        english_text: "Select Archive",
        translator_context: "Import wizard stage.",
    },
    FactoryTranslationKey {
        key: "import.stage.inspect_archive",
        english_text: "Inspect Archive",
        translator_context: "Import wizard stage.",
    },
    FactoryTranslationKey {
        key: "import.stage.resolve_conflicts",
        english_text: "Resolve Conflicts",
        translator_context: "Import wizard stage.",
    },
    FactoryTranslationKey {
        key: "import.review_confirm",
        english_text: "Review & Confirm",
        translator_context: "Import wizard stage.",
    },
    FactoryTranslationKey {
        key: "import.results",
        english_text: "Results",
        translator_context: "Import wizard stage.",
    },
    FactoryTranslationKey {
        key: "import.select_archive_help",
        english_text: "Select a Screenshaver export archive to inspect. No Screenshaver data will be changed at this stage.",
        translator_context: "Import selection help.",
    },
    FactoryTranslationKey {
        key: "import.archive_colon",
        english_text: "Archive:",
        translator_context: "Import field label.",
    },
    FactoryTranslationKey {
        key: "import.archive_ready",
        english_text: "The archive is ready for read-only inspection.",
        translator_context: "Import status.",
    },
    FactoryTranslationKey {
        key: "import.no_archive_selected",
        english_text: "No archive selected.",
        translator_context: "Import status.",
    },
    FactoryTranslationKey {
        key: "import.inspection_not_run",
        english_text: "Archive inspection has not been run.",
        translator_context: "Import status.",
    },
    FactoryTranslationKey {
        key: "import.archive_inspection_colon",
        english_text: "Archive Inspection:",
        translator_context: "Import heading.",
    },
    FactoryTranslationKey {
        key: "import.pass",
        english_text: "PASS",
        translator_context: "Inspection status.",
    },
    FactoryTranslationKey {
        key: "import.fail",
        english_text: "FAIL",
        translator_context: "Inspection status.",
    },
    FactoryTranslationKey {
        key: "import.export_format_colon",
        english_text: "Export Format:",
        translator_context: "Inspection label.",
    },
    FactoryTranslationKey {
        key: "import.source_screenshaver_colon",
        english_text: "Source Screenshaver:",
        translator_context: "Inspection label.",
    },
    FactoryTranslationKey {
        key: "import.source_db_schema_colon",
        english_text: "Source DB Schema:",
        translator_context: "Inspection label.",
    },
    FactoryTranslationKey {
        key: "import.inspection_read_only",
        english_text: "Inspection is read-only. No changes have been made to Screenshaver.",
        translator_context: "Safety note.",
    },
    FactoryTranslationKey {
        key: "import.browse",
        english_text: "Browse...",
        translator_context: "Import wizard archive browser button.",
    },

    FactoryTranslationKey {
        key: "import.archive_inspection_status",
        english_text: "Archive Inspection: {status}",
        translator_context: "Import inspection heading with localized status.",
    },

    FactoryTranslationKey {
        key: "import.passed",
        english_text: "PASSED",
        translator_context: "Import archive inspection overall success status.",
    },

    FactoryTranslationKey {
        key: "import.failed_status",
        english_text: "FAILED",
        translator_context: "Import archive inspection overall failure status.",
    },

    FactoryTranslationKey {
        key: "import.export_focus_colon",
        english_text: "Export Focus:",
        translator_context: "Import inspection summary label.",
    },

    FactoryTranslationKey {
        key: "import.stage.select_contents",
        english_text: "Select Import Contents",
        translator_context: "Import wizard stage label.",
    },

    FactoryTranslationKey {
        key: "import.package_objects_selected",
        english_text: "{count} package objects selected automatically",
        translator_context: "Import package selection summary.",
    },

    FactoryTranslationKey {
        key: "import.policies",
        english_text: "Policies",
        translator_context: "Import content category label.",
    },

    FactoryTranslationKey {
        key: "import.policy_requires_shader",
        english_text: "[{target}] — requires shader package ID {id}",
        translator_context: "Import policy dependency detail.",
    },

    FactoryTranslationKey {
        key: "import.shaders",
        english_text: "Shaders",
        translator_context: "Import content category label.",
    },

    FactoryTranslationKey {
        key: "import.package_id",
        english_text: "package ID {id}",
        translator_context: "Import package object identifier label.",
    },

    FactoryTranslationKey {
        key: "import.member_count",
        english_text: "{count} members",
        translator_context: "Import playlist member count.",
    },

    FactoryTranslationKey {
        key: "import.shaders_colon",
        english_text: "Shaders:",
        translator_context: "Import review summary label.",
    },

    FactoryTranslationKey {
        key: "import.policies_colon",
        english_text: "Policies:",
        translator_context: "Import review summary label.",
    },

    FactoryTranslationKey {
        key: "import.playlists_colon",
        english_text: "Playlists:",
        translator_context: "Import review summary label.",
    },

    FactoryTranslationKey {
        key: "import.back",
        english_text: "< Back",
        translator_context: "Import wizard Back button.",
    },

    FactoryTranslationKey {
        key: "import.next",
        english_text: "Next >",
        translator_context: "Import wizard Next button.",
    },

    FactoryTranslationKey {
        key: "import.byte_count",
        english_text: "{count} bytes",
        translator_context: "Import inspection byte count.",
    },

    FactoryTranslationKey {
        key: "import.zip_summary",
        english_text: "{entries} entries; {bytes} expanded bytes",
        translator_context: "Import ZIP inspection size summary.",
    },

    FactoryTranslationKey {
        key: "import.object_type.shader",
        english_text: "Shader",
        translator_context: "User-visible Import object type.",
    },

    FactoryTranslationKey {
        key: "import.object_type.policy",
        english_text: "Policy",
        translator_context: "User-visible Import object type.",
    },

    FactoryTranslationKey {
        key: "import.object_type.playlist",
        english_text: "Playlist",
        translator_context: "User-visible Import object type.",
    },

    FactoryTranslationKey {
        key: "import.object_type.receiving_installation",
        english_text: "Receiving installation",
        translator_context: "User-visible Import conflict object type.",
    },

    FactoryTranslationKey {
        key: "import.conflict.new",
        english_text: "NEW",
        translator_context: "Conflict status.",
    },
    FactoryTranslationKey {
        key: "import.conflict.duplicate",
        english_text: "DUPLICATE",
        translator_context: "Conflict status.",
    },
    FactoryTranslationKey {
        key: "import.conflict.conflict",
        english_text: "CONFLICT",
        translator_context: "Conflict status.",
    },
    FactoryTranslationKey {
        key: "import.conflict_help",
        english_text: "Import is additive and non-destructive. Genuine name conflicts are resolved automatically by renaming the imported object; existing recipient objects are never modified or discarded.",
        translator_context: "Conflict help.",
    },
    FactoryTranslationKey {
        key: "import.conflict_not_run",
        english_text: "Conflict discovery has not been run.",
        translator_context: "Conflict status.",
    },
    FactoryTranslationKey {
        key: "import.conflict_counts",
        english_text: "{new} new, {duplicates} duplicates, {conflicts} conflicts",
        translator_context: "Conflict counts.",
    },
    FactoryTranslationKey {
        key: "import.automatic_rename",
        english_text: "Automatic resolution: Rename → {name}",
        translator_context: "Conflict resolution; name is user data.",
    },
    FactoryTranslationKey {
        key: "import.rename_blocked",
        english_text: "Automatic rename could not be generated; Import is blocked.",
        translator_context: "Conflict error.",
    },
    FactoryTranslationKey {
        key: "import.proposed_dependency_plan",
        english_text: "Proposed Dependency Plan",
        translator_context: "Import heading.",
    },
    FactoryTranslationKey {
        key: "import.dependencies_resolved",
        english_text: "All package objects and dependencies have deterministic destinations.",
        translator_context: "Import status.",
    },
    FactoryTranslationKey {
        key: "import.conflict_read_only",
        english_text: "This report is read-only. No database rows or shader files have been changed.",
        translator_context: "Safety note.",
    },
    FactoryTranslationKey {
        key: "import.keep_existing",
        english_text: "Keep Existing {type} ID {id}",
        translator_context: "Proposed destination.",
    },
    FactoryTranslationKey {
        key: "import.import_new",
        english_text: "Import new {type}",
        translator_context: "Proposed destination.",
    },
    FactoryTranslationKey {
        key: "import.unresolved_conflict",
        english_text: "Unresolved conflict",
        translator_context: "Proposed destination.",
    },
    FactoryTranslationKey {
        key: "import.review_ready",
        english_text: "Screenshaver is ready to apply the validated, dependency-resolved package to this installation.",
        translator_context: "Review text.",
    },
    FactoryTranslationKey {
        key: "import.no_validated_package",
        english_text: "No validated package is available.",
        translator_context: "Review error.",
    },
    FactoryTranslationKey {
        key: "import.conflict_unavailable",
        english_text: "Conflict discovery is unavailable.",
        translator_context: "Review error.",
    },
    FactoryTranslationKey {
        key: "import.before_import",
        english_text: "Before Import",
        translator_context: "Review heading.",
    },
    FactoryTranslationKey {
        key: "import.backup_before_changes",
        english_text: "Screenshaver will create and verify a permanent timestamped backup of screenshaver.db before making persistent changes.",
        translator_context: "Safety text.",
    },
    FactoryTranslationKey {
        key: "import.behavior",
        english_text: "Import behavior",
        translator_context: "Review heading.",
    },
    FactoryTranslationKey {
        key: "import.behavior_detail",
        english_text: "New and automatically renamed shader files will be installed in the managed shader folder, policies will be restored with their exported rendering settings, and playlists will be reconstructed in canonical order. Existing recipient objects are never modified. Truly identical duplicate objects are reused by imported dependencies.",
        translator_context: "Import behavior.",
    },
    FactoryTranslationKey {
        key: "import.toml_unchanged",
        english_text: "screenshaver.toml will not be changed.",
        translator_context: "Safety text.",
    },
    FactoryTranslationKey {
        key: "import.no_result",
        english_text: "No Import result is available.",
        translator_context: "Results status.",
    },
    FactoryTranslationKey {
        key: "import.completed",
        english_text: "Import completed successfully.",
        translator_context: "Results status.",
    },
    FactoryTranslationKey {
        key: "import.failed",
        english_text: "Import failed.",
        translator_context: "Results status.",
    },
    FactoryTranslationKey {
        key: "import.playlist_memberships_colon",
        english_text: "Playlist memberships:",
        translator_context: "Review label.",
    },
    FactoryTranslationKey {
        key: "import.shaders_created_colon",
        english_text: "Shaders created:",
        translator_context: "Results label.",
    },
    FactoryTranslationKey {
        key: "import.policies_created_colon",
        english_text: "Policies created:",
        translator_context: "Results label.",
    },
    FactoryTranslationKey {
        key: "import.playlists_created_colon",
        english_text: "Playlists created:",
        translator_context: "Results label.",
    },
    FactoryTranslationKey {
        key: "import.memberships_created_colon",
        english_text: "Memberships created:",
        translator_context: "Results label.",
    },
    FactoryTranslationKey {
        key: "import.preimport_backup",
        english_text: "Pre-Import database backup:",
        translator_context: "Results label.",
    },
    FactoryTranslationKey {
        key: "import.close",
        english_text: "Close",
        translator_context: "Wizard button.",
    },
    FactoryTranslationKey {
        key: "import.action",
        english_text: "Import",
        translator_context: "Wizard button.",
    },
    FactoryTranslationKey {
        key: "import.diag.shader_identical_same_name",
        english_text: "Identical shader content is already installed under the same filename.",
        translator_context: "Conflict detail.",
    },
    FactoryTranslationKey {
        key: "import.diag.shader_identical_other_name",
        english_text: "Identical shader content is already installed as '{name}'; the existing physical shader will be kept.",
        translator_context: "Conflict detail; name verbatim.",
    },
    FactoryTranslationKey {
        key: "import.diag.shader_name_content_conflict",
        english_text: "The filename already exists in the managed shader inventory, but its content differs from the imported shader.",
        translator_context: "Conflict detail.",
    },
    FactoryTranslationKey {
        key: "import.diag.shader_new",
        english_text: "No installed shader has this content or managed filename.",
        translator_context: "Conflict detail.",
    },
    FactoryTranslationKey {
        key: "import.diag.policy_new",
        english_text: "No {target} policy with this Policy Name exists.",
        translator_context: "Conflict detail; target internal token.",
    },
    FactoryTranslationKey {
        key: "import.diag.policy_duplicate",
        english_text: "An existing policy has the same target, shader content, and rendering configuration.",
        translator_context: "Conflict detail.",
    },
    FactoryTranslationKey {
        key: "import.diag.policy_conflict",
        english_text: "The Policy Name already exists for this target, but its shader or rendering configuration differs.",
        translator_context: "Conflict detail.",
    },
    FactoryTranslationKey {
        key: "import.diag.policy_multiple_match",
        english_text: "More than one receiving policy unexpectedly matches this Policy Name and target.",
        translator_context: "Conflict detail.",
    },
    FactoryTranslationKey {
        key: "import.diag.playlist_new",
        english_text: "No receiving playlist has this name.",
        translator_context: "Conflict detail.",
    },
    FactoryTranslationKey {
        key: "import.diag.playlist_duplicate",
        english_text: "An existing playlist has the same description and resolved policy membership in the same canonical order.",
        translator_context: "Conflict detail.",
    },
    FactoryTranslationKey {
        key: "import.diag.playlist_conflict",
        english_text: "The playlist name already exists, but its description or resolved membership differs.",
        translator_context: "Conflict detail.",
    },
    FactoryTranslationKey {
        key: "import.check.archive_file",
        english_text: "Archive file",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.archive_size",
        english_text: "Archive size",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.zip_container",
        english_text: "ZIP container",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.zip_entry_count",
        english_text: "ZIP entry count",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.zip_entry_access",
        english_text: "ZIP entry access",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.resource_limits",
        english_text: "Archive resource limits",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.member_read",
        english_text: "Archive member read",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.unique_names",
        english_text: "Unique archive names",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.archive_paths",
        english_text: "Archive paths",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.entry_types",
        english_text: "Archive entry types",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.manifest",
        english_text: "Manifest",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.export_schema",
        english_text: "Export schema",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.format_identifier",
        english_text: "Format identifier",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.shader_metadata_structure",
        english_text: "Shader metadata structure",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.shader_archive_paths",
        english_text: "Shader archive paths",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.package_structure",
        english_text: "Package structure",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.missing_content",
        english_text: "Missing archive content",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.unexpected_content",
        english_text: "Unexpected archive content",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.manifest_counts",
        english_text: "Manifest counts",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.validated_package",
        english_text: "Validated package",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.relationships",
        english_text: "Package relationships",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.shader_payloads",
        english_text: "Shader payloads",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.shader_integrity",
        english_text: "Shader integrity",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.shader_encoding",
        english_text: "Shader source encoding",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.shader_payload_inspection",
        english_text: "Shader payload inspection",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.package_sha256",
        english_text: "Package SHA-256",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.diag.not_regular_file",
        english_text: "Selected path is not a regular file.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.diag.resource_limit",
        english_text: "Archive expansion or individual entry exceeds inspection limits.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.diag.no_duplicate_names",
        english_text: "No duplicate ZIP member names detected.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.diag.safe_paths",
        english_text: "No absolute, traversal, NUL, or backslash paths detected.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.diag.safe_entry_types",
        english_text: "No symlink or special-file entries detected.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.diag.manifest_missing",
        english_text: "Required manifest.json is missing.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.diag.counts_match",
        english_text: "Policy, shader, and playlist counts match metadata.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.diag.counts_mismatch",
        english_text: "Manifest counts do not match parsed metadata.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.diag.integrity_record_missing",
        english_text: "Manifest integrity record is missing.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.diag.sha_verified",
        english_text: "SHA-256 verified.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.diag.sha_mismatch",
        english_text: "SHA-256 mismatch or malformed hash.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.diag.relationships_valid",
        english_text: "Policy→shader and playlist→policy references are structurally valid.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.diag.all_shader_hashes_verified",
        english_text: "Every shader SHA-256 value verified.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.diag.all_shader_utf8",
        english_text: "Every shader payload is valid UTF-8 text.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.diag.package_hash_malformed",
        english_text: "Manifest package hash is malformed.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.diag.package_fingerprint_verified",
        english_text: "Canonical package fingerprint verified.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.diag.package_fingerprint_mismatch",
        english_text: "Canonical package fingerprint does not match manifest.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.diag.access_archive",
        english_text: "Unable to access archive: {error}",
        translator_context: "Inspection detail; error verbatim.",
    },
    FactoryTranslationKey {
        key: "import.diag.open_archive",
        english_text: "Unable to open archive: {error}",
        translator_context: "Inspection detail; error verbatim.",
    },
    FactoryTranslationKey {
        key: "import.diag.invalid_zip",
        english_text: "Invalid ZIP archive: {error}",
        translator_context: "Inspection detail; error verbatim.",
    },
    FactoryTranslationKey {
        key: "import.diag.zip_entry_error",
        english_text: "Entry {index}: {error}",
        translator_context: "Inspection detail; error verbatim.",
    },
    FactoryTranslationKey {
        key: "import.diag.member_error",
        english_text: "{name}: {error}",
        translator_context: "Inspection detail; name/error verbatim.",
    },
    FactoryTranslationKey {
        key: "import.diag.manifest_invalid",
        english_text: "manifest.json is invalid: {error}",
        translator_context: "Inspection detail; error verbatim.",
    },
    FactoryTranslationKey {
        key: "import.diag.format_supported",
        english_text: "Screenshaver Export Format {version} is supported.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.diag.shader_path_not_permitted",
        english_text: "'{path}' is not permitted by Export Schema.",
        translator_context: "Inspection detail; path verbatim.",
    },
    FactoryTranslationKey {
        key: "import.diag.shader_files_present",
        english_text: "{count} declared shader files are present.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.playlist_members",
        english_text: "Playlist members",
        translator_context: "Dataset display label.",
    },
    FactoryTranslationKey {
        key: "import.check.metadata_title",
        english_text: "{dataset} metadata",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.metadata_hash_title",
        english_text: "{dataset} metadata hash",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.structure_title",
        english_text: "{dataset} structure",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.required_file_missing",
        english_text: "Required '{file}' is missing.",
        translator_context: "Inspection detail; file is archive member name.",
    },
    FactoryTranslationKey {
        key: "import.check.manifest_integrity_missing",
        english_text: "Manifest integrity record is missing.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.check.sha256_verified",
        english_text: "SHA-256 verified.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.check.sha256_bad",
        english_text: "SHA-256 mismatch or malformed hash.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.check.rows_header_verified",
        english_text: "{rows} rows; schema header verified.",
        translator_context: "Inspection detail; rows is numeric.",
    },
    FactoryTranslationKey {
        key: "import.check.required_members_exact",
        english_text: "All required members are present and no unexpected files were found.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.review_count",
        english_text: "{new} import, {duplicates} identical already present",
        translator_context: "Review count summary.",
    },
    FactoryTranslationKey {
        key: "import.check.package_members",
        english_text: "Package members",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.package_relationships",
        english_text: "Package relationships",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.shader_source_encoding",
        english_text: "Shader source encoding",
        translator_context: "Inspection check title.",
    },
    FactoryTranslationKey {
        key: "import.check.no_duplicate_names",
        english_text: "No duplicate ZIP member names detected.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.check.paths_safe",
        english_text: "No absolute, traversal, NUL, or backslash paths detected.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.check.no_special_entries",
        english_text: "No symlink or special-file entries detected.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.check.manifest_missing",
        english_text: "Required manifest.json is missing.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.check.package_hash_verified",
        english_text: "Canonical package fingerprint verified.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.check.package_hash_mismatch",
        english_text: "Canonical package fingerprint does not match manifest.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.check.relationships_valid",
        english_text: "Policy→shader and playlist→policy references are structurally valid.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.check.all_shader_hashes_verified",
        english_text: "Every shader SHA-256 value verified.",
        translator_context: "Inspection detail.",
    },
    FactoryTranslationKey {
        key: "import.check.all_shader_utf8",
        english_text: "Every shader payload is valid UTF-8 text.",
        translator_context: "Inspection detail.",
    },

    FactoryTranslationKey {
        key: "import.dataset.playlists",
        english_text: "Playlists",
        translator_context: "Import inspection dataset display name.",
    },
    FactoryTranslationKey {
        key: "import.dataset.playlist_memberships",
        english_text: "Playlist memberships",
        translator_context: "Import inspection dataset display name.",
    },


    FactoryTranslationKey {
        key: "import.contents_colon",
        english_text: "Contents:",
        translator_context: "Import wizard package summary label.",
    },
    FactoryTranslationKey {
        key: "import.contents_counts",
        english_text: "{policies} policies, {shaders} shaders, {playlists} playlists, {memberships} memberships",
        translator_context: "Import wizard package contents summary. Parameters are numeric counts.",
    },
    FactoryTranslationKey {
        key: "import.automatic_resolution_rename",
        english_text: "Automatic resolution: Rename → {name}",
        translator_context: "Import conflict-resolution status. {name} is a generated destination name and must remain verbatim.",
    },
    FactoryTranslationKey {
        key: "import.unresolved_rename_dependency_counts",
        english_text: "{renames} conflict rename(s) could not be generated; {dependencies} dependency reference(s) remain unresolved.",
        translator_context: "Import dependency-plan warning. Parameters are numeric counts.",
    },
    FactoryTranslationKey {
        key: "import.blocked_counts",
        english_text: "Import is blocked: {conflicts} conflict(s), {dependencies} unresolved dependency reference(s).",
        translator_context: "Import review warning shown when execution is blocked. Parameters are numeric counts.",
    },
    FactoryTranslationKey {
        key: "import.review_blocked_explanation",
        english_text: "Review is available for inspection, but Import will remain disabled if any deterministic rename or dependency destination cannot be generated.",
        translator_context: "Import review explanation shown while Import remains disabled.",
    },


    FactoryTranslationKey {
        key: "import.diag.archive_bytes_exceed_limit",
        english_text: "{actual} bytes exceeds the {limit} byte inspection limit.",
        translator_context: "Import archive inspection failure. {actual} and {limit} are numeric byte counts.",
    },
    FactoryTranslationKey {
        key: "import.diag.archive_entries_exceed_limit",
        english_text: "{actual} entries exceeds the {limit} entry limit.",
        translator_context: "Import archive inspection failure. {actual} and {limit} are numeric ZIP entry counts.",
    },
    FactoryTranslationKey {
        key: "import.diag.manifest_schema_format_mismatch",
        english_text: "Manifest '{manifest}'; schema '{schema}'.",
        translator_context: "Import format-identifier mismatch detail. {manifest} and {schema} are machine format identifiers and must remain verbatim.",
    },


    FactoryTranslationKey {
        key: "import.diag.local_timestamp_failed",
        english_text: "Unable to determine local Import timestamp: {error}",
        translator_context: "Import runtime diagnostic. Named parameters are supplied package, database, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.diag.unique_import_name_failed",
        english_text: "Unable to generate a unique imported name for '{name}'.",
        translator_context: "Import runtime diagnostic. Named parameters are supplied package, database, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.diag.no_deterministic_rename",
        english_text: "{type} '{name}' has no deterministic imported rename.",
        translator_context: "Import runtime diagnostic. Named parameters are supplied package, database, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.diag.missing_package_shader",
        english_text: "Missing package shader.",
        translator_context: "Import runtime diagnostic. Named parameters are supplied package, database, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.diag.missing_package_policy",
        english_text: "Missing package policy.",
        translator_context: "Import runtime diagnostic. Named parameters are supplied package, database, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.diag.missing_package_playlist",
        english_text: "Missing package playlist.",
        translator_context: "Import runtime diagnostic. Named parameters are supplied package, database, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.diag.conflict_discovery_unavailable",
        english_text: "Conflict discovery unavailable",
        translator_context: "Import runtime diagnostic. Named parameters are supplied package, database, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.diag.conflict_database_open_failed",
        english_text: "Unable to open screenshaver.db for read-only conflict discovery: {error}",
        translator_context: "Import runtime diagnostic. Named parameters are supplied package, database, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.diag.shader_hash_prepare_failed",
        english_text: "Unable to prepare shader hash lookup: {error}",
        translator_context: "Import runtime diagnostic. Named parameters are supplied package, database, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.diag.shader_hash_query_failed",
        english_text: "Unable to query shader hash '{hash}': {error}",
        translator_context: "Import runtime diagnostic. Named parameters are supplied package, database, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.diag.shader_hash_decode_failed",
        english_text: "Unable to decode shader hash lookup: {error}",
        translator_context: "Import runtime diagnostic. Named parameters are supplied package, database, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.diag.shader_filename_check_failed",
        english_text: "Unable to check shader filename '{filename}': {error}",
        translator_context: "Import runtime diagnostic. Named parameters are supplied package, database, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.diag.policy_name_prepare_failed",
        english_text: "Unable to prepare Policy Name lookup: {error}",
        translator_context: "Import runtime diagnostic. Named parameters are supplied package, database, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.diag.policy_name_query_failed",
        english_text: "Unable to query Policy Name '{name}': {error}",
        translator_context: "Import runtime diagnostic. Named parameters are supplied package, database, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.diag.policy_name_decode_failed",
        english_text: "Unable to decode Policy Name lookup: {error}",
        translator_context: "Import runtime diagnostic. Named parameters are supplied package, database, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.diag.playlist_query_failed",
        english_text: "Unable to query playlist '{name}': {error}",
        translator_context: "Import runtime diagnostic. Named parameters are supplied package, database, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.diag.playlist_member_prepare_failed",
        english_text: "Unable to prepare playlist member lookup: {error}",
        translator_context: "Import runtime diagnostic. Named parameters are supplied package, database, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.diag.playlist_members_query_failed",
        english_text: "Unable to query playlist members: {error}",
        translator_context: "Import runtime diagnostic. Named parameters are supplied package, database, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.diag.playlist_members_decode_failed",
        english_text: "Unable to decode playlist members: {error}",
        translator_context: "Import runtime diagnostic. Named parameters are supplied package, database, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.diag.validated_policy_missing_field",
        english_text: "Validated policy '{policy}' lacks '{field}'.",
        translator_context: "Import runtime diagnostic. Named parameters are supplied package, database, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.diag.invalid_number_in_field",
        english_text: "Invalid number '{value}' in {field}.",
        translator_context: "Import runtime diagnostic. Named parameters are supplied package, database, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.diag.invalid_integer_in_field",
        english_text: "Invalid integer '{value}' in {field}.",
        translator_context: "Import runtime diagnostic. Named parameters are supplied package, database, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.diag.invalid_boolean_in_field",
        english_text: "Invalid boolean '{value}' in {field}.",
        translator_context: "Import runtime diagnostic. Named parameters are supplied package, database, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.diag.unsupported_policy_target",
        english_text: "Unsupported imported policy target '{target}'.",
        translator_context: "Import runtime diagnostic. Named parameters are supplied package, database, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.diag.receiving_defaults_texture_mode",
        english_text: "Receiving {target} defaults have unsupported texture mode '{mode}'.",
        translator_context: "Import runtime diagnostic. Named parameters are supplied package, database, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.diag.receiving_policy_texture_mode",
        english_text: "Receiving policy has unsupported texture mode '{mode}'.",
        translator_context: "Import runtime diagnostic. Named parameters are supplied package, database, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.diag.receiving_defaults_palette_mode",
        english_text: "Receiving {target} defaults have unsupported palette mode '{mode}'.",
        translator_context: "Import runtime diagnostic. Named parameters are supplied package, database, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.diag.receiving_policy_palette_mode",
        english_text: "Receiving policy has unsupported palette mode '{mode}'.",
        translator_context: "Import runtime diagnostic. Named parameters are supplied package, database, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.policy_with_id",
        english_text: "Policy {id}",
        translator_context: "Fallback display name for a missing referenced policy. {id} is the package policy ID.",
    },


    FactoryTranslationKey {
        key: "import.exec.archive_reinspection_failed",
        english_text: "The archive no longer passes inspection. No Import changes were made.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.validated_package_unavailable",
        english_text: "Validated package is unavailable.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.conflict_timestamp_unavailable",
        english_text: "The Import conflict timestamp is unavailable. No Import changes were made.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.destination_name_changed",
        english_text: "The receiving installation changed after Review: '{previous}' is no longer the deterministic destination name (now '{current}'). No Import changes were made.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.conflict_set_changed",
        english_text: "The receiving installation changed after Review and the conflict set is no longer the same. No Import changes were made.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.new_conflicts_discovered",
        english_text: "The receiving installation changed after Review and new conflicts were discovered. No Import changes were made.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.conflict_resolution_stale",
        english_text: "Import conflict resolution is incomplete or stale: {error} No Import changes were made.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.unresolved_conflicts",
        english_text: "Execution-time conflict discovery found {count} unresolved conflict(s):\\n\\n{details}\\n\\nNo Import changes were made.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.policy_unresolved_destination",
        english_text: "Policy '{name}' (package ID {id}) has an unresolved destination.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.policy_unresolved_shader",
        english_text: "Policy '{name}' (package ID {id}) requires unresolved shader package ID {shader_id}.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.playlist_unresolved_destination",
        english_text: "Playlist '{name}' (package ID {id}) has an unresolved destination.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.playlist_member_unresolved_policy",
        english_text: "Playlist '{playlist}' member {position} '{policy}' requires unresolved policy package ID {policy_id}.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.unresolved_dependencies",
        english_text: "Execution-time dependency validation found {count} unresolved dependency reference(s):\\n\\n{details}\\n\\nNo Import changes were made.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.failed_database_restored",
        english_text: "{error} The pre-Import database was restored. Newly installed shader files were removed where possible.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.failed_restore_also_failed",
        english_text: "{error} DATABASE RESTORE ALSO FAILED: {restore_error}. The verified backup remains at '{backup}'.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.backup_timestamp_failed",
        english_text: "Unable to determine pre-Import backup timestamp: {error}",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.backup_create_failed",
        english_text: "Unable to create pre-Import database backup '{path}': {error}",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.backup_open_verify_failed",
        english_text: "Unable to open pre-Import database backup for verification: {error}",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.backup_verify_failed",
        english_text: "Unable to verify pre-Import database backup: {error}",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.backup_integrity_failed",
        english_text: "Pre-Import database backup failed integrity verification: {result}",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.restore_copy_failed",
        english_text: "Unable to restore '{database}' from '{backup}': {error}",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.restored_database_open_failed",
        english_text: "Unable to open restored database: {error}",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.restored_database_verify_failed",
        english_text: "Unable to verify restored database: {error}",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.restored_database_integrity_result",
        english_text: "Restored database integrity_check returned '{result}'.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.shader_directory_create_failed",
        english_text: "Unable to create managed shader directory '{path}': {error}",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.archive_reopen_failed",
        english_text: "Unable to reopen Import archive: {error}",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.zip_reopen_failed",
        english_text: "Unable to reopen Import ZIP: {error}",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.shader_overwrite_refused",
        english_text: "Refusing to overwrite unexpected existing shader file '{path}'.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.shader_payload_read_failed",
        english_text: "Unable to read shader payload '{path}': {error}",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.shader_changed_after_inspection",
        english_text: "Shader '{filename}' changed after inspection; SHA-256 no longer matches.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.shader_install_failed",
        english_text: "Unable to install shader '{path}': {error}",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.shader_reconcile_failed",
        english_text: "Unable to reconcile imported shader files: {error}",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.shader_registration_failed",
        english_text: "Imported shader '{filename}' was not registered as expected: {error}",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.transaction_begin_failed",
        english_text: "Unable to begin Import database transaction: {error}",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.policy_no_destination_shader",
        english_text: "Policy '{name}' has no resolved destination shader.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.playlist_import_failed",
        english_text: "Unable to import playlist '{name}': {error}",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.playlist_id_no_mapping",
        english_text: "Playlist package ID {id} has no destination mapping.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.policy_id_no_membership_mapping",
        english_text: "Policy package ID {id} has no destination mapping for playlist membership.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.membership_restore_failed",
        english_text: "Unable to restore playlist membership at position {position}: {error}",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.transaction_commit_failed",
        english_text: "Unable to commit Import database transaction: {error}",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.success_detail",
        english_text: "The validated package was imported successfully. Genuine conflicts were preserved additively under deterministic imported names; existing recipient objects were not modified. Truly identical duplicates were reused, and imported dependencies were mapped to their destination identities. screenshaver.toml was not changed.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.imported_policy_missing_field",
        english_text: "Imported policy '{policy}' lacks '{field}'.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.invalid_policy_integer",
        english_text: "Invalid integer '{value}' in imported policy field '{field}'.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.invalid_policy_number",
        english_text: "Invalid number '{value}' in imported policy field '{field}'.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.invalid_policy_boolean",
        english_text: "Invalid boolean '{value}' in imported policy field '{field}'.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.unsupported_texture_mode",
        english_text: "Unsupported imported texture mode '{mode}'.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.unsupported_palette_mode",
        english_text: "Unsupported imported palette mode '{mode}'.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.unsupported_animation_speed_mode",
        english_text: "Unsupported imported animation speed mode '{mode}'.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.policy_import_failed",
        english_text: "Unable to import policy '{name}': {error}",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.imported_name_length_invalid",
        english_text: "Imported name must contain between 1 and 128 characters; found {length}.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.exec.imported_name_empty_key",
        english_text: "Imported name produced an empty comparison key.",
        translator_context: "Import execution, validation, or recovery message. Named parameters are supplied package, database, filesystem, or error values and must remain unchanged.",
    },


    FactoryTranslationKey {
        key: "import.validation.export_format_unsupported",
        english_text: "Screenshaver Export Format {version} is not supported by this installation.",
        translator_context: "Import package, schema, TSV, or shader validation message. Named parameters are stable identifiers, paths, package values, or external error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.validation.export_schema_load_failed",
        english_text: "Unable to load Export Schema {version}: {error}",
        translator_context: "Import package, schema, TSV, or shader validation message. Named parameters are stable identifiers, paths, package values, or external error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.validation.export_schema_version_mismatch",
        english_text: "Export Schema version does not match the archive.",
        translator_context: "Import package, schema, TSV, or shader validation message. Named parameters are stable identifiers, paths, package values, or external error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.validation.export_schema_integrity_unsupported",
        english_text: "Export Schema requests unsupported integrity behavior.",
        translator_context: "Import package, schema, TSV, or shader validation message. Named parameters are stable identifiers, paths, package values, or external error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.validation.export_schema_manifest_hashing",
        english_text: "Export Schema must exclude its manifest from package hashing.",
        translator_context: "Import package, schema, TSV, or shader validation message. Named parameters are stable identifiers, paths, package values, or external error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.validation.schema_metadata_undeclared",
        english_text: "Schema metadata file '{file}' is not declared in the archive.",
        translator_context: "Import package, schema, TSV, or shader validation message. Named parameters are stable identifiers, paths, package values, or external error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.validation.dataset_not_utf8",
        english_text: "'{file}' is not UTF-8: {error}",
        translator_context: "Import package, schema, TSV, or shader validation message. Named parameters are stable identifiers, paths, package values, or external error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.validation.dataset_empty",
        english_text: "'{file}' is empty.",
        translator_context: "Import package, schema, TSV, or shader validation message. Named parameters are stable identifiers, paths, package values, or external error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.validation.dataset_header_mismatch",
        english_text: "'{file}' header does not match Export Schema.",
        translator_context: "Import package, schema, TSV, or shader validation message. Named parameters are stable identifiers, paths, package values, or external error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.validation.dataset_row_error",
        english_text: "'{file}' row {row}: {error}",
        translator_context: "Import package, schema, TSV, or shader validation message. Named parameters are stable identifiers, paths, package values, or external error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.validation.dataset_column_count",
        english_text: "'{file}' row {row} has {actual} columns; {required} required.",
        translator_context: "Import package, schema, TSV, or shader validation message. Named parameters are stable identifiers, paths, package values, or external error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.validation.tsv_trailing_escape",
        english_text: "Trailing TSV escape.",
        translator_context: "Import package, schema, TSV, or shader validation message. Named parameters are stable identifiers, paths, package values, or external error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.validation.tsv_escape_unsupported",
        english_text: "Unsupported TSV escape '\\{escape}'.",
        translator_context: "Import package, schema, TSV, or shader validation message. Named parameters are stable identifiers, paths, package values, or external error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.validation.schema_dataset_missing_column",
        english_text: "Schema dataset '{file}' lacks column '{column}'.",
        translator_context: "Import package, schema, TSV, or shader validation message. Named parameters are stable identifiers, paths, package values, or external error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.validation.duplicate_id",
        english_text: "Duplicate {label} {id}.",
        translator_context: "Import package, schema, TSV, or shader validation message. Named parameters are stable identifiers, paths, package values, or external error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.validation.not_positive_integer",
        english_text: "{label} '{value}' is not a positive integer.",
        translator_context: "Import package, schema, TSV, or shader validation message. Named parameters are stable identifiers, paths, package values, or external error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.validation.must_be_positive",
        english_text: "{label} must be greater than zero.",
        translator_context: "Import package, schema, TSV, or shader validation message. Named parameters are stable identifiers, paths, package values, or external error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.validation.policy_missing_shader_id",
        english_text: "Policy references missing shader_export_id {id}.",
        translator_context: "Import package, schema, TSV, or shader validation message. Named parameters are stable identifiers, paths, package values, or external error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.validation.membership_unresolved_id",
        english_text: "Playlist membership contains an unresolved package ID.",
        translator_context: "Import package, schema, TSV, or shader validation message. Named parameters are stable identifiers, paths, package values, or external error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.validation.playlist_duplicate_policy",
        english_text: "Playlist {playlist} contains policy {policy} more than once.",
        translator_context: "Import package, schema, TSV, or shader validation message. Named parameters are stable identifiers, paths, package values, or external error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.validation.playlist_duplicate_position",
        english_text: "Playlist {playlist} contains duplicate position {position}.",
        translator_context: "Import package, schema, TSV, or shader validation message. Named parameters are stable identifiers, paths, package values, or external error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.validation.shader_declared_twice",
        english_text: "Shader '{path}' is declared more than once.",
        translator_context: "Import package, schema, TSV, or shader validation message. Named parameters are stable identifiers, paths, package values, or external error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.validation.shader_sha_malformed",
        english_text: "Shader '{path}' has malformed SHA-256.",
        translator_context: "Import package, schema, TSV, or shader validation message. Named parameters are stable identifiers, paths, package values, or external error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.validation.declared_shader_missing",
        english_text: "Declared shader '{path}' is missing.",
        translator_context: "Import package, schema, TSV, or shader validation message. Named parameters are stable identifiers, paths, package values, or external error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.validation.declared_shader_directory",
        english_text: "Declared shader '{path}' is a directory.",
        translator_context: "Import package, schema, TSV, or shader validation message. Named parameters are stable identifiers, paths, package values, or external error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.validation.shader_executable",
        english_text: "Shader '{path}' is marked executable.",
        translator_context: "Import package, schema, TSV, or shader validation message. Named parameters are stable identifiers, paths, package values, or external error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.validation.shader_sha_failed",
        english_text: "Shader '{path}' failed SHA-256 verification.",
        translator_context: "Import package, schema, TSV, or shader validation message. Named parameters are stable identifiers, paths, package values, or external error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "import.validation.shader_not_utf8",
        english_text: "Shader '{path}' is not valid UTF-8 text.",
        translator_context: "Import package, schema, TSV, or shader validation message. Named parameters are stable identifiers, paths, package values, or external error text and must remain unchanged.",
    },


    FactoryTranslationKey {
        key: "export.error.unable_to_load_playlists_for_export_selection",
        english_text: "Unable to load playlists for export selection: {value1}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_load_schema",
        english_text: "Unable to load Screenshaver Export Schema V1: {value1}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.schema_has_an_empty_format_identifier",
        english_text: "Screenshaver Export Schema V1 has an empty format identifier.",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.schema_has_an_invalid_format_version",
        english_text: "Screenshaver Export Schema V1 has an invalid format version.",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.schema_requests_an_unsupported_integrity_algorithm_or_canonicalization",
        english_text: "Screenshaver Export Schema V1 requests an unsupported integrity algorithm or canonicalization.",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.schema_must_exclude_its_manifest_from_the_package_hash",
        english_text: "Screenshaver Export Schema V1 must exclude its manifest from the package hash.",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.schema_dataset_is_not_declared_as_archive_metadata",
        english_text: "Screenshaver Export Schema V1 dataset '{value1}' is not declared as archive metadata.",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.missing_package_local_export_id_for_policy",
        english_text: "Missing package-local export ID for policy '{value1}'",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.missing_package_local_export_id_for_shader_referenced_by_policy",
        english_text: "Missing package-local export ID for shader '{value1}' referenced by policy '{value2}'",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.missing_package_local_export_id_for_playlist",
        english_text: "Missing package-local export ID for playlist '{value1}'",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_load_members_for_playlist_while_exporting",
        english_text: "Unable to load members for playlist {value1} while exporting: {value2}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.missing_package_local_export_id_for_policy_in_playlist",
        english_text: "Missing package-local export ID for policy {value1} in playlist '{value2}'",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_read_shader_at",
        english_text: "Unable to read shader '{value1}' at '{value2}': {value3}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.missing_package_local_export_id_for_shader",
        english_text: "Missing package-local export ID for shader '{value1}'",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_create_in_export_archive",
        english_text: "Unable to create '{value1}' in export archive: {value2}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_write_to_export_archive",
        english_text: "Unable to write '{value1}' to export archive: {value2}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.the_export_destination_is_not_valid",
        english_text: "The export destination is not valid.",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.the_export_destination_folder_is_not_valid",
        english_text: "The export destination folder is not valid.",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.export_destination_folder_does_not_exist",
        english_text: "Export destination folder does not exist: {value1}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.the_effective_policy_snapshot_is_incomplete_return_to_selection_and_try_again",
        english_text: "The effective policy snapshot is incomplete. Return to selection and try again.",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_read_shader_while_calculating_package_integrity",
        english_text: "Unable to read shader '{value1}' while calculating package integrity: {value2}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_serialize_export_manifest",
        english_text: "Unable to serialize export manifest: {value1}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_remove_stale_temporary_export",
        english_text: "Unable to remove stale temporary export '{value1}': {value2}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_create_temporary_export_archive",
        english_text: "Unable to create temporary export archive '{value1}': {value2}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_add_database_snapshot_to_backup_archive",
        english_text: "Unable to add database snapshot to backup archive: {value1}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_write_database_snapshot_to_backup_archive",
        english_text: "Unable to write database snapshot to backup archive: {value1}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_add_managed_shader_to_backup_archive",
        english_text: "Unable to add managed shader '{value1}' to backup archive: {value2}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_write_managed_shader_to_backup_archive",
        english_text: "Unable to write managed shader '{value1}' to backup archive: {value2}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_add_shader_to_export_archive",
        english_text: "Unable to add shader '{value1}' to export archive: {value2}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_open_shader",
        english_text: "Unable to open shader '{value1}': {value2}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_read_shader",
        english_text: "Unable to read shader '{value1}': {value2}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_write_shader_to_export_archive",
        english_text: "Unable to write shader '{value1}' to export archive: {value2}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_finalize_export_archive",
        english_text: "Unable to finalize export archive: {value1}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_move_completed_export_archive_to",
        english_text: "Unable to move completed export archive to '{value1}': {value2}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_enumerate_managed_shader_directory",
        english_text: "Unable to enumerate managed shader directory '{value1}': {value2}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_read_managed_shader_directory_entry",
        english_text: "Unable to read managed shader directory entry: {value1}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_inspect_managed_shader_entry",
        english_text: "Unable to inspect managed shader entry '{value1}': {value2}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_read_managed_shader_for_full_backup",
        english_text: "Unable to read managed shader '{value1}' for full backup: {value2}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_remove_stale_database_snapshot",
        english_text: "Unable to remove stale database snapshot '{value1}': {value2}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_open_database_for_backup_snapshot",
        english_text: "Unable to open database for backup snapshot: {value1}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_create_consistent_database_snapshot",
        english_text: "Unable to create consistent database snapshot: {value1}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_open_database_snapshot_for_verification",
        english_text: "Unable to open database snapshot for verification: {value1}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_verify_database_snapshot",
        english_text: "Unable to verify database snapshot: {value1}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.database_snapshot_failed_integrity_verification",
        english_text: "Database snapshot failed integrity verification: {value1}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_read_verified_database_snapshot",
        english_text: "Unable to read verified database snapshot '{value1}': {value2}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_create_backup_directory",
        english_text: "Unable to create backup directory '{value1}': {value2}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_prepare_full_backup_selection",
        english_text: "Unable to prepare full backup selection: {value1}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_resolve_full_backup_policies",
        english_text: "Unable to resolve full backup policies: {value1}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_determine_backup_filename_timestamp",
        english_text: "Unable to determine backup filename timestamp.",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_prepare_effective_export_policy_query",
        english_text: "Unable to prepare effective export policy query: {value1}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_read_selected_policy_id_while_resolving_export_data",
        english_text: "Unable to read selected policy ID {value1} while resolving export data: {value2}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.policy_has_unsupported_target",
        english_text: "Policy '{value1}' has unsupported target '{value2}'",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.one_or_more_selected_policies_disappeared_while_export_data_was_being_resolved",
        english_text: "One or more selected policies disappeared while export data was being resolved",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.policy_has_a_specific_texture_without_a_texture_family",
        english_text: "Policy '{value1}' has a specific texture without a texture family",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.policy_has_a_specific_texture_without_a_primitive_count",
        english_text: "Policy '{value1}' has a specific texture without a primitive count",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.policy_has_unsupported_texture_mode",
        english_text: "Policy '{value1}' has unsupported texture mode '{value2}'",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.defaults_specify_a_specific_texture_without_a_texture_family_while_resolving_policy",
        english_text: "{value1} defaults specify a specific texture without a texture family while resolving policy '{value2}'",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.defaults_contain_unsupported_texture_mode_while_resolving_policy",
        english_text: "{value1} defaults contain unsupported texture mode '{value2}' while resolving policy '{value3}'",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.policy_has_a_specific_palette_without_a_palette_color",
        english_text: "Policy '{value1}' has a specific palette without a palette color",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.policy_has_unsupported_palette_mode",
        english_text: "Policy '{value1}' has unsupported palette mode '{value2}'",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.defaults_specify_a_specific_palette_without_a_palette_color_while_resolving_policy",
        english_text: "{value1} defaults specify a specific palette without a palette color while resolving policy '{value2}'",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.defaults_contain_unsupported_palette_mode_while_resolving_policy",
        english_text: "{value1} defaults contain unsupported palette mode '{value2}' while resolving policy '{value3}'",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.policy_has_invalid_boolean_value_for",
        english_text: "Policy '{value1}' has invalid boolean value {value2} for {value3}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.assigned_policy_retained_unresolved_target_texture_inheritance",
        english_text: "Assigned policy '{value1}' retained unresolved target texture inheritance",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.assigned_policy_retained_unresolved_target_palette_inheritance",
        english_text: "Assigned policy '{value1}' retained unresolved target palette inheritance",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.assigned_policy_retained_unresolved_target_animation_speed_inheritance",
        english_text: "Assigned policy '{value1}' retained unresolved target animation-speed inheritance",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.policy_resolved_to_an_invalid_specific_texture",
        english_text: "Policy '{value1}' resolved to an invalid specific texture",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.assigned_policy_resolved_to_random_texture_without_an_explicit_primitive_count",
        english_text: "Assigned policy '{value1}' resolved to random texture without an explicit primitive count",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.policy_resolved_to_an_invalid_random_texture_primitive_count",
        english_text: "Policy '{value1}' resolved to an invalid random-texture primitive count",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.policy_resolved_to_one_or_more_invalid_numeric_export_values",
        english_text: "Policy '{value1}' resolved to one or more invalid numeric export values",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.policy_resolved_to_an_invalid_animation_speed",
        english_text: "Policy '{value1}' resolved to an invalid animation speed",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_prepare_export_policy_selection_query",
        english_text: "Unable to prepare export policy selection query: {value1}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_query_policies_for_export_selection",
        english_text: "Unable to query policies for export selection: {value1}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.error.unable_to_decode_export_policy_selection_row",
        english_text: "Unable to decode export policy selection row: {value1}",
        translator_context: "Export workflow user-facing error/status text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "export.review_instruction",
        english_text: "Review the selected export focus, included policies, shaders and playlists, and destination before starting Export.",
        translator_context: "Export wizard Review page instruction shown before the user starts the export.",
    },
    FactoryTranslationKey {
        key: "edit.edit_shader_requires_a_shader_file_not_a_directory",
        english_text: "--edit-shader requires a shader file, not a directory: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.bulk_edit_complete_policies_updated",
        english_text: "Bulk Edit complete: {value1} policies updated.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.bulk_edit_complete_policies_updated_policy_target_was_preserved_for_protect",
        english_text: "Bulk Edit complete: {value1} policies updated. Policy Target was preserved for {value2} protected default {value3}.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.bulk_edit_contains_no_changed_settings",
        english_text: "Bulk Edit contains no changed settings.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.bulk_edit_could_not_suspend_the_active_shader_because_its_database_id_could",
        english_text: "Bulk Edit could not suspend the active shader because its database ID could not be found.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.bulk_edit_could_not_suspend_the_active_shader",
        english_text: "Bulk Edit could not suspend the active shader: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.bulk_edit_ended_but_the_previous_shader_could_not_be_reloaded",
        english_text: "Bulk Edit ended, but the previous shader could not be reloaded: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.bulk_edit_ended_the_previously_loaded_shader_is_no_longer_available",
        english_text: "Bulk Edit ended; the previously loaded shader is no longer available.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.bulk_policies_were_saved_but_configuration_reload_failed",
        english_text: "Bulk policies were saved, but configuration reload failed.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.bulk_policy_creation_canceled",
        english_text: "Bulk policy creation canceled.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.bulk_policy_creation_complete_created_already_existed",
        english_text: "Bulk policy creation complete: {value1} created, {value2} already existed.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.bulk_policy_creation_failed",
        english_text: "Bulk policy creation failed: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.bulk_policy_save_aborted",
        english_text: "Bulk policy save aborted: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.configuration_save_failed",
        english_text: "Configuration save failed.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.configuration_saved",
        english_text: "Configuration saved.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.gl_shader_files",
        english_text: "GL shader files",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.loaded_and_rendering",
        english_text: "Loaded and rendering",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.loaded_existing_screensaver_policy_for_this_shader",
        english_text: "Loaded existing Screensaver policy for this shader.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.loaded_existing_unassigned_policy_for_this_shader",
        english_text: "Loaded existing Unassigned policy for this shader.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.loaded_existing_wallpaper_policy_for_this_shader",
        english_text: "Loaded existing Wallpaper policy for this shader.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.loaded_existing_policy_for_this_shader",
        english_text: "Loaded existing {value1} policy for this shader.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.loaded_shader_using_resolved_defaults_select_a_policy_target_to_create_a_po",
        english_text: "Loaded shader using resolved defaults. Select a policy target to create a policy.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.loaded_shader_with_its_existing_screensaver_policy",
        english_text: "Loaded shader with its existing Screensaver policy.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.loaded_shader_with_its_existing_unassigned_policy",
        english_text: "Loaded shader with its existing Unassigned policy.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.loaded_shader_with_its_existing_wallpaper_policy",
        english_text: "Loaded shader with its existing Wallpaper policy.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.new_unassigned_policy_is_ready_to_save",
        english_text: "New Unassigned policy is ready to save.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.no_screensaver_policy_exists_loaded_screensaver_defaults",
        english_text: "No Screensaver policy exists. Loaded Screensaver defaults.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.no_unassigned_policy_exists_loaded_defaults_for_a_new_unassigned_policy",
        english_text: "No Unassigned policy exists. Loaded defaults for a new Unassigned policy.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.no_wallpaper_policy_exists_loaded_wallpaper_defaults",
        english_text: "No Wallpaper policy exists. Loaded Wallpaper defaults.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.no_existing_shader_policy_found_select_a_policy_target_to_create_one",
        english_text: "No existing shader policy found. Select a policy target to create one.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.no_policies_changed_policy_target_cannot_be_changed_for_protected_default",
        english_text: "No policies changed. Policy Target cannot be changed for {value1} protected default {value2}.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.no_policy_target_was_selected_for_external_shader",
        english_text: "No policy target was selected for external shader {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.no_shader_path_was_supplied_for_editing",
        english_text: "No shader path was supplied for editing",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.no_usable_shaders_were_selected_for_policy_creation",
        english_text: "No usable shaders were selected for policy creation.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.no_policy_exists_loaded_defaults",
        english_text: "No {value1} policy exists. Loaded {value2} defaults.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.not_required",
        english_text: "Not required",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.playlist_display_mode_requires_a_playlist_selection",
        english_text: "Playlist display mode requires a playlist selection.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.playlist_display_mode_requires_a_positive_interval",
        english_text: "Playlist display mode requires a positive interval.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.policies_were_created_but_configuration_reload_failed",
        english_text: "Policies were created, but configuration reload failed.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.policy_has_unsupported_policy_target",
        english_text: "Policy '{value1}' has unsupported policy_target '{value2}'",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.policy_cannot_be_opened_because_its_shader_is_not_renderable",
        english_text: "Policy cannot be opened because its shader is not renderable: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.policy_cloned_as",
        english_text: "Policy cloned as '{value1}'.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.policy_paths_could_not_be_updated_after_moving_the_shader_rollback_also_fai",
        english_text: "Policy paths could not be updated after moving the shader: {value1}. Rollback also failed: {value2}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.policy_renamed_to",
        english_text: "Policy renamed to '{value1}'.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.policy_saved_for",
        english_text: "Policy saved for {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.policy_saved_but_audio_motion_could_not_be_saved",
        english_text: "Policy saved, but Audio Motion could not be saved: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.policy_shader_file_is_unavailable",
        english_text: "Policy shader file is unavailable: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.policy_was_cloned_but_configuration_reload_failed",
        english_text: "Policy was cloned, but configuration reload failed: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.policy_was_renamed_but_configuration_reload_failed",
        english_text: "Policy was renamed, but configuration reload failed: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.recent_files_were_cleared_for_this_session_but_the_history_file_could_not_b",
        english_text: "Recent files were cleared for this session, but the history file could not be updated: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.recent_shader_file_no_longer_exists",
        english_text: "Recent shader file no longer exists: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.recent_shader_file_history_cleared",
        english_text: "Recent shader-file history cleared.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.refreshed_shader_from_disk",
        english_text: "Refreshed shader from disk: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.sdl_initialization_failed",
        english_text: "SDL initialization failed: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.sdl_video_initialization_failed",
        english_text: "SDL video initialization failed: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.screensaver_target_enforced_by_shader_location_new_screensaver_policy_is_re",
        english_text: "Screensaver target enforced by shader location. New Screensaver policy is ready to save.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.control_center",
        english_text: "Screenshaver GLSL Effects Manager",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.export_archive",
        english_text: "Screenshaver Export Archive",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.shader_has_file_status",
        english_text: "Shader '{value1}' has file_status '{value2}'",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.shader_has_invalid_channel_usage_mask",
        english_text: "Shader '{value1}' has invalid channel-usage mask {value2}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.shader_has_validation_status_expected",
        english_text: "Shader '{value1}' has validation_status '{value2}'; expected 'valid'",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.shader_is_not_registered_in_the_database",
        english_text: "Shader '{value1}' is not registered in the Screenshaver database",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.shader_is_rejected",
        english_text: "Shader '{value1}' is rejected: {value2}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.shader_already_exists_in",
        english_text: "Shader already exists in {value1}.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.shader_file_is_unavailable",
        english_text: "Shader file is unavailable: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.shader_file_no_longer_exists",
        english_text: "Shader file no longer exists: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.shader_filename_is_not_valid_utf_8",
        english_text: "Shader filename is not valid UTF-8: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.shader_loaded_but_recent_file_history_could_not_be_saved",
        english_text: "Shader loaded, but recent-file history could not be saved: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.shader_loading_canceled",
        english_text: "Shader loading canceled.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.shader_move_was_rolled_back_because_policy_paths_could_not_be_updated",
        english_text: "Shader move was rolled back because policy paths could not be updated: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.shader_moved_to",
        english_text: "Shader moved to {value1}.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.shader_moved_to_policy_target_updated_to",
        english_text: "Shader moved to {value1}. Policy target updated to {value2}.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.shader_moved_configuration_reload_failed",
        english_text: "Shader moved; configuration reload failed.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.shader_path_has_no_valid_filename",
        english_text: "Shader path has no valid filename: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.shader_was_not_deleted_because_its_associated_policy_could_not_be_deleted",
        english_text: "Shader was not deleted because its associated policy could not be deleted: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.single_display_mode_requires_a_shader_policy_selection",
        english_text: "Single display mode requires a shader policy selection.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.the_selected_policy_target_is_unavailable_in_the_current_editing_session",
        english_text: "The selected policy target is unavailable in the current editing session.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.the_selected_shader_could_not_be_loaded_for_editing",
        english_text: "The selected shader could not be loaded for editing",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.this_shader_cannot_use_a_screensaver_policy_in_the_current_editing_session",
        english_text: "This shader cannot use a Screensaver policy in the current editing session.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.this_shader_cannot_use_a_wallpaper_policy_in_the_current_editing_session",
        english_text: "This shader cannot use a Wallpaper policy in the current editing session.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.this_shader_cannot_use_an_unassigned_policy_in_the_current_editing_session",
        english_text: "This shader cannot use an Unassigned policy in the current editing session.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.unable_to_clone_policy",
        english_text: "Unable to clone policy: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.unable_to_create_control_center_state_folder",
        english_text: "Unable to create Effects Manager state folder {value1}: {value2}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.unable_to_create_opengl_context",
        english_text: "Unable to create OpenGL context: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.unable_to_create_sdl_event_pump",
        english_text: "Unable to create SDL event pump: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.unable_to_create_destination_directory",
        english_text: "Unable to create destination directory {value1} ({value2})",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.unable_to_create_edit_shader_opengl_context",
        english_text: "Unable to create edit-shader OpenGL context: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.unable_to_create_edit_shader_sdl_event_pump",
        english_text: "Unable to create edit-shader SDL event pump: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.unable_to_create_edit_shader_window",
        english_text: "Unable to create edit-shader window: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.unable_to_decode_policy_list_database_row",
        english_text: "Unable to decode Policy List database row: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.unable_to_delete_policy",
        english_text: "Unable to delete policy: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.unable_to_load_shader",
        english_text: "Unable to load shader: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.unable_to_move_shader_from_to",
        english_text: "Unable to move shader from {value1} to {value2} ({value3})",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.unable_to_open_database_while_reading_shader_metadata_for",
        english_text: "Unable to open database while reading shader metadata for '{value1}': {value2}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.unable_to_prepare_policy_list_database_query",
        english_text: "Unable to prepare Policy List database query: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.unable_to_prepare_policy_clone",
        english_text: "Unable to prepare policy clone: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.unable_to_query_policy_list_rows_from_database",
        english_text: "Unable to query Policy List rows from database: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.unable_to_query_shader_id_for",
        english_text: "Unable to query shader ID for '{value1}': {value2}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.unable_to_read_database_metadata_for",
        english_text: "Unable to read database metadata for '{value1}': {value2}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.unable_to_refresh_shader",
        english_text: "Unable to refresh shader: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.unable_to_rename_policy",
        english_text: "Unable to rename policy: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.unable_to_resolve_shader_id",
        english_text: "Unable to resolve shader_id {value1}: {value2}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.unable_to_restore_control_center_fullscreen_state",
        english_text: "Unable to restore Screenshaver Effects Manager fullscreen state: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.unable_to_restore_the_previous_shader_after_bulk_edit",
        english_text: "Unable to restore the previous shader after Bulk Edit: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.unable_to_save_bulk_policy_changes",
        english_text: "Unable to save bulk policy changes: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.unable_to_save_policy",
        english_text: "Unable to save policy: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.unable_to_serialize_control_center_state",
        english_text: "Unable to serialize Effects Manager state: {value1}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.unable_to_write_control_center_state",
        english_text: "Unable to write Effects Manager state {value1}: {value2}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.unsupported_display_mode",
        english_text: "Unsupported display mode '{value1}'.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.valid_shader_has_no_channel_usage_metadata",
        english_text: "Valid shader '{value1}' has no channel-usage metadata",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.wallpaper_target_enforced_by_shader_location_new_wallpaper_policy_is_ready",
        english_text: "Wallpaper target enforced by shader location. New Wallpaper policy is ready to save.",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.shader_is_rejected_2",
        english_text: "shader is rejected",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.policy_deleted_for",
        english_text: "{value1} policy deleted for {value2}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.policy_was_deleted_but_the_shader_file_could_not_be_deleted",
        english_text: "{value1} policy was deleted, but the shader file could not be deleted: {value2}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "edit.shader_and_associated_policy_deleted",
        english_text: "{value1} shader and associated {value2} policy deleted: {value3}",
        translator_context: "Control Center and shader-edit user-facing text. Supplied {valueN} parameters are runtime data and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "target.unassigned",
        english_text: "Unassigned",
        translator_context: "User-facing name of the unassigned policy target.",
    },
    FactoryTranslationKey {
        key: "edit.bulk_edit_no_changes_protected_default_one",
        english_text: "No policies changed. Policy Target cannot be changed for {value1} protected default policy.",
        translator_context: "Bulk Edit result when one protected default policy prevents a target change.",
    },
    FactoryTranslationKey {
        key: "edit.bulk_edit_no_changes_protected_default_many",
        english_text: "No policies changed. Policy Target cannot be changed for {value1} protected default policies.",
        translator_context: "Bulk Edit result when multiple protected default policies prevent target changes.",
    },
    FactoryTranslationKey {
        key: "edit.bulk_edit_complete_protected_default_one",
        english_text: "Bulk Edit complete: {value1} policies updated. Policy Target was preserved for {value2} protected default policy.",
        translator_context: "Bulk Edit result when one protected default policy preserves its target.",
    },
    FactoryTranslationKey {
        key: "edit.bulk_edit_complete_protected_default_many",
        english_text: "Bulk Edit complete: {value1} policies updated. Policy Target was preserved for {value2} protected default policies.",
        translator_context: "Bulk Edit result when multiple protected default policies preserve their targets.",
    },
    FactoryTranslationKey {
        key: "edit.select_policy_target_before_saving",
        english_text: "Select a policy target before saving",
        translator_context: "Control Center validation shown when saving without a selected policy target.",
    },
    FactoryTranslationKey {
        key: "edit.delete_shader_from_policy_context_menu",
        english_text: "Delete Shader is available from the Policies row context menu.",
        translator_context: "Control Center guidance for deleting a shader from the Policy List.",
    },
    FactoryTranslationKey {
        key: "edit.select_target_for_selected_unassigned_policies",
        english_text: "Select Screensaver or Wallpaper as the Policy Target for the selected Unassigned policies.",
        translator_context: "Bulk policy assignment validation message.",
    },
    FactoryTranslationKey {
        key: "edit.required",
        english_text: "Required",
        translator_context: "Shader Information value indicating that texture input is required.",
    },

    FactoryTranslationKey {
        key: "assign_shader_policies.all_screensavers",
        english_text: "All Screensavers",
        translator_context: "Assignment choice that creates a screensaver policy for every newly discovered policy-less managed shader.",
    },
    FactoryTranslationKey {
        key: "assign_shader_policies.all_wallpapers",
        english_text: "All Wallpapers",
        translator_context: "Assignment choice that creates a wallpaper policy for every newly discovered policy-less managed shader.",
    },
    FactoryTranslationKey {
        key: "assign_shader_policies.screensavers_and_wallpapers",
        english_text: "Screensavers + Wallpapers",
        translator_context: "Assignment choice that creates both screensaver and wallpaper policies for every newly discovered policy-less managed shader.",
    },
    FactoryTranslationKey {
        key: "assign_shader_policies.all_unassigned",
        english_text: "All Unassigned",
        translator_context: "Assignment choice that creates an unassigned policy for every newly discovered policy-less managed shader.",
    },
    FactoryTranslationKey {
        key: "assign_shader_policies.assignment_title",
        english_text: "Assign New Shader Policies",
        translator_context: "Title of the dialog shown when managed shaders without policies are discovered.",
    },
    FactoryTranslationKey {
        key: "assign_shader_policies.assignment_message.singular",
        english_text: "Screenshaver found {count} shader in the managed shaders folder that does not yet have a policy.\n\nChoose how a policy should be created for this shader.\n\nUnassigned policies cannot be rendered until their Policy Target is changed to Screensaver or Wallpaper.",
        translator_context: "Assignment dialog message when exactly one policy-less managed shader is found. {count} is the numeric shader count.",
    },
    FactoryTranslationKey {
        key: "assign_shader_policies.assignment_message.plural",
        english_text: "Screenshaver found {count} shaders in the managed shaders folder that do not yet have a policy.\n\nChoose how policies should be created for these shaders.\n\nUnassigned policies cannot be rendered until their Policy Target is changed to Screensaver or Wallpaper.",
        translator_context: "Assignment dialog message when multiple policy-less managed shaders are found. {count} is the numeric shader count.",
    },
    FactoryTranslationKey {
        key: "assign_shader_policies.completion_title",
        english_text: "Shader Policies Created",
        translator_context: "Title of the confirmation dialog after policies are created for newly discovered shaders.",
    },
    FactoryTranslationKey {
        key: "assign_shader_policies.completion_message.one_policy_one_shader",
        english_text: "Screenshaver created {policy_count} shader policy for {shader_count} shader using \"{assignment}\".\n\nYou can review or change shader policies at any time by running:\n\nscreenshaver --effects\n\nThis opens the Screenshaver Effects Manager.",
        translator_context: "Completion message for one created policy and one shader. Counts are numeric; {assignment} is localized assignment-choice text; the command screenshaver --effects must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "assign_shader_policies.completion_message.one_policy_many_shaders",
        english_text: "Screenshaver created {policy_count} shader policy for {shader_count} shaders using \"{assignment}\".\n\nYou can review or change shader policies at any time by running:\n\nscreenshaver --effects\n\nThis opens the Screenshaver Effects Manager.",
        translator_context: "Completion message for one created policy and multiple shaders. Counts are numeric; {assignment} is localized assignment-choice text; the command screenshaver --effects must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "assign_shader_policies.completion_message.many_policies_one_shader",
        english_text: "Screenshaver created {policy_count} shader policies for {shader_count} shader using \"{assignment}\".\n\nYou can review or change shader policies at any time by running:\n\nscreenshaver --effects\n\nThis opens the Screenshaver Effects Manager.",
        translator_context: "Completion message for multiple created policies and one shader. Counts are numeric; {assignment} is localized assignment-choice text; the command screenshaver --effects must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "assign_shader_policies.completion_message.many_policies_many_shaders",
        english_text: "Screenshaver created {policy_count} shader policies for {shader_count} shaders using \"{assignment}\".\n\nYou can review or change shader policies at any time by running:\n\nscreenshaver --effects\n\nThis opens the Screenshaver Effects Manager.",
        translator_context: "Completion message for multiple created policies and multiple shaders. Counts are numeric; {assignment} is localized assignment-choice text; the command screenshaver --effects must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "assign_shader_policies.error.prepare_query",
        english_text: "Unable to prepare policy-less shader query: {error}",
        translator_context: "Error preparing the database query for managed shaders that do not have policies. {error} is supplied database error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "assign_shader_policies.error.query_shaders",
        english_text: "Unable to query policy-less shaders: {error}",
        translator_context: "Error executing the database query for managed shaders that do not have policies. {error} is supplied database error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "assign_shader_policies.error.decode_row",
        english_text: "Unable to decode policy-less shader row: {error}",
        translator_context: "Error decoding a database row for a managed shader without policies. {error} is supplied database error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "assign_shader_policies.error.display_dialog",
        english_text: "Unable to display new-policy assignment dialog: {error}",
        translator_context: "Error displaying the new-policy assignment dialog. {error} is supplied SDL error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "assign_shader_policies.error.unknown_button",
        english_text: "New-policy assignment dialog returned unknown button id {button_id}",
        translator_context: "Error when the assignment dialog returns an unexpected button identifier. {button_id} is numeric and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "assign_shader_policies.error.begin_transaction",
        english_text: "Unable to begin new-policy assignment transaction: {error}",
        translator_context: "Error starting the database transaction used to create new shader policies. {error} is supplied database error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "assign_shader_policies.error.recheck_policies",
        english_text: "Unable to recheck policies for '{filename}': {error}",
        translator_context: "Error rechecking whether a shader already has policies before creating new ones. {filename} and {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "assign_shader_policies.error.commit_transaction",
        english_text: "Unable to commit new-policy assignment transaction: {error}",
        translator_context: "Error committing the database transaction used to create new shader policies. {error} is supplied database error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "assign_shader_policies.error.create_policy",
        english_text: "Unable to create {target} policy for '{filename}': {error}",
        translator_context: "Error creating a generated shader policy. {target} is the stored technical target token; {filename} and {error} are supplied values and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "assign_shader_policies.error.validate_policy_name",
        english_text: "Unable to validate generated Policy Name '{policy_name}' for target {target}: {error}",
        translator_context: "Error checking whether a generated Policy Name is available. {policy_name} is generated from user shader data; {target} is the stored technical target token; {error} is supplied database error text.",
    },
    FactoryTranslationKey {
        key: "assign_shader_policies.error.generate_policy_name",
        english_text: "Unable to generate an available suggested Policy Name for '{filename}' in target {target}",
        translator_context: "Error after exhausting generated Policy Name candidates. {filename} is user shader data and {target} is the stored technical target token; both must remain unchanged.",
    },



    FactoryTranslationKey {
        key: "authentication.error.initialize_pam",
        english_text: "Unable to initialize PAM service '{service}': {error}",
        translator_context: "Authentication error when Screenshaver cannot initialize its PAM service. {service} is the technical PAM service name and {error} is externally supplied PAM/system error text; both must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "authentication.error.configure_failure_delay",
        english_text: "Unable to configure PAM failure delay: {error}",
        translator_context: "Authentication error when Screenshaver cannot configure the Linux-PAM failure delay. {error} is externally supplied PAM/system error text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "authentication.error.pam_authentication",
        english_text: "PAM authentication error: {error}",
        translator_context: "Unexpected PAM authentication error. {error} is externally supplied PAM/system error text and must remain unchanged.",
    },



    FactoryTranslationKey {
        key: "compile_shader.kind.vertex",
        english_text: "Vertex",
        translator_context: "User-facing shader-stage name used in shader compilation errors.",
    },
    FactoryTranslationKey {
        key: "compile_shader.kind.fragment",
        english_text: "Fragment",
        translator_context: "User-facing shader-stage name used in shader compilation errors.",
    },
    FactoryTranslationKey {
        key: "common.unknown",
        english_text: "Unknown",
        translator_context: "Generic user-facing fallback when a displayed value is not known.",
    },
    FactoryTranslationKey {
        key: "compile_shader.kind.unknown",
        english_text: "Unknown",
        translator_context: "User-facing fallback shader-stage name used in shader compilation errors.",
    },
    FactoryTranslationKey {
        key: "compile_shader.error.create_shader_object",
        english_text: "Unable to create OpenGL {kind} shader object",
        translator_context: "Error when OpenGL cannot create a shader object. {kind} is a localized shader-stage name. OpenGL remains unchanged.",
    },
    FactoryTranslationKey {
        key: "compile_shader.error.interior_null",
        english_text: "{kind} shader source contained an interior null byte",
        translator_context: "Error when shader source contains an interior null byte. {kind} is a localized shader-stage name.",
    },
    FactoryTranslationKey {
        key: "compile_shader.error.create_program_object",
        english_text: "Unable to create OpenGL shader program object",
        translator_context: "Error when OpenGL cannot create a shader program object. OpenGL remains unchanged.",
    },
    FactoryTranslationKey {
        key: "compile_shader.error.link_no_diagnostic",
        english_text: "Shader program linking failed without an OpenGL diagnostic",
        translator_context: "Shader-program link failure when OpenGL supplies no diagnostic. OpenGL remains unchanged.",
    },
    FactoryTranslationKey {
        key: "compile_shader.error.link_failed",
        english_text: "Shader program linking failed:\n{error}",
        translator_context: "Shader-program link failure followed by the OpenGL driver diagnostic. {error} is externally supplied OpenGL diagnostic text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "compile_shader.error.compile_no_diagnostic",
        english_text: "{kind} shader compilation failed without an OpenGL diagnostic",
        translator_context: "Shader compilation failure when OpenGL supplies no diagnostic. {kind} is a localized shader-stage name; OpenGL remains unchanged.",
    },
    FactoryTranslationKey {
        key: "compile_shader.error.compile_failed",
        english_text: "{kind} shader compilation failed:\n{error}",
        translator_context: "Shader compilation failure followed by the OpenGL driver diagnostic. {kind} is a localized shader-stage name; {error} is externally supplied OpenGL diagnostic text and must remain unchanged.",
    },

    FactoryTranslationKey {
        key: "qbe.query",
        english_text: "Query",
        translator_context: "Button that executes the current Query By Example criteria.",
    },

    FactoryTranslationKey {
        key: "qbe.clear",
        english_text: "Clear",
        translator_context: "Button that clears the current Query By Example criteria.",
    },

    FactoryTranslationKey {
        key: "qbe.boolean.true",
        english_text: "True",
        translator_context: "Displayed boolean true value in Query By Example; stored query token remains true.",
    },

    FactoryTranslationKey {
        key: "qbe.boolean.false",
        english_text: "False",
        translator_context: "Displayed boolean false value in Query By Example; stored query token remains false.",
    },

    FactoryTranslationKey {
        key: "qbe.status.ok",
        english_text: "OK",
        translator_context: "Displayed valid shader status in Query By Example; stored query value remains OK.",
    },

    FactoryTranslationKey {
        key: "qbe.status.rejected",
        english_text: "Rejected",
        translator_context: "Displayed rejected shader status in Query By Example; stored query value remains Rejected.",
    },

    FactoryTranslationKey {
        key: "qbe.status.compile_error",
        english_text: "Compile Error",
        translator_context: "Displayed shader compile-error status in Query By Example; stored query value remains Compile Error.",
    },

    FactoryTranslationKey {
        key: "qbe.status.missing",
        english_text: "Missing",
        translator_context: "Displayed missing shader status in Query By Example; stored query value remains Missing.",
    },

    FactoryTranslationKey {
        key: "qbe.status.unreadable",
        english_text: "Unreadable",
        translator_context: "Displayed unreadable shader status in Query By Example; stored query value remains Unreadable.",
    },

    FactoryTranslationKey {
        key: "preview.target_not_found",
        english_text: "Shader file or directory not found: {path}",
        translator_context: "Control Center error when a supplied shader preview target does not exist. {path} is a filesystem path and must remain unchanged.",
    },



    FactoryTranslationKey {
        key: "tray.tooltip.waiting_for_idle",
        english_text: "Waiting for idle...",
        translator_context: "System tray tooltip shown while Screenshaver is waiting for the desktop idle timeout.",
    },

    FactoryTranslationKey {
        key: "tray.status.enabled",
        english_text: "Enabled",
        translator_context: "System tray status indicating that a Screenshaver feature is enabled.",
    },

    FactoryTranslationKey {
        key: "tray.status.disabled",
        english_text: "Disabled",
        translator_context: "System tray status indicating that a Screenshaver feature is disabled.",
    },

    FactoryTranslationKey {
        key: "tray.status.starting",
        english_text: "Starting...",
        translator_context: "System tray wallpaper status while the wallpaper renderer is starting.",
    },

    FactoryTranslationKey {
        key: "tray.menu.screensaver_status",
        english_text: "Screensaver: {status}",
        translator_context: "Read-only system tray menu row showing whether the screensaver is enabled. {status} is an already localized status label.",
    },

    FactoryTranslationKey {
        key: "tray.menu.wallpaper",
        english_text: "Wallpaper:",
        translator_context: "Read-only system tray menu heading preceding the current wallpaper status or policy name.",
    },

    FactoryTranslationKey {
        key: "tray.menu.edit",
        english_text: "Edit",
        translator_context: "System tray command that opens the Screenshaver Control Center for editing configuration.",
    },

    FactoryTranslationKey {
        key: "tray.menu.restart",
        english_text: "Restart",
        translator_context: "System tray command that restarts Screenshaver.",
    },

    FactoryTranslationKey {
        key: "tray.menu.stop",
        english_text: "Stop",
        translator_context: "System tray command that stops Screenshaver.",
    },

    FactoryTranslationKey {
        key: "wallpaper.runtime.disabled_by_config",
        english_text: "[WALLPAPER] Wallpaper is disabled by screenshaver.toml",
        translator_context: "Runtime log message when wallpaper rendering is disabled by configuration. The filename screenshaver.toml remains unchanged.",
    },

    FactoryTranslationKey {
        key: "wallpaper.runtime.starting",
        english_text: "[WALLPAPER] Starting automatic wallpaper runtime",
        translator_context: "Runtime log message when automatic wallpaper rendering starts.",
    },

    FactoryTranslationKey {
        key: "wallpaper.runtime.stopped_cleanly",
        english_text: "[WALLPAPER] Wallpaper runtime stopped cleanly",
        translator_context: "Runtime log message when the wallpaper renderer exits normally.",
    },

    FactoryTranslationKey {
        key: "wallpaper.runtime.attempt_failed",
        english_text: "[WALLPAPER] Runtime attempt {attempt}/{maximum} failed: {error}",
        translator_context: "Runtime log message for a failed wallpaper restart attempt. Placeholders are supplied values.",
    },

    FactoryTranslationKey {
        key: "wallpaper.runtime.attempt_panicked",
        english_text: "[WALLPAPER] Runtime attempt {attempt}/{maximum} panicked",
        translator_context: "Runtime log message for a wallpaper restart attempt that panicked. Placeholders are supplied values.",
    },

    FactoryTranslationKey {
        key: "wallpaper.runtime.disabled_after_failures",
        english_text: "[WALLPAPER] Wallpaper disabled for the current session after repeated failures",
        translator_context: "Runtime log message when wallpaper rendering is disabled for the remainder of the session after repeated failures.",
    },

    FactoryTranslationKey {
        key: "wallpaper.runtime.thread_create_failed",
        english_text: "[WALLPAPER] Unable to create wallpaper thread: {error}",
        translator_context: "Runtime log error when the wallpaper supervisor thread cannot be created. {error} is supplied.",
    },

    FactoryTranslationKey {
        key: "wallpaper.runtime.supervisor_panicked_shutdown",
        english_text: "[WALLPAPER] Wallpaper supervisor thread panicked during shutdown.",
        translator_context: "Terminal diagnostic emitted if the wallpaper supervisor thread panics while Screenshaver shuts down.",
    },

    FactoryTranslationKey {
        key: "wallpaper.test.window_title",
        english_text: "Screenshaver Wallpaper Rendering Test",
        translator_context: "Title of the SDL window used by the wallpaper rendering test.",
    },

    FactoryTranslationKey {
        key: "wallpaper.test.error.sdl_initialization",
        english_text: "SDL initialization failed: {error}",
        translator_context: "Wallpaper rendering test error. SDL is a product/technology name; {error} is supplied.",
    },

    FactoryTranslationKey {
        key: "wallpaper.test.error.sdl_video_initialization",
        english_text: "SDL video initialization failed: {error}",
        translator_context: "Wallpaper rendering test error. SDL is a product/technology name; {error} is supplied.",
    },

    FactoryTranslationKey {
        key: "wallpaper.test.error.create_window",
        english_text: "Unable to create wallpaper rendering test window: {error}",
        translator_context: "Wallpaper rendering test error when the SDL test window cannot be created.",
    },

    FactoryTranslationKey {
        key: "wallpaper.test.error.create_opengl_context",
        english_text: "Unable to create wallpaper test OpenGL context: {error}",
        translator_context: "Wallpaper rendering test error. OpenGL remains unchanged; {error} is supplied.",
    },

    FactoryTranslationKey {
        key: "wallpaper.test.error.create_event_pump",
        english_text: "Unable to create wallpaper test event pump: {error}",
        translator_context: "Wallpaper rendering test error when the SDL event pump cannot be created.",
    },


    FactoryTranslationKey {
        key: "xfce.lock.desktop.comment",
        english_text: "Screenshaver shader presentation for the Xfce lock screen",
        translator_context: "Description in the generated Xfce screensaver desktop entry. Screenshaver and Xfce are product names.",
    },

    FactoryTranslationKey {
        key: "wallpaper.notification.title",
        english_text: "Screenshaver Wallpaper",
        translator_context: "Desktop notification title for Screenshaver wallpaper activity. Screenshaver is a product name.",
    },
    FactoryTranslationKey {
        key: "wallpaper.notification.policy",
        english_text: "Policy: {policy} ({speed})",
        translator_context: "Wallpaper desktop notification line. {policy} is a user-defined policy name and {speed} is a formatted animation-speed value; both remain unchanged.",
    },
    FactoryTranslationKey {
        key: "wallpaper.notification.performance_warning",
        english_text: "Performance Warning",
        translator_context: "Wallpaper desktop notification performance warning.",
    },
    FactoryTranslationKey {
        key: "wallpaper.notification.performance_critical",
        english_text: "Performance CRITICAL",
        translator_context: "Wallpaper desktop notification critical performance warning. Preserve the strong emphasis of CRITICAL.",
    },
    FactoryTranslationKey {
        key: "wallpaper.notification.fps",
        english_text: "FPS: {fps}",
        translator_context: "Wallpaper desktop notification frame-rate line. FPS is the standard frames-per-second abbreviation and {fps} is numeric.",
    },
    FactoryTranslationKey {
        key: "wallpaper.notification.texture",
        english_text: "Texture: {texture}",
        translator_context: "Wallpaper desktop notification texture line. {texture} is the selected texture value and remains unchanged.",
    },
    FactoryTranslationKey {
        key: "wallpaper.notification.palette",
        english_text: "Palette: {palette}",
        translator_context: "Wallpaper desktop notification palette line. {palette} is the selected palette value and remains unchanged.",
    },


    FactoryTranslationKey {
        key: "wallpaper.cli.version",
        english_text: "Screenshaver {version}",
        translator_context: "Terminal heading for wallpaper mode. {version} is the application version.",
    },
    FactoryTranslationKey {
        key: "wallpaper.cli.configuration_heading",
        english_text: "Wallpaper mode configuration:",
        translator_context: "Terminal heading introducing wallpaper runtime configuration.",
    },
    FactoryTranslationKey {
        key: "wallpaper.cli.shader_mode",
        english_text: "    Shader mode: {mode}",
        translator_context: "Terminal wallpaper configuration line. Preserve leading indentation; {mode} is a configuration value.",
    },
    FactoryTranslationKey {
        key: "wallpaper.cli.monitor_mode",
        english_text: "    Monitor mode: {mode}",
        translator_context: "Terminal wallpaper configuration line. Preserve leading indentation; {mode} is a stable monitor-mode value.",
    },
    FactoryTranslationKey {
        key: "wallpaper.cli.animation_speed",
        english_text: "    Global animation speed: {speed}x",
        translator_context: "Terminal wallpaper configuration line. Preserve leading indentation; {speed} is numeric.",
    },
    FactoryTranslationKey {
        key: "wallpaper.cli.notifications",
        english_text: "    Notifications: {state}",
        translator_context: "Terminal wallpaper configuration line. Preserve leading indentation; {state} is localized enabled/disabled text.",
    },
    FactoryTranslationKey {
        key: "wallpaper.cli.directory",
        english_text: "    Wallpaper directory: {path}",
        translator_context: "Terminal wallpaper configuration line. Preserve leading indentation; {path} is a filesystem path.",
    },
    FactoryTranslationKey {
        key: "wallpaper.cli.eligible_count",
        english_text: "Eligible wallpaper shaders: {count}",
        translator_context: "Terminal wallpaper status line. {count} is numeric.",
    },
    FactoryTranslationKey {
        key: "wallpaper.cli.no_eligible_shaders",
        english_text: "    No present shaders with a Wallpaper policy were found.",
        translator_context: "Terminal wallpaper status line. Preserve leading indentation. Wallpaper is the runtime target name.",
    },
    FactoryTranslationKey {
        key: "wallpaper.cli.not_started",
        english_text: "Wallpaper rendering was not started.",
        translator_context: "Terminal wallpaper status when no eligible shader is available.",
    },
    FactoryTranslationKey {
        key: "wallpaper.cli.rotation_disabled_single_shader",
        english_text: "Wallpaper rotation disabled: only one eligible shader is available.",
        translator_context: "Terminal wallpaper status when rotation is unnecessary.",
    },
    FactoryTranslationKey {
        key: "wallpaper.cli.lyrics_enabled_windowpaper",
        english_text: "Synchronized lyrics manager: enabled for Windowpaper",
        translator_context: "Terminal status line. Windowpaper is Screenshaver's named mode.",
    },
    FactoryTranslationKey {
        key: "texture.family.marble",
        english_text: "Marble",
        translator_context: "User-facing procedural texture family name.",
    },
    FactoryTranslationKey {
        key: "texture.family.clouds",
        english_text: "Clouds",
        translator_context: "User-facing procedural texture family name.",
    },
    FactoryTranslationKey {
        key: "texture.family.cells",
        english_text: "Cells",
        translator_context: "User-facing procedural texture family name.",
    },
    FactoryTranslationKey {
        key: "texture.family.mesh",
        english_text: "Mesh",
        translator_context: "User-facing procedural texture family name.",
    },
    FactoryTranslationKey {
        key: "texture.family.radial",
        english_text: "Radial",
        translator_context: "User-facing procedural texture family name.",
    },
    FactoryTranslationKey {
        key: "texture.family.noise",
        english_text: "Noise",
        translator_context: "User-facing procedural texture family name.",
    },
    FactoryTranslationKey {
        key: "texture.family.bricks",
        english_text: "Bricks",
        translator_context: "User-facing procedural texture family name.",
    },
    FactoryTranslationKey {
        key: "texture.family.hexagons",
        english_text: "Hexagons",
        translator_context: "User-facing procedural texture family name.",
    },
    FactoryTranslationKey {
        key: "texture.family.facets",
        english_text: "Facets",
        translator_context: "User-facing procedural texture family name.",
    },
    FactoryTranslationKey {
        key: "texture.family.skulls",
        english_text: "Skulls",
        translator_context: "User-facing procedural texture family name.",
    },
    FactoryTranslationKey {
        key: "texture.family.scales",
        english_text: "Scales",
        translator_context: "User-facing procedural texture family name.",
    },
    FactoryTranslationKey {
        key: "texture.family.eyes",
        english_text: "Eyes",
        translator_context: "User-facing procedural texture family name.",
    },
    FactoryTranslationKey {
        key: "overlay.collect_more_shaders",
        english_text: "Collect more shaders at https://editor.isf.video/shaders and https://shadertoy.com/browse",
        translator_context: "Overlay call-to-action shown for the built-in default shader. Preserve both URLs exactly.",
    },

    // Query By Example validation and parse errors.
    FactoryTranslationKey {
        key: "qbe.validation.first_item_blank",
        english_text: "The first QBE item is blank.",
        translator_context: "QBE validation message.",
    },
    FactoryTranslationKey {
        key: "qbe.validation.first_operator_blank",
        english_text: "The first QBE operator is blank.",
        translator_context: "QBE validation message.",
    },
    FactoryTranslationKey {
        key: "qbe.validation.first_value_blank",
        english_text: "The first QBE value is blank.",
        translator_context: "QBE validation message.",
    },
    FactoryTranslationKey {
        key: "qbe.validation.first_operator_invalid",
        english_text: "The first QBE operator is not valid for the selected item.",
        translator_context: "QBE validation message.",
    },
    FactoryTranslationKey {
        key: "qbe.validation.second_item_blank",
        english_text: "The second QBE item is blank.",
        translator_context: "QBE validation message.",
    },
    FactoryTranslationKey {
        key: "qbe.validation.second_operator_blank",
        english_text: "The second QBE operator is blank.",
        translator_context: "QBE validation message.",
    },
    FactoryTranslationKey {
        key: "qbe.validation.second_value_blank",
        english_text: "The second QBE value is blank.",
        translator_context: "QBE validation message.",
    },
    FactoryTranslationKey {
        key: "qbe.validation.second_operator_invalid",
        english_text: "The second QBE operator is not valid for the selected item.",
        translator_context: "QBE validation message.",
    },
    FactoryTranslationKey {
        key: "qbe.error.invalid_boolean",
        english_text: "QBE boolean value '{value}' must be true or false.",
        translator_context: "QBE parse error. {value} is user-entered text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "qbe.error.invalid_integer",
        english_text: "QBE value '{value}' is not a valid integer.",
        translator_context: "QBE parse error. {value} is user-entered text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "qbe.error.invalid_decimal",
        english_text: "QBE value '{value}' is not a valid decimal number.",
        translator_context: "QBE parse error. {value} is user-entered text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "qbe.error.invalid_date",
        english_text: "QBE date '{value}' must be a valid date in MM/DD/YYYY format.",
        translator_context: "QBE parse error. {value} is user-entered text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "qbe.error.invalid_shader_type",
        english_text: "Unknown Shader Type '{value}'.",
        translator_context: "QBE parse error. {value} is user-entered text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "qbe.error.invalid_policy_target",
        english_text: "Unknown Policy Target '{value}'.",
        translator_context: "QBE parse error. {value} is user-entered text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "qbe.error.invalid_status",
        english_text: "Unknown shader Status '{value}'.",
        translator_context: "QBE parse error. {value} is user-entered text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "qbe.error.invalid_anti_aliasing",
        english_text: "Unknown Anti-Aliasing value '{value}'.",
        translator_context: "QBE parse error. {value} is user-entered text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "qbe.error.invalid_dithering",
        english_text: "Unknown Dithering value '{value}'.",
        translator_context: "QBE parse error. {value} is user-entered text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "qbe.error.invalid_color_precision",
        english_text: "Unknown Color Precision value '{value}'.",
        translator_context: "QBE parse error. {value} is user-entered text and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "qbe.error.invalid_audiovisual_effect",
        english_text: "Unknown Audiovisual Effect value '{value}'.",
        translator_context: "QBE parse error. {value} is user-entered text and must remain unchanged.",
    },

    FactoryTranslationKey {
        key: "editor.shader_file_cannot_be_accessed",
        english_text: "Shader file cannot be accessed:\n{value1}",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.shader_validation_failed",
        english_text: "Shader validation failed.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.shader_cannot_be_rendered_status_reason_see_screenshaver_log_for",
        english_text: "Shader cannot be rendered.\nStatus: {value1}\nReason: {value2}\nSee screenshaver.log for further details.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.shader_validation_state_is_unavailable",
        english_text: "Shader validation state is unavailable.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.unassigned_policy_this_shader_cannot_be_rendered_until_its_policy",
        english_text: "Unassigned policy — this shader cannot be rendered until its Policy Target is changed to Screensaver or Wallpaper.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.shader_is_accessible_and_validated",
        english_text: "Shader is accessible and validated:\n{value1}",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.unable_to_create_egui_opengl_painter",
        english_text: "Unable to create egui OpenGL painter: {value1}",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.unable_to_decode_embedded_control_center_branding_image",
        english_text: "Unable to decode embedded Effects Manager branding image: {value1}",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.embedded_control_center_branding_image_has_invalid_dimensions",
        english_text: "Embedded Effects Manager branding image has invalid dimensions.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.screenshaver_control_center_esc_or_q_to_exit",
        english_text: "Screenshaver Effects Manager (ESC or Q to exit)",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.bulk_edit_mode_active_click_cancel_to_return_to_single",
        english_text: "Bulk Edit Mode active-- click Cancel to return to Single Edit mode.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.select",
        english_text: "Select...",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.policy_target",
        english_text: "Policy Target:",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.no_change",
        english_text: "No Change",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.leave_policy_target_unchanged_for_every_checked_policy",
        english_text: "Leave Policy Target unchanged for every checked policy.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.load_or_create_the_policy_used_for_screensaver_rendering",
        english_text: "Load or create the policy used for screensaver rendering.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.this_editing_session_was_opened_for_the_active_wallpaper_only",
        english_text: "This editing session was opened for the active wallpaper. Only the Wallpaper policy can be edited.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.this_shader_is_unavailable_for_screensaver_use_because_it_does",
        english_text: "This shader is unavailable for Screensaver use because it does not exist in the screensavers folder.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.save_or_cancel_the_current_changes_before_switching_policy_targets",
        english_text: "Save or cancel the current changes before switching policy targets.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.load_or_create_the_policy_used_for_wallpaper_rendering",
        english_text: "Load or create the policy used for wallpaper rendering.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.this_editing_session_was_opened_for_the_active_screensaver_only",
        english_text: "This editing session was opened for the active screensaver. Only the Screensaver policy can be edited.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.this_shader_is_unavailable_for_wallpaper_use_because_it_does",
        english_text: "This shader is unavailable for Wallpaper use because it does not exist in the wallpapers folder.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.keep_this_policy_and_all_of_its_settings_but_exclude",
        english_text: "Keep this policy and all of its settings, but exclude it from screensaver and wallpaper rendering until it is reassigned.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.no_shader_loaded",
        english_text: "No shader loaded",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.policy_name",
        english_text: "Policy Name:",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.filename",
        english_text: "Filename:",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.folder",
        english_text: "Folder:",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.type",
        english_text: "Type:",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.save_policy",
        english_text: "Save Policy",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.save_the_current_per_shader_policy",
        english_text: "Save the current per-shader policy.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.saving_policy",
        english_text: "Saving policy...",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.discard_changes_made_during_this_editor_session",
        english_text: "Discard changes made during this editor session.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.bulk_edit_mode_canceled",
        english_text: "Bulk Edit Mode canceled",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.changes_canceled",
        english_text: "Changes canceled",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.policy",
        english_text: "Policy: --",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.policy_modified",
        english_text: "Policy: Modified",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.policy_unchanged",
        english_text: "Policy: Unchanged",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.config_modified",
        english_text: "Config: Modified",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.config_unchanged",
        english_text: "Config: Unchanged",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.loaded_and_rendering",
        english_text: "loaded and rendering",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.clear_all_policy_selections",
        english_text: "Clear all policy selections",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.policy_name_2",
        english_text: "Policy Name",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.policy_type",
        english_text: "Policy Type",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.no_shader_policies_are_currently_defined",
        english_text: "No shader policies are currently defined.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.include_this_policy_in_bulk_edit_mode",
        english_text: "Include this policy in Bulk Edit mode",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.policy_name_shader_path_shader_added_policy_created_policy_modified",
        english_text: "Policy Name: {value1}\nShader: {value2}\nPath: {value3}\nShader Added: {value4}\nPolicy Created: {value5}\nPolicy Modified: {value6}",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.edit_policy",
        english_text: "Edit Policy...",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.clone_policy",
        english_text: "Clone Policy...",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.rename_policy",
        english_text: "Rename Policy...",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.add_to_playlist",
        english_text: "Add to Playlist...",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.refresh_shader",
        english_text: "Refresh Shader",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.policy_query_cleared_displaying_all_policies",
        english_text: "Policy query cleared — displaying all {value1} policies.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.policy_query_returned_policies",
        english_text: "Policy query returned {value1} / {value2} policies.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.policy_query_failed",
        english_text: "Policy query failed: {value1}",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.usable_shader_selected",
        english_text: "{value1} usable shader{value2} selected.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.texture_enabled_shader_detected",
        english_text: "{value1} texture-enabled shader{value2} detected.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.managed_targets_screensaver_wallpaper",
        english_text: "Managed targets: {value1} Screensaver, {value2} Wallpaper.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.external_shaders_requiring_a_target",
        english_text: "External shaders requiring a target: {value1}.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.selected_shader_could_not_be_analyzed_and_will_not_be",
        english_text: "{value1} selected shader{value2} could not be analyzed and will not be included.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.policy_target_for_all_external_shaders",
        english_text: "Policy target for all external shaders:",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.confirm_bulk_policy_changes",
        english_text: "Confirm Bulk Policy Changes",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.changes_will_be_applied_to_policies_click_ok_to_continue",
        english_text: "Changes will be applied to {value1} policies. Click OK to continue or Cancel to abort.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.policies_were_selected_will_be_updated_and_will_be_skipped",
        english_text: "{value1} policies were selected. {value2} will be updated and {value3} will be skipped because the shader file is unavailable.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.excluded_policy",
        english_text: "Excluded policy:",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.excluded_policies",
        english_text: "Excluded policies:",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.texture_and_palette_settings_will_apply_to_texture_enabled_shader",
        english_text: "Texture and Palette settings will apply to {value1} texture-enabled shader{value2}.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.no_selected_policies_are_eligible_for_bulk_edit_because_their",
        english_text: "No selected policies are eligible for Bulk Edit because their shader files are unavailable.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.unsaved_changes",
        english_text: "Unsaved Changes",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.the_screenshaver_control_center_has_unsaved_changes",
        english_text: "The Screenshaver Effects Manager has unsaved changes.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.would_you_like_to_save_those_changes_before_exiting",
        english_text: "Would you like to save those changes before exiting?",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.save_and_exit",
        english_text: "Save and Exit",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.exit_without_saving",
        english_text: "Exit Without Saving",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.rename_policy_2",
        english_text: "Rename Policy",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.change_the_user_facing_policy_name_the_shader_and_policy",
        english_text: "Change the user-facing Policy Name. The shader and policy settings are unchanged.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.policy_name_must_contain_between_1_and_128_characters_found",
        english_text: "Policy Name must contain between 1 and 128 characters; found {value1}.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.clone_policy_2",
        english_text: "Clone Policy",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.move_shader",
        english_text: "Move Shader?",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.move_this_shader_to",
        english_text: "Move this shader to {value1}:",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.the_existing_policy_will_be_changed_to_a_policy_all",
        english_text: "The existing {value1} policy will be changed to a {value2} policy. All policy settings will be preserved.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.the_existing_policy_will_be_retained_and_its_path_will",
        english_text: "The existing {value1} policy will be retained and its path will be updated automatically.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.the_shader_file_will_not_be_deleted",
        english_text: "The shader file will not be deleted.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.permanently_delete_this_shader",
        english_text: "Permanently delete this {value1} shader:",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.the_associated_policy_will_also_be_deleted",
        english_text: "The associated {value1} policy will also be deleted.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.any_wallpaper_shader_or_wallpaper_policy_with_the_same_filename",
        english_text: "Any Wallpaper shader or Wallpaper policy with the same filename will not be changed.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.any_screensaver_shader_or_screensaver_policy_with_the_same_filename",
        english_text: "Any Screensaver shader or Screensaver policy with the same filename will not be changed.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.the_shader_file_will_not_be_changed",
        english_text: "The shader file will not be changed.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.unable_to_load_playlists",
        english_text: "Unable to load playlists: {value1}",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.unable_to_load_the_playlist_inventory",
        english_text: "Unable to load the Playlist inventory.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.unable_to_load_playlist_policies",
        english_text: "Unable to load playlist policies: {value1}",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.playlist_name",
        english_text: "Playlist Name",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.no_playlists_have_been_created",
        english_text: "No playlists have been created.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.playlist_created_playlist_modified",
        english_text: "Playlist Created: {value1}\nPlaylist Modified: {value2}",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.selected_playlist",
        english_text: "Selected playlist '{value1}'.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.new_playlist",
        english_text: "New Playlist",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.edit_playlist_info",
        english_text: "Edit Playlist Info",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.selected_playlist_2",
        english_text: "Selected Playlist",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.this_playlist_contains_no_policies",
        english_text: "This playlist contains no policies.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.policy_target_2",
        english_text: "Policy Target",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.sorted_playlist_by_compound_criteria",
        english_text: "Sorted playlist '{value1}' by compound criteria.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.sorted_playlist_by",
        english_text: "Sorted playlist '{value1}' by {value2}.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.unable_to_sort_playlist",
        english_text: "Unable to sort playlist: {value1}",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.click_to_sort_and_persist_playlist_order_shift_click_adds",
        english_text: "Click to sort and persist playlist order. Shift-click adds or changes a secondary sort key.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.policy_name_shader_path",
        english_text: "Policy Name: {value1}\nShader: {value2}\nPath: {value3}",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.selected_policy_in_playlist",
        english_text: "Selected policy '{value1}' in playlist '{value2}'.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.remove_policy",
        english_text: "Remove Policy",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.removed_policy_from_playlist",
        english_text: "Removed policy '{value1}' from playlist.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.policy_is_no_longer_a_member_of_this_playlist",
        english_text: "Policy is no longer a member of this playlist.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.unable_to_remove_policy_from_playlist",
        english_text: "Unable to remove policy from playlist: {value1}",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.add_policy",
        english_text: "Add Policy",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.removed_policy_from_playlist_2",
        english_text: "Removed policy '{value1}' from playlist '{value2}'.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.policy_was_not_present_in_playlist",
        english_text: "Policy '{value1}' was not present in playlist '{value2}'.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.move_up",
        english_text: "Move Up",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.moved_policy_up",
        english_text: "Moved policy '{value1}' up.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.unable_to_move_policy",
        english_text: "Unable to move policy: {value1}",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.move_down",
        english_text: "Move Down",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.moved_policy_down",
        english_text: "Moved policy '{value1}' down.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.add_to_playlist_2",
        english_text: "Add to Playlist",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.add_policy_to_an_existing_playlist",
        english_text: "Add policy '{value1}' to an existing playlist.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.this_policy_is_already_a_member_of_every_playlist",
        english_text: "This policy is already a member of every playlist.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.selected_playlist_3",
        english_text: "selected playlist",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.added_policy_to_playlist",
        english_text: "Added policy '{value1}' to playlist '{value2}'.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.policy_is_already_a_member_of_playlist",
        english_text: "Policy '{value1}' is already a member of playlist '{value2}'.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.unable_to_add_policy_to_playlist",
        english_text: "Unable to add policy to playlist: {value1}",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.no_policies_available",
        english_text: "No policies available",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.add_policy_to_playlist",
        english_text: "Add Policy to Playlist",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.all_available_policies_are_already_members_of_this_playlist",
        english_text: "All available policies are already members of this playlist.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.selected_policy",
        english_text: "Selected policy",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.added_policy_to_playlist_2",
        english_text: "Added policy '{value1}' to playlist.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.that_policy_is_already_a_member_of_the_playlist",
        english_text: "That policy is already a member of the playlist.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.playlist_name_2",
        english_text: "Playlist Name:",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.description_optional",
        english_text: "Description (optional):",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.created_playlist",
        english_text: "Created playlist '{value1}'.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.edit_the_playlist_name_and_description_playlist_membership_and_policy",
        english_text: "Edit the playlist name and description. Playlist membership and policy order are unchanged.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.updated_playlist",
        english_text: "Updated playlist '{value1}'.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.shader_policies_and_shader_files_will_not_be_deleted",
        english_text: "Shader policies and shader files will not be deleted.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.deleted_playlist",
        english_text: "Deleted playlist '{value1}'.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.unable_to_delete_playlist",
        english_text: "Unable to delete playlist '{value1}': {value2}",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.render_controls",
        english_text: "Render Controls",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.fps_max",
        english_text: "FPS (Max)",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.fps",
        english_text: "{value1} FPS",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.click_to_include_fps_in_bulk_edit",
        english_text: "Click to include FPS in Bulk Edit",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.click_to_exclude_fps_from_bulk_edit",
        english_text: "Click to exclude FPS from Bulk Edit",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.click_the_numeric_fps_value_to_enable_this_slider_for",
        english_text: "Click the numeric FPS value to enable this slider for Bulk Edit.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.set_the_maximum_rendering_frame_rate_hold_shift_for_fine",
        english_text: "Set the maximum rendering frame rate. Hold Shift for fine adjustment.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.animation_speed",
        english_text: "Animation Speed",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.click_to_include_animation_speed_in_bulk_edit",
        english_text: "Click to include Animation Speed in Bulk Edit",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.click_to_exclude_animation_speed_from_bulk_edit",
        english_text: "Click to exclude Animation Speed from Bulk Edit",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.click_the_numeric_animation_speed_value_to_enable_this_slider",
        english_text: "Click the numeric Animation Speed value to enable this slider for Bulk Edit.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.adjust_animation_speed_on_a_logarithmic_scale_the_slider_midpoint",
        english_text: "Adjust animation speed on a symmetric nonlinear scale. Drag left for reverse, center at 0x to pause animation, or right for forward. Hold Shift for fine adjustment.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.starting_offset",
        english_text: "Starting Offset",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.starting_offset_is_not_available_during_bulk_edit",
        english_text: "Starting Offset is not available during Bulk Edit.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.drag_to_choose_where_the_shader_begins_hold_shift_while",
        english_text: "Drag to choose where the shader begins. Hold Shift while dragging for 10x finer adjustment.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.render_scale",
        english_text: "Render Scale",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.click_to_include_render_scale_in_bulk_edit",
        english_text: "Click to include Render Scale in Bulk Edit",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.click_to_exclude_render_scale_from_bulk_edit",
        english_text: "Click to exclude Render Scale from Bulk Edit",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.click_the_numeric_render_scale_value_to_enable_this_slider",
        english_text: "Click the numeric Render Scale value to enable this slider for Bulk Edit.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.change_internal_rendering_resolution_lower_values_improve_performance_higher_values",
        english_text: "Change internal rendering resolution. Lower values improve performance; higher values improve quality.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.set_the_number_of_graphical_elements_used_to_generate_the",
        english_text: "Set the number of graphical elements used to generate the procedural texture.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.unable_to_generate_texture_thumbnail",
        english_text: "Unable to generate texture thumbnail: {value1}",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.texture_preview_unavailable",
        english_text: "Texture preview unavailable",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.palette_color",
        english_text: "Palette Color:",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.custom_color",
        english_text: "Custom Color",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.choose_a_curated_palette_color_the_selected_color_is_written",
        english_text: "Choose a curated palette color. The selected color is written to the hexadecimal field.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.enter_a_palette_color_using_six_digit_hexadecimal_notation_rrggbb",
        english_text: "Enter a palette color using six-digit hexadecimal notation (#rrggbb).",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.policy_actions",
        english_text: "Policy Actions",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.save_the_current_per_shader_policy_after_all_mandatory_information",
        english_text: "Save the current per-shader policy after all mandatory information is supplied.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.permanently_remove_the_shader_file_after_confirmation",
        english_text: "Permanently remove the shader file after confirmation.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.about_shader_policies",
        english_text: "About Shader Policies",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.a_shader_policy_determines_how_the_selected_shader_is_rendered",
        english_text: "A shader policy determines how the selected shader is rendered as a screensaver or wallpaper.",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.policy_unsaved_changes",
        english_text: "Policy: Unsaved changes",
        translator_context: "Screenshaver Control Center user-interface text. Supplied {valueN} placeholders, when present, must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.bulk_create.usable_shader_selected_one",
        english_text: "{value1} usable shader selected.",
        translator_context: "Screenshaver Control Center count-sensitive user-interface text. {value1} is a supplied count and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.bulk_create.usable_shaders_selected_many",
        english_text: "{value1} usable shaders selected.",
        translator_context: "Screenshaver Control Center count-sensitive user-interface text. {value1} is a supplied count and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.bulk_create.texture_shader_detected_one",
        english_text: "{value1} texture-enabled shader detected.",
        translator_context: "Screenshaver Control Center count-sensitive user-interface text. {value1} is a supplied count and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.bulk_create.texture_shaders_detected_many",
        english_text: "{value1} texture-enabled shaders detected.",
        translator_context: "Screenshaver Control Center count-sensitive user-interface text. {value1} is a supplied count and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.bulk_create.rejected_shader_one",
        english_text: "{value1} selected shader could not be analyzed and will not be included.",
        translator_context: "Screenshaver Control Center count-sensitive user-interface text. {value1} is a supplied count and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.bulk_create.rejected_shaders_many",
        english_text: "{value1} selected shaders could not be analyzed and will not be included.",
        translator_context: "Screenshaver Control Center count-sensitive user-interface text. {value1} is a supplied count and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.bulk_edit.texture_settings_one",
        english_text: "Texture and Palette settings will apply to {value1} texture-enabled shader.",
        translator_context: "Screenshaver Control Center count-sensitive user-interface text. {value1} is a supplied count and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.bulk_edit.texture_settings_many",
        english_text: "Texture and Palette settings will apply to {value1} texture-enabled shaders.",
        translator_context: "Screenshaver Control Center count-sensitive user-interface text. {value1} is a supplied count and must remain unchanged.",
    },

    FactoryTranslationKey {
        key: "qbe.field.policy_name",
        english_text: "Policy Name",
        translator_context: "QBE field selector label for policy name.",
    },
    FactoryTranslationKey {
        key: "qbe.field.playlist_name",
        english_text: "Playlist Name",
        translator_context: "QBE field selector label for playlist name.",
    },
    FactoryTranslationKey {
        key: "qbe.field.shader_added_date",
        english_text: "Shader Added Date",
        translator_context: "QBE field selector label for shader added date.",
    },
    FactoryTranslationKey {
        key: "qbe.field.policy_created_date",
        english_text: "Policy Created Date",
        translator_context: "QBE field selector label for policy creation date.",
    },
    FactoryTranslationKey {
        key: "qbe.field.policy_modified_date",
        english_text: "Policy Modified Date",
        translator_context: "QBE field selector label for policy modification date.",
    },
    FactoryTranslationKey {
        key: "qbe.field.playlist_created_date",
        english_text: "Playlist Created Date",
        translator_context: "QBE field selector label for playlist creation date.",
    },
    FactoryTranslationKey {
        key: "qbe.field.playlist_modified_date",
        english_text: "Playlist Modified Date",
        translator_context: "QBE field selector label for playlist modification date.",
    },
    FactoryTranslationKey {
        key: "qbe.field.shader_filename",
        english_text: "Shader Filename",
        translator_context: "QBE field selector label for shader filename.",
    },
    FactoryTranslationKey {
        key: "qbe.field.shader_type",
        english_text: "Shader Type",
        translator_context: "QBE field selector label for shader type.",
    },
    FactoryTranslationKey {
        key: "qbe.field.policy_target",
        english_text: "Policy Target",
        translator_context: "QBE field selector label for policy target.",
    },
    FactoryTranslationKey {
        key: "qbe.field.status",
        english_text: "Status",
        translator_context: "QBE field selector label for status.",
    },
    FactoryTranslationKey {
        key: "qbe.field.texture",
        english_text: "Texture",
        translator_context: "QBE field selector label for texture.",
    },
    FactoryTranslationKey {
        key: "qbe.field.palette",
        english_text: "Palette",
        translator_context: "QBE field selector label for palette.",
    },
    FactoryTranslationKey {
        key: "qbe.field.rendered_fps",
        english_text: "Rendered FPS",
        translator_context: "QBE field selector label for rendered FPS.",
    },
    FactoryTranslationKey {
        key: "qbe.field.animation_speed",
        english_text: "Animation Speed",
        translator_context: "QBE field selector label for animation speed.",
    },
    FactoryTranslationKey {
        key: "qbe.field.starting_offset",
        english_text: "Starting Offset",
        translator_context: "QBE field selector label for the policy starting offset in seconds, displayed to three decimal places (n.nnn).",
    },
    FactoryTranslationKey {
        key: "qbe.field.render_scale",
        english_text: "Render Scale",
        translator_context: "QBE field selector label for render scale.",
    },
    FactoryTranslationKey {
        key: "qbe.field.anti_aliasing",
        english_text: "Anti-Aliasing",
        translator_context: "QBE field selector label for anti-aliasing.",
    },
    FactoryTranslationKey {
        key: "qbe.field.dithering",
        english_text: "Dithering",
        translator_context: "QBE field selector label for dithering.",
    },
    FactoryTranslationKey {
        key: "qbe.field.color_precision",
        english_text: "Color Precision",
        translator_context: "QBE field selector label for color precision.",
    },
    FactoryTranslationKey {
        key: "qbe.field.audiovisual_effect",
        english_text: "Audiovisual Effect",
        translator_context: "QBE field selector label for audiovisual effect.",
    },
    FactoryTranslationKey {
        key: "qbe.field.invert_frequency_mapping",
        english_text: "Invert Frequency Mapping",
        translator_context: "QBE field selector label for inverted frequency mapping.",
    },
    FactoryTranslationKey {
        key: "qbe.operator.is",
        english_text: "is",
        translator_context: "QBE operator display label. Query semantics remain unchanged.",
    },
    FactoryTranslationKey {
        key: "qbe.operator.eq",
        english_text: "eq",
        translator_context: "QBE equality operator display label. Query semantics remain unchanged.",
    },
    FactoryTranslationKey {
        key: "qbe.operator.ne",
        english_text: "ne",
        translator_context: "QBE inequality operator display label. Query semantics remain unchanged.",
    },
    FactoryTranslationKey {
        key: "qbe.operator.like",
        english_text: "like",
        translator_context: "QBE pattern-match operator display label. Query semantics remain unchanged.",
    },
    FactoryTranslationKey {
        key: "qbe.operator.not_like",
        english_text: "not like",
        translator_context: "QBE negative pattern-match operator display label. Query semantics remain unchanged.",
    },
    FactoryTranslationKey {
        key: "qbe.operator.lt",
        english_text: "lt",
        translator_context: "QBE less-than operator display label. Query semantics remain unchanged.",
    },
    FactoryTranslationKey {
        key: "qbe.operator.le",
        english_text: "le",
        translator_context: "QBE less-than-or-equal operator display label. Query semantics remain unchanged.",
    },
    FactoryTranslationKey {
        key: "qbe.operator.gt",
        english_text: "gt",
        translator_context: "QBE greater-than operator display label. Query semantics remain unchanged.",
    },
    FactoryTranslationKey {
        key: "qbe.operator.ge",
        english_text: "ge",
        translator_context: "QBE greater-than-or-equal operator display label. Query semantics remain unchanged.",
    },
    FactoryTranslationKey {
        key: "qbe.conditional.and",
        english_text: "AND",
        translator_context: "QBE conditional display label. SQL token remains the invariant AND keyword.",
    },
    FactoryTranslationKey {
        key: "qbe.conditional.or",
        english_text: "OR",
        translator_context: "QBE conditional display label. SQL token remains the invariant OR keyword.",
    },

    FactoryTranslationKey {
        key: "editor.tab.policies",
        english_text: "Policies",
        translator_context: "Control Center parent-tab label for shader policies.",
    },
    FactoryTranslationKey {
        key: "editor.tab.playlists",
        english_text: "Playlists",
        translator_context: "Control Center parent-tab label for playlists.",
    },
    FactoryTranslationKey {
        key: "editor.tab.rendering",
        english_text: "Rendering",
        translator_context: "Control Center parent-tab label for rendering controls.",
    },
    FactoryTranslationKey {
        key: "editor.tab.textures",
        english_text: "Textures",
        translator_context: "Control Center parent-tab label for texture controls.",
    },
    FactoryTranslationKey {
        key: "editor.tab.post_processing",
        english_text: "Post-Processing",
        translator_context: "Control Center parent-tab label for post-processing controls.",
    },
    FactoryTranslationKey {
        key: "editor.tab.configuration",
        english_text: "Configuration",
        translator_context: "Control Center parent-tab label for application configuration.",
    },



    FactoryTranslationKey {
        key: "common.save",
        english_text: "Save",
        translator_context: "Generic save button.",
    },
    FactoryTranslationKey {
        key: "common.yes",
        english_text: "Yes",
        translator_context: "Generic affirmative confirmation button.",
    },
    FactoryTranslationKey {
        key: "common.add",
        english_text: "Add",
        translator_context: "Generic add button.",
    },
    FactoryTranslationKey {
        key: "common.create",
        english_text: "Create",
        translator_context: "Generic create button.",
    },
    FactoryTranslationKey {
        key: "common.delete",
        english_text: "Delete",
        translator_context: "Generic delete button.",
    },
    FactoryTranslationKey {
        key: "editor.delete_policy_menu",
        english_text: "Delete Policy...",
        translator_context: "Policy List context-menu command that opens policy deletion confirmation.",
    },
    FactoryTranslationKey {
        key: "editor.delete_shader_menu",
        english_text: "Delete Shader...",
        translator_context: "Policy List context-menu command that opens shader deletion confirmation.",
    },
    FactoryTranslationKey {
        key: "editor.select_policy_target_before_saving_modified_policy",
        english_text: "Select a policy target before saving the modified policy.",
        translator_context: "Validation guidance in the policy rename/edit workflow.",
    },
    FactoryTranslationKey {
        key: "editor.clone_policy_description",
        english_text: "Create a new policy with the same shader, target, and settings.",
        translator_context: "Description in the Clone Policy dialog.",
    },
    FactoryTranslationKey {
        key: "editor.delete_this_policy",
        english_text: "Delete this {value1} policy:",
        translator_context: "Policy deletion confirmation prompt. {value1} is the localized policy target and must remain unchanged.",
    },
    FactoryTranslationKey {
        key: "editor.delete_playlist",
        english_text: "Delete Playlist",
        translator_context: "Playlist deletion command and dialog title.",
    },
    FactoryTranslationKey {
        key: "editor.description",
        english_text: "Description",
        translator_context: "Playlist details field heading.",
    },
    FactoryTranslationKey {
        key: "editor.select_playlist_to_view_policies",
        english_text: "Select a playlist to view its policies.",
        translator_context: "Playlists tab instruction shown when no playlist is selected.",
    },
    FactoryTranslationKey {
        key: "editor.select_policy_to_add_to_playlist",
        english_text: "Select an existing shader policy to add to this playlist.",
        translator_context: "Add Policy to Playlist dialog instruction.",
    },
    FactoryTranslationKey {
        key: "editor.policy_label",
        english_text: "Policy",
        translator_context: "Label for the policy selector in the Add Policy to Playlist dialog.",
    },
    FactoryTranslationKey {
        key: "editor.create_playlist_description",
        english_text: "Create a playlist for grouping shader policies.",
        translator_context: "New Playlist dialog description.",
    },
    FactoryTranslationKey {
        key: "editor.delete_this_playlist",
        english_text: "Delete this playlist?",
        translator_context: "Playlist deletion confirmation question.",
    },
    FactoryTranslationKey {
        key: "editor.primitives",
        english_text: "Primitives",
        translator_context: "Texture primitive-count control label in the shader policy editor.",
    },
    FactoryTranslationKey {
        key: "common.no",
        english_text: "No",
        translator_context: "Generic negative value or response shown in the user interface.",
    },
    FactoryTranslationKey { key: "maker.ui.0044513e75c3", english_text: "Graph status", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.01315e14a32c", english_text: "Export directory:", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.02c2e4fb7a3e", english_text: "Remove Module", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.091f4b8e2db6", english_text: "No recent projects", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.0e9161011702", english_text: "Refresh", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.102206f22c80", english_text: "Behavioral notes", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.11ffb803a62a", english_text: "Color Vibrancy", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.13ff8507f37b", english_text: "Clear Graph", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.1509f561f241", english_text: "Save", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.151b020315d3", english_text: "Visual Complexity", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.16d64a72d94b", english_text: "Drag from output to input to wire · click-to-connect also works · drag node headers to move", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.19766ed6ccb2", english_text: "Cancel", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.1ca4aa68cfa5", english_text: "New Project    Ctrl+N", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.2016464d41e0", english_text: "Cancel Discovery", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.213778b10250", english_text: "No project open", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.21c71f11d8a9", english_text: "Reset only the checkpoint for the selected minimum/maximum wire range. Other ranges and retained thumbnails are preserved.", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.2379ba387695", english_text: "Save Project    Ctrl+S", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.23b5311b4e1b", english_text: "Saved projects, exported shaders and module definitions will not be deleted.", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.25e660af494e", english_text: "Scroll project tabs left", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.306b7af8bbad", english_text: "Save Project As    Ctrl+Shift+S", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.31c68af456b8", english_text: "Callable Fields", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.33883f8ea844", english_text: "Motion Activity", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.3664895579f0", english_text: "Export", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.3973b56e8918", english_text: "Visual Interest", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.3a025ccee39f", english_text: "Examine Module Code", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.3a78695388b3", english_text: "Home", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.3b7ea51793e9", english_text: "Clear search", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.3cd90103da10", english_text: "Max. enumerations", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.404cc165561c", english_text: "Cancel connection", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.40527b02838b", english_text: "Export GLSL Code    Ctrl+Shift+X", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.40a5f2e34ddb", english_text: "Unsaved Project Changes", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.4178c18a6717", english_text: "Close All Projects    Ctrl+Shift+C", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.4219a35f948c", english_text: "Optimize Routing    Ctrl+<", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.421c37653ead", english_text: "Confirm Overwrite", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.43dd1df32406", english_text: "Wire Connections (most first)", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.44853ad561a6", english_text: "Max. wire connections", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.464c4ffd019e", english_text: "Edit", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.4a6602f5cb2b", english_text: "Redo Routing", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.4b54b8f18948", english_text: "Typical uses", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.4c682ef8e53f", english_text: "No third-party modules installed", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.4f0b83a3d94d", english_text: "Open Project    Ctrl+O", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.50009ce1da4d", english_text: "File", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.5149b043ada2", english_text: "Open Effects Manager", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.55490a4bf3a8", english_text: "Up", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.565961f0a9b3", english_text: "Export the current Node Graph as a GLSL shader:", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.5878b56b18ae", english_text: "Zoom In    Ctrl++", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.5c1e697902d8", english_text: "Sort thumbnails", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.5c2959a878b9", english_text: "Reset Enumeration?", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.5c930994b935", english_text: "Curated by:", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.5ded6911f332", english_text: "Export GLSL File", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.6125986a7ab1", english_text: "Start Discovery", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.66b2710c4c35", english_text: "None (terminal node)", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.66b2e2df3f0a", english_text: "Zoom Out    Ctrl+-", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.68a403d673cc", english_text: "Close Project    Ctrl+C", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.6919d5ac6e19", english_text: "Search modules...", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.6cc8519b9158", english_text: "Go", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.6fbe242c5247", english_text: "Undo Routing", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.7270e832648c", english_text: "Export GLSL Code", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.736051260a19", english_text: "Optional composition attribution.", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.75c71fef516f", english_text: "Open parameter editor", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.783e4b239d4d", english_text: "Exit    Ctrl+Q", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.7abc49dfa87b", english_text: "Inputs", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.7c883d43d338", english_text: "Delete Maker Project", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.7d9eb7acb13e", english_text: "Close", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.7f6c3da9dbde", english_text: "Keep Existing", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.84d7179bd149", english_text: "Discard will lose changes made since the last save.", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.862996056422", english_text: "Delete Project", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.89bc8683aec1", english_text: "File name:", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.8b30574455fb", english_text: "Filename:", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.8e6e2216382b", english_text: "Reset Zoom (100%)    Ctrl+0", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.901b77e56d66", english_text: "Copy GLSL", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.989f61110446", english_text: "Delete Project    Ctrl+Shift+D", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.995d94a6cc6a", english_text: "Undo Remove", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.9f4fb64396bd", english_text: "Export GLSL File    Ctrl+X", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.a6b3283eb666", english_text: "Folder:", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.aa523f9f2b6a", english_text: "New Project Tab", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.afc6fda500fb", english_text: "Only the checkpoint for this wire range will be discarded.", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.b3823bfc1938", english_text: "Min. wire connections", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.b550a1a42934", english_text: "Close parameter editor", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.bdfd3e23ab5c", english_text: "Zoom to Fit    Ctrl+Shift+F", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.c203874718f9", english_text: "The current graph will remain open.", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.c4b3de6d11f9", english_text: "Spatial Entropy", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.c8b0bf3e4f02", english_text: "Reset Enumeration", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.c90cd9c39f20", english_text: "Scroll project tabs right", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.d2a7bc1f0427", english_text: "Export format:", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.d4e9a8e12111", english_text: "Start Screenshaver", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.d53c33d74945", english_text: "External host compatibility depends on GLSL features; not yet runtime verified.", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.d677edf2fbd8", english_text: "Center Graph", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.d6c8c9bfb989", english_text: "Browse to a folder, select a .smprj project, or enter a filename.", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.db548f402544", english_text: "Discovery Order", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.dc937b598926", english_text: "None", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.dcc839a4015c", english_text: "View", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.e51a4a69f2e9", english_text: "Close Thumbnail", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.e68b36b17cbd", english_text: "Parameters", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.e7ce99764a2d", english_text: "Outputs", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.e916747290bd", english_text: "Perceptual Contrast", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.ea93d6a262ec", english_text: "Tools", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.ea99302e4c7a", english_text: "+Add All Modules to Node Graph", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.eb1a70e39274", english_text: "Discard", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.eb6c0096f34d", english_text: "Max. GLSL candidates", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.ed077f3d8125", english_text: "Open", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.f4dd4abf7ae7", english_text: "Redo Remove", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.f840e5b2e31e", english_text: "Add missing modules (excluding Universal Test) without connecting wires", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.f991560c865e", english_text: "Remove Orphan Modules    Ctrl+>", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.fa8f2b6c07fb", english_text: "Copy to Clipboard", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.fc8a920f27dc", english_text: "Open Recent Project", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.ui.ff59d5ab0f6e", english_text: "Wire Connections", translator_context: "Maker interface control." },
    FactoryTranslationKey { key: "maker.category.animation.name", english_text: "Animation", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.animation.description", english_text: "Time-based oscillators, envelopes, timing curves and animation controllers.", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.artistic_rendition.name", english_text: "Artistic Rendition", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.artistic_rendition.description", english_text: "Procedural illustration, stylization, engraving and other artistic treatments.", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.camera.name", english_text: "Camera", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.camera.description", english_text: "Camera paths, orientations and ray projection models.", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.color.name", english_text: "Color", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.color.description", english_text: "Palettes, gradients, color conversions and grading operations.", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.compositing.name", english_text: "Compositing", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.compositing.description", english_text: "Blend, mask and combine colors, fields and layers.", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.coordinates.name", english_text: "Coordinates", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.coordinates.description", english_text: "Coordinate systems, spatial mappings, warps and transformations.", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.dynamics.name", english_text: "Dynamics", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.dynamics.description", english_text: "Analytical motion, flows, chaotic systems and spatial deformation.", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.environment.name", english_text: "Environment", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.environment.description", english_text: "Procedural surroundings, sky and environmental effects.", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.fields.name", english_text: "Fields", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.fields.description", english_text: "Scalar and spatial fields for procedural structure and shading.", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.fractals.name", english_text: "Fractals", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.fractals.description", english_text: "Recursive and iterative mathematical structures and self-similar patterns.", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.geometry.name", english_text: "Geometry", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.geometry.description", english_text: "Geometric primitives, curves, surfaces, distance fields and spatial constructions.", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.lighting.name", english_text: "Lighting", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.lighting.description", english_text: "Illumination, shadows and analytical shading responses.", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.materials.name", english_text: "Materials", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.materials.description", english_text: "Surface reflectance, scattering and material appearance.", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.math.name", english_text: "Math", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.math.description", english_text: "Mathematical functions, numerical responses and scalar utilities.", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.noise.name", english_text: "Noise", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.noise.description", english_text: "Procedural random, coherent and multiscale noise functions.", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.optics.name", english_text: "Optics", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.optics.description", english_text: "Refraction, diffraction, interference and other optical phenomena.", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.particles.name", english_text: "Particles", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.particles.description", english_text: "Analytical particle distributions and particle-like procedural effects.", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.patterns.name", english_text: "Patterns", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.patterns.description", english_text: "Repeating motifs, tilings, grids and ornamental structures.", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.procedural_textures.name", english_text: "Procedural Textures", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.procedural_textures.description", english_text: "Self-contained mathematical textures without external image assets.", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.test.name", english_text: "Test", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.test.description", english_text: "Diagnostic modules for testing graph and shader behavior.", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.third-party.name", english_text: "Third Party", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.third-party.description", english_text: "Locally installed community modules not provided by Screenshaver.", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.volumetrics.name", english_text: "Volumetrics", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.volumetrics.description", english_text: "Procedural density, fog, gas and volumetric light effects.", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.unresolved.name", english_text: "Unresolved", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.unresolved.description", english_text: "Missing or invalid module definitions retained in the current project.", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.category.other.description", english_text: "Other procedural modules.", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.detail.third_party", english_text: "This is a third-party module, not provided by Screenshaver", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.detail.official", english_text: "Official Screenshaver Library", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.detail.copy_report", english_text: "Copy report", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.detail.add_category", english_text: "Add all {0} modules to Node Graph", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.detail.category", english_text: "Category: {0}", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.detail.created", english_text: "Created by: {0}", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.detail.email", english_text: "Creator Email: {0}", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.detail.attributed", english_text: "Attributed to: {0}", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.detail.examined", english_text: "Total states examined: {0}", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.detail.valid", english_text: "Structurally valid configurations encountered: {0}", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.detail.wires", english_text: "Wire connections: {0}", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.detail.analysis", english_text: "Analysis: {0}", translator_context: "Maker category or interface detail." },
    FactoryTranslationKey { key: "maker.dynamic.1", english_text: "New project tab created", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.2", english_text: "All projects closed", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.3", english_text: "No project open", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.4", english_text: "Project closed", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.5", english_text: "Thumbnail loaded; click another candidate to replace it, or save to keep it", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.6", english_text: "Graph cleared; Output Color retained", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.7", english_text: "Restored removed orphan modules; thumbnails retained", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.8", english_text: "Reapplied orphan removal", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.9", english_text: "Restored previous routing layout", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.10", english_text: "Reapplied routing layout", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.11", english_text: "Connection cancelled", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.12", english_text: "Discovery snapshot missing", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.13", english_text: "Export directory cannot be empty", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.14", english_text: "Copying active project GLSL to clipboard", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.15", english_text: "Module JSON copied to system clipboard", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.16", english_text: "Active project GLSL copied to system clipboard", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.17", english_text: "Analysis report copied to system clipboard", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.18", english_text: "Wire drag cancelled (release over an input port)", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.19", english_text: "Save failed: {0}", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.20", english_text: "Open failed: {0}", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.21", english_text: "Delete failed: {0}", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.22", english_text: "GLSL generation failed: {0}", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.23", english_text: "GLSL export failed: {0}", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.24", english_text: "Connection rejected: {0}", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.25", english_text: "Cannot list folder: {0}", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.26", english_text: "Cannot open directory: {0}", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.27", english_text: "Clipboard copy failed: {0}", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.28", english_text: "GLSL clipboard export failed: {0}", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.29", english_text: "Module JSON clipboard copy failed: {0}", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.30", english_text: "Opening project {0}", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.31", english_text: "Saved project {0}", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.32", english_text: "Deleted project {0}", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.33", english_text: "Opening recent project {0}", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.34", english_text: "Exported GLSL to {0}", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.35", english_text: "Nodes: {0} / Connections: {1}", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.36", english_text: "Modules: {0}", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.37", english_text: "Discovery batch {0}: {1} / {2} states", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.38", english_text: "Evaluated: {0} · rejected: {1} · retained: {2}", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.dynamic.39", english_text: "GLSL target reached: {0} / {1} capable; thumbnails retained: {2}", translator_context: "Maker dynamic interface text." },
    FactoryTranslationKey { key: "maker.interface4.1", english_text: "Current Node Graph viewport zoom (100% = actual graph scale)", translator_context: "Maker interface and tooltips." },
    FactoryTranslationKey { key: "maker.interface4.2", english_text: "Current expandable graph workspace width × height in logical graph pixels; expands as you navigate", translator_context: "Maker interface and tooltips." },
    FactoryTranslationKey { key: "maker.interface4.3", english_text: "Expand All", translator_context: "Maker interface and tooltips." },
    FactoryTranslationKey { key: "maker.interface4.4", english_text: "Contract All", translator_context: "Maker interface and tooltips." },
    FactoryTranslationKey { key: "maker.interface4.5", english_text: "Add nodes to the graph:", translator_context: "Maker interface and tooltips." },
    FactoryTranslationKey { key: "maker.interface4.6", english_text: "Drag from an output port to a compatible input, or click output then input. Outputs support fan-out; each input has one source.", translator_context: "Maker interface and tooltips." },
    FactoryTranslationKey { key: "maker.interface4.7", english_text: "Analyzing candidate...", translator_context: "Maker interface and tooltips." },
    FactoryTranslationKey { key: "maker.interface4.8", english_text: "Analyze", translator_context: "Maker interface and tooltips." },
    FactoryTranslationKey { key: "maker.interface4.9", english_text: "Typed connections valid; no cycles", translator_context: "Maker interface and tooltips." },
    FactoryTranslationKey { key: "maker.interface4.10", english_text: "Graph-generated GLSL 330 core · preview retains last valid program on errors", translator_context: "Maker interface and tooltips." },
    FactoryTranslationKey { key: "maker.interface4.11", english_text: "⚙ Parameters ↗", translator_context: "Maker interface and tooltips." },
    FactoryTranslationKey { key: "maker.interface4.12", english_text: "Test exploration: expanded numeric range (3×), Shift for fine adjustment.", translator_context: "Maker interface and tooltips." },
    FactoryTranslationKey { key: "maker.interface4.13", english_text: "No candidates passed the source-size and runtime-risk guards; GPU evaluation is unavailable for this batch.", translator_context: "Maker interface and tooltips." },
    FactoryTranslationKey { key: "maker.interface4.14", english_text: "{0}{1}\n{2}{3}{4}\nDrag title bar to move the module", translator_context: "Maker interface and tooltips." },
    FactoryTranslationKey { key: "maker.interface4.15", english_text: "Reset enumeration for {0}–{1} wire connections?", translator_context: "Maker interface and tooltips." },
    FactoryTranslationKey { key: "maker.interface4.16", english_text: "Permanently delete project file {0}?", translator_context: "Maker interface and tooltips." },
    FactoryTranslationKey { key: "maker.interface4.17", english_text: "Save changes to {0}.smprj before continuing?", translator_context: "Maker interface and tooltips." },
    FactoryTranslationKey { key: "maker.interface4.18", english_text: "Close {0}", translator_context: "Maker interface and tooltips." },
    FactoryTranslationKey { key: "maker.interface4.19", english_text: "Modules: {0}", translator_context: "Maker interface and tooltips." },
    FactoryTranslationKey { key: "maker.interface4.20", english_text: "Visible: {0} · pending: {1}", translator_context: "Maker interface and tooltips." },
    FactoryTranslationKey { key: "maker.interface4.21", english_text: "CPU discovery complete: {0} selected graphs (raw storage ceiling: {1}). No GLSL generated.", translator_context: "Maker interface and tooltips." },
    FactoryTranslationKey { key: "maker.interface4.22", english_text: "GPU batch queued: {0} graphs; GLSL-capable {1} / {2}", translator_context: "Maker interface and tooltips." },
    FactoryTranslationKey { key: "maker.interface4.23", english_text: "{0} input ({1})\nOne incoming connection; a new source replaces the old one.", translator_context: "Maker interface and tooltips." },
    FactoryTranslationKey { key: "maker.interface4.24", english_text: "{0} output ({1})\nMultiple destinations allowed. Click or drag to an input.", translator_context: "Maker interface and tooltips." },
    FactoryTranslationKey { key: "maker.interface4.25", english_text: "\nCurrently connected.", translator_context: "Maker interface and tooltips." },
    FactoryTranslationKey { key: "maker.interface4.26", english_text: "\nCompatible: connect here.", translator_context: "Maker interface and tooltips." },
    FactoryTranslationKey { key: "maker.interface4.27", english_text: "\nClick a source output first; click this input without a source to disconnect.", translator_context: "Maker interface and tooltips." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.output.color.description", english_text: "Final RGB fragment output for live shader preview.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.output.color.uses", english_text: "Connect a Color3 output to display the resulting shader.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.output.color.notes", english_text: "Only one terminal node is allowed; disconnected output shows a dark fallback.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.2nd_order_distance_extractor.description", english_text: "Second-nearest minus nearest of four scalar distances, preserving the Abstract Plane distance ordering.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.2nd_order_distance_extractor.uses", english_text: "Cell boundaries and beveled cellular patterns.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.2nd_order_distance_extractor.notes", english_text: "No external texture dependency.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.adaptive_procedural_ray_traversal.description", english_text: "Traverses a connected position-dependent 3D scalar field with bounded adaptive steps and opacity-weighted response accumulation.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.adaptive_procedural_ray_traversal.uses", english_text: "Procedural volumetric structures, glow paths, tunnels and non-SDF scalar fields.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.adaptive_procedural_ray_traversal.notes", english_text: "Requires a connected callable Field 3D. The field is sampled anew at each ray position. Response is exp(-abs(field)*Response Sharpness); positive step lengths vary between Minimum Step and Maximum Step. Accumulation uses exponential opacity and transmittance, not SDF surface intersection. At most 96 iterations. Invalid or zero-length ray directions yield zero response and no traversal.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.angular_modulated_radial_band_field_2d.description", english_text: "Periodic angularly displaced radial bands; residual is not exact Euclidean distance. Angular frequencies rounded for seam continuity.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.angular_modulated_radial_band_field_2d.uses", english_text: "Angular-Modulated Radial Band Field 2D", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.angular_modulated_radial_band_field_2d.notes", english_text: "Periodic angularly displaced radial bands; residual is not exact Euclidean distance. Angular frequencies rounded for seam continuity.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.animated_metaball_field_2d.description", english_text: "Animated Gaussian implicit density with analytical spatial gradient.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.animated_metaball_field_2d.uses", english_text: "Procedural fields and material composition.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.animated_metaball_field_2d.notes", english_text: "Motion and pulse frequencies are cycles per time unit. Extents are center travel limits. Radius endpoints are sorted before pulsing. Shape blends Euclidean and Chebyshev distance; ties use the mean subgradient. Normal treats density as height, not an exact 3D surface. Density is unclamped. Time and coordinates are bounded.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.animated_spatial_network_field_2d.description", english_text: "Deterministic moving lattice vertices and finite connecting segments with pulsed point intensity.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.animated_spatial_network_field_2d.uses", english_text: "Animated networks, constellations, geometric meshes and luminous grids.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.animated_spatial_network_field_2d.notes", english_text: "Widths and radii are in cell units; distances are in input units. Displacement is capped at 0.45 cell per axis. Point glow tapers to zero between 1.5 and 2 cells to ensure finite support. Pulse multiplier scales point intensity. Bounded neighborhood evaluation; multiple connected outputs may repeat computation.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.anisotropic_radial_glow_field_2d.description", english_text: "Rotated elliptical metric; rotation offset in degrees. Reciprocal, exponential and Gaussian responses use exponent as response power. Normalized intensity is unit-amplitude falloff, independent of intensity multiplier. Negative multiplier treated as zero; multiplier capped at 32. Invalid inputs return zero.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.anisotropic_radial_glow_field_2d.uses", english_text: "Anisotropic Radial Glow Field 2D", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.anisotropic_radial_glow_field_2d.notes", english_text: "Rotated elliptical metric; rotation offset in degrees. Reciprocal, exponential and Gaussian responses use exponent as response power. Normalized intensity is unit-amplitude falloff, independent of intensity multiplier. Negative multiplier treated as zero; multiplier capped at 32. Invalid inputs return zero.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.axial_field_displacement_3d.description", english_text: "Add a spatially weighted displacement field to a base scalar field.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.axial_field_displacement_3d.uses", english_text: "Procedural erosion, turbulence, implicit surfaces and density modulation.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.axial_field_displacement_3d.notes", english_text: "Requires two connected Field 3D inputs. Envelope is clamped, supports reversed endpoints and uses a step for coincident endpoints. Smooth mode uses cubic smoothstep; exponent applies in Power mode only. Result is not generally an SDF.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.bilinear_reciprocal_response_field_2d.description", english_text: "Weighted bilinear responses with positive denominator floor and capped intensity.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.bilinear_reciprocal_response_field_2d.uses", english_text: "Bilinear Reciprocal Response Field 2D", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.bilinear_reciprocal_response_field_2d.notes", english_text: "Weighted bilinear responses with positive denominator floor and capped intensity. Sum-product mode uses weighted component products as its two scalar operands.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.chebyshev_voronoi_edge_2d.description", english_text: "Nearest and second-nearest feature-site distances under the Chebyshev metric, with a soft cell-boundary mask.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.chebyshev_voronoi_edge_2d.uses", english_text: "Angular cellular boundaries, square-like networks, animated procedural line patterns, and scalar masks.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.chebyshev_voronoi_edge_2d.notes", english_text: "Independent implementation of standard Chebyshev metric and nearest/second-nearest distance statistics. Sites use a deterministic cell hash; optional bounded periodic motion. No third-party shader code is included. Density changes coordinate units; output distances are in scaled cell units. Feature metadata describes the winning site in the existing 3x3 search; position and displacement are in input units.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.depth_dependent_tapered_mask_2d.description", english_text: "Directional mask with longitudinally varying transverse width.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.depth_dependent_tapered_mask_2d.uses", english_text: "Directional mask with longitudinally varying transverse width.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.depth_dependent_tapered_mask_2d.notes", english_text: "Orientation zero points along positive Y; angle modulation is radians. Boundary Response is signed transverse excess, not Euclidean distance. Forward/backward modes hard-gate the longitudinal region; bidirectional uses absolute longitudinal distance.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.directional_field_derivative_3d.description", english_text: "Measure the signed spatial rate of change of a connected scalar field along a normalized direction.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.directional_field_derivative_3d.uses", english_text: "Procedural lighting, density transitions and directional field analysis.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.directional_field_derivative_3d.notes", english_text: "Requires a callable Field 3D connection. A zero direction yields zero derivative. Sampling distance is in coordinate units. All three samples are evaluated regardless of mode.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.directional_quantization_field_3d.description", english_text: "Band indices remain discrete; softness blends quantized coordinate near boundaries. Boundary distance is measured along normalized direction.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.directional_quantization_field_3d.uses", english_text: "Directional Quantization Field 3D", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.directional_quantization_field_3d.notes", english_text: "Band indices remain discrete; softness blends quantized coordinate near boundaries. Boundary distance is measured along normalized direction.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.envelope_modulated_wave_ribbon_2d.description", english_text: "Single finite ribbon; frequency in cycles along length, phase in radians. Centerline distance is transverse, not exact Euclidean distance.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.envelope_modulated_wave_ribbon_2d.uses", english_text: "Envelope-Modulated Wave Ribbon 2D", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.envelope_modulated_wave_ribbon_2d.notes", english_text: "Single finite ribbon; frequency in cycles along length, phase in radians. Centerline distance is transverse, not exact Euclidean distance.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.euclidean_voronoi_boundary_field_2d.description", english_text: "Euclidean nearest-site distance and true Voronoi cell-boundary distance, with an adjustable boundary mask.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.euclidean_voronoi_boundary_field_2d.uses", english_text: "Cracks, stone cells, cellular patterns, tiling boundaries, irregular organic outlines and procedural masks.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.euclidean_voronoi_boundary_field_2d.notes", english_text: "Independently implemented standard Euclidean nearest-site and bisector geometry. Deterministic cell hashing; no code from the submitted shader. Distances are measured in scaled cell units. For domain distortion, connect an existing warp to Position. The boundary distance is measured to neighboring bisectors of the nearest site. Animated sites remain within cells; animated search uses 5x5 nearest and 7x7 boundary neighborhoods. Feature positions and displacement use scaled cell units. Zero amplitude preserves original outputs.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.exponential_edge_attenuation_2d.description", english_text: "Normalized exponential attenuation toward rectangular boundaries.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.exponential_edge_attenuation_2d.uses", english_text: "Vignettes, edge fades and rectangular masks.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.exponential_edge_attenuation_2d.notes", english_text: "Extents are half widths. Center is one; boundary and exterior equal minimum.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.fibonacci_spherical_lattice_field_3d.description", english_text: "Find the nearest golden-angle direction using latitude-bound pruning.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.fibonacci_spherical_lattice_field_3d.uses", english_text: "Spherical dot textures, angular masks and procedural lattice geometry.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.fibonacci_spherical_lattice_field_3d.notes", english_text: "Non-SDF chord distance. Field 3D samples nearest point distance. Center uses positive Y direction. Count rounded and clamped to 1–4096.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.four_dimensional_cyclic_trigonometric_field.description", english_text: "Four-Dimensional Cyclic Trigonometric Field", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.four_dimensional_cyclic_trigonometric_field.uses", english_text: "Four-Dimensional Cyclic Trigonometric Field", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.four_dimensional_cyclic_trigonometric_field.notes", english_text: "Implicit field; frequency compensation is not an SDF guarantee.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.four_wave_plasma_field.description", english_text: "Four directional travelling waves combined into a normalized plasma field.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.four_wave_plasma_field.uses", english_text: "Animated plasma and interference patterns.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.four_wave_plasma_field.notes", english_text: "Independent directions, frequencies and relative phases; no reuse of Abstraction wave constants.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.geodesic_dual_cell_field_3d.description", english_text: "Local three-vertex angular partition; not exact global Voronoi. Metric in radians, negative inside, gap is total separation. Local index is not a global cell ID.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.geodesic_dual_cell_field_3d.uses", english_text: "Procedural geometry and animation compositions.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.geodesic_dual_cell_field_3d.notes", english_text: "Local three-vertex angular partition; not exact global Voronoi. Metric in radians, negative inside, gap is total separation. Local index is not a global cell ID.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.harmonic_interval_array_field_2d.description", english_text: "Harmonic Interval Array Field 2D", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.harmonic_interval_array_field_2d.uses", english_text: "Procedural coordinate and field composition.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.harmonic_interval_array_field_2d.notes", english_text: "Residual is transverse, not Euclidean. No active interval returns index -1 and zero residual. Mean divides by configured count.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.harmonic_point_distribution_field_2d.description", english_text: "Bounded harmonic point distribution; density and glow are additive, normalized intensity is mean glow.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.harmonic_point_distribution_field_2d.uses", english_text: "Harmonic Point Distribution Field 2D", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.harmonic_point_distribution_field_2d.notes", english_text: "Bounded harmonic point distribution; density and glow are additive, normalized intensity is mean glow. Optional primitive shape and outline modify response, not nearest center distance. Alternating difference uses absolute difference; normalized intensity retains legacy count normalization.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.harmonic_radial_curve_accumulation.description", english_text: "Accumulates phase-offset harmonic radial contours with a cyclic color gradient.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.harmonic_radial_curve_accumulation.uses", english_text: "Layered rosettes, luminous radial patterns and spectral geometry.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.harmonic_radial_curve_accumulation.notes", english_text: "Count is rounded to an integer. RGB is additive and may exceed one; use downstream tone mapping. Phase spacing and hue cycles are independent.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.height_profile_boundary_field_2d.description", english_text: "Height Profile Boundary Field 2D", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.height_profile_boundary_field_2d.uses", english_text: "Height Profile Boundary Field 2D", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.height_profile_boundary_field_2d.notes", english_text: "Normal distance is a local approximation. Shadow offset is in approximate normal-distance units.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.hydrogenic_orbital_field_3d.description", english_text: "Hydrogenic Orbital Field 3D", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.hydrogenic_orbital_field_3d.uses", english_text: "Analytical mathematical fields and independent color composition.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.hydrogenic_orbital_field_3d.notes", english_text: "Real hydrogenic orbital shape, unnormalized radial and angular factors; n 1–6, l<n, |m|<=l. Coordinates in configurable Bohr-radius units. Density is relative, not normalized probability.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.icosahedral_truncated_face_field_3d.description", english_text: "Constructs a corner-truncated triangular region from barycentric coordinates.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.icosahedral_truncated_face_field_3d.uses", english_text: "Procedural spherical geometry and surface decoration.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.icosahedral_truncated_face_field_3d.notes", english_text: "Input should sum to one. Metric is signed dimensionless constraint violation, not an exact distance. Interior includes softened exterior; corner mask covers removed corners within the triangle.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.indexed_angular_radial_superposition_field_2d.description", english_text: "Normalized response is signed mean divided by total absolute response weights. Contributions are sums.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.indexed_angular_radial_superposition_field_2d.uses", english_text: "Indexed Angular-Radial Superposition Field 2D", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.indexed_angular_radial_superposition_field_2d.notes", english_text: "Normalized response is signed mean divided by total absolute response weights. Contributions are sums.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.iterative_plasma_field.description", english_text: "Scalar plasma field from a bounded sequence of rotated, phase-shifted periodic waves.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.iterative_plasma_field.uses", english_text: "Animated plasma, gold-like swirls, turbulent color fields.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.iterative_plasma_field.notes", english_text: "Bounded iterative harmonic field with adjustable parameters.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.traversal.description", english_text: "Integrates an animated procedural density field along a view ray.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.traversal.uses", english_text: "Procedural volumetric streaks, layered light, and glowing abstract shapes.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.traversal.notes", english_text: "Fixed samples use uniform depth intervals; adaptive steps use smaller intervals where the sampled field is stronger. Seed Field influences both modes.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.iterative_radial_field.description", english_text: "Computes a bounded scalar field by repeatedly folding, rotating, and contracting a 2D point.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.iterative_radial_field.uses", english_text: "General-purpose abstract textures and animated contour patterns.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.iterative_spiral_field.description", english_text: "Accumulates bounded harmonic rings over iteratively rotated and scaled 2D coordinates.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.iterative_spiral_field.uses", english_text: "Abstract spiral textures, animated radial interference and iterative fields.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.iterative_spiral_field.notes", english_text: "Independent bounded polar harmonic accumulation; does not reproduce Aurora_xL iteration expressions. Source Aurora_xL credits Old Salt for xLights optimization and conversion and cites GLSL Sandbox e#58544.0; license not established.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.iterative_trigonometric_proximity_field_2d.description", english_text: "Bounded periodic feedback and proximity accumulation; normalized field is weighted mean before gain.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.iterative_trigonometric_proximity_field_2d.uses", english_text: "Iterative Trigonometric Proximity Field 2D", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.iterative_trigonometric_proximity_field_2d.notes", english_text: "Bounded periodic feedback and proximity accumulation; normalized field is weighted mean before gain.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.length_gated_segment_field_2d.description", english_text: "Length-Gated Segment Field 2D", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.length_gated_segment_field_2d.uses", english_text: "Length-Gated Segment Field 2D", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.logarithmic_frequency_sweep_field_2d.description", english_text: "Procedural frequency trajectory, not audio analysis; curve distance is vertical residual.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.logarithmic_frequency_sweep_field_2d.uses", english_text: "Logarithmic Frequency Sweep Field 2D", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.logarithmic_frequency_sweep_field_2d.notes", english_text: "Procedural frequency trajectory, not audio analysis; curve distance is vertical residual.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.logarithmic_radial_field_3d.description", english_text: "Evaluate a radial power multiplied by logarithmic growth around a configurable center.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.logarithmic_radial_field_3d.uses", english_text: "Nonlinear density distributions, spatial attenuation and procedural volumetric fields.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.logarithmic_radial_field_3d.notes", english_text: "Non-SDF field. Field 3D samples the Radial Field output. Positive exponent ensures a defined value at the center.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.morphing.description", english_text: "Animated scalar field built from smooth 3D value noise and independent sinusoidal modulation.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.morphing.uses", english_text: "Organic animated patterns and field-guided effects.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.morphing.notes", english_text: "General mode blends noise and waves; Layered mode adds a second wave octave. Both modes are original generic procedural constructions.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.multiscale_harmonic_recurrence_field_3d.description", english_text: "Bounded harmonic recurrence with componentwise normalization.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.multiscale_harmonic_recurrence_field_3d.uses", english_text: "Multiscale Harmonic Recurrence Field 3D", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.multiscale_harmonic_recurrence_field_3d.notes", english_text: "Bounded harmonic recurrence with componentwise normalization.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.multiscale_randomized_filament_field_2d.description", english_text: "Animated cell-local curved filaments; distance is an approximate transverse response, not exact curve distance.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.multiscale_randomized_filament_field_2d.uses", english_text: "Multiscale Randomized Filament Field 2D", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.multiscale_randomized_filament_field_2d.notes", english_text: "Animated cell-local curved filaments; distance is an approximate transverse response, not exact curve distance.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.neon_filament_extractor.description", english_text: "Extracts thin bright filaments from a scalar field.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.neon_filament_extractor.uses", english_text: "Neon contours, plasma highlights and light streams.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.neon_filament_extractor.notes", english_text: "Sharpness 2 and concentration 6 are baseline settings; output remains scalar for palette and multiplication.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.nonlinear_harmonic_feedback_field_2d.description", english_text: "Nonlinear Harmonic Feedback Field 2D", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.nonlinear_harmonic_feedback_field_2d.uses", english_text: "Nonlinear Harmonic Feedback Field 2D", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.nonlinear_harmonic_feedback_field_2d.notes", english_text: "Bounded procedural mathematical response.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.ordered_bayer_sampling_field_2d.description", english_text: "Ordered Bayer Sampling Field 2D", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.ordered_bayer_sampling_field_2d.uses", english_text: "Ordered Bayer Sampling Field 2D", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.orthogonal_product_flare_field_2d.description", english_text: "Product-based perpendicular flares with radial attenuation; rotation speed in radians per second.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.orthogonal_product_flare_field_2d.uses", english_text: "Orthogonal Product Flare Field 2D", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.orthogonal_product_flare_field_2d.notes", english_text: "Product-based perpendicular flares with radial attenuation; rotation speed in radians per second.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.parametric_ring_accumulation_2d.description", english_text: "Accumulates soft circular outlines along animated planar parametric trajectories.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.parametric_ring_accumulation_2d.uses", english_text: "Rosettes, harmonic ring distributions, geometric patterns and luminous outlines.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.parametric_ring_accumulation_2d.notes", english_text: "Independent implementation of general parametric geometry. Phase Offset input is radians; phase and rotation parameters are degrees. Line Width is full width. Periodic mode uses symmetric repeated radial contours. Radius multiplier is bounded to 0–16. Maximum 64 rings. Normalized and union outputs exclude gain.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.periodic_cell_envelope_2d.description", english_text: "Periodic Cell Envelope 2D", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.periodic_cell_envelope_2d.uses", english_text: "Periodic Cell Envelope 2D", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.periodic_cell_envelope_2d.notes", english_text: "Bounded procedural mathematical response.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.periodic_cellular_distance_field_2d.description", english_text: "Periodic or nonperiodic animated cellular distances and nearest-site attributes.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.periodic_cellular_distance_field_2d.uses", english_text: "Periodic or nonperiodic animated cellular distances and nearest-site attributes.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.periodic_cellular_distance_field_2d.notes", english_text: "Distances and offset in scaled lattice units. Wrapped axes repeat every period/density coordinate units within floating-point precision. F2-F1 is not exact boundary distance. Fixed 5x5 search; ties use traversal order. Animation blends seeded static offsets with bounded sinusoidal offsets; speed zero freezes motion. Coordinates outside +/-100000 are clamped. Nonfinite position/time returns zero. Nonperiodic hash uses integer lattice identities. Polygonal mode uses 13x13 search; gauge >= 0.5 Euclidean distance, and two sites in own/adjacent cells are at most sqrt(5) away, so excluded sites (distance >=6) cannot win. Cell ID is wrapped where repetition is enabled. Region uses site offset direction.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.periodic_scalar_distance_field.description", english_text: "Repeating signed scalar bands with external modulation.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.periodic_scalar_distance_field.uses", english_text: "Repeating signed scalar bands with external modulation.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.periodic_scalar_distance_field.notes", english_text: "Phase locates the center of cell zero. Duty modulation is additive; period multiplier is positive and bounded. Distance is in scalar coordinate units, not necessarily a spatial SDF. Duty zero has no mask; duty one has full mask.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.phyllotactic_point_distribution_field.description", english_text: "Phyllotactic Point Distribution Field", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.phyllotactic_point_distribution_field.uses", english_text: "Procedural geometric patterns and independent color composition.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.phyllotactic_point_distribution_field.notes", english_text: "Planar Fermat spiral with configurable angular increment. Exhaustive bounded search over all points, not accelerated inverse Fibonacci mapping. Distance is exact to the finite point set up to floating point precision.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.procedural_radial_ray_field.description", english_text: "Animated radial ray intensity generated from bounded angular harmonics and distance attenuation.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.procedural_radial_ray_field.uses", english_text: "Solar flares, stylized energy bursts, radial light patterns, abstract backgrounds.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.procedural_radial_ray_field.notes", english_text: "Existing mode preserved. Regular mode evaluates nearest ray only, independent of accumulation setting. Randomized mode bounded to 64 rays. Width is angular half-width in radians.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.procedural_spectrum_envelope.description", english_text: "Generates an animated pseudo-spectrum from low-frequency emphasis, a moving mid-band peak and high-frequency modulation.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.procedural_spectrum_envelope.uses", english_text: "Audio-reactive-looking graphics without an audio input, abstract equalizers and radial frequency patterns.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.procedural_spectrum_envelope.notes", english_text: "This is synthetic modulation, not an audio spectrum. Frequency coordinate is normalized to zero through one.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.radial_density_envelope_2d.description", english_text: "Smooth disc or annular density with independently shaped radial envelopes.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.radial_density_envelope_2d.uses", english_text: "Smooth disc or annular density with independently shaped radial envelopes.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.radial_density_envelope_2d.notes", english_text: "Normalized Density is the unscaled envelope difference clamped to [0,1], not peak-normalized. Inner radius limited to outer radius; zero inner radius disables subtraction. Radius multiplier bounded to [0.0001,100], density multiplier to [0,10]. Nonfinite inputs return zero. No color or opacity integration.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.radial_panel_field_3d.description", english_text: "Radial shell intersected with angular boundary estimate in radians. Negative inside. Smooth maximum rounds the intersection inward; not an exact SDF. Depth zero at outer radius, one at inner radius.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.radial_panel_field_3d.uses", english_text: "Procedural geometry and animation compositions.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.radial_panel_field_3d.notes", english_text: "Radial shell intersected with angular boundary estimate in radians. Negative inside. Smooth maximum rounds the intersection inward; not an exact SDF. Depth zero at outer radius, one at inner radius.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.radial_wave_interference_field_2d.description", english_text: "Bounded radial wave superposition; energy is mean squared emitter response, gradient is spatial derivative except at emitter centers.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.radial_wave_interference_field_2d.uses", english_text: "Radial Wave Interference Field 2D", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.radial_wave_interference_field_2d.notes", english_text: "Bounded radial wave superposition; energy is mean squared emitter response, gradient is spatial derivative except at emitter centers.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.radially_modulated_filament_field_3d.description", english_text: "Local radial-shell proximity residual, not an exact or conservative signed distance. Direction is radial orientation, not curve tangent.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.radially_modulated_filament_field_3d.uses", english_text: "Radially Modulated Filament Field 3D", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.radially_modulated_filament_field_3d.notes", english_text: "Local radial-shell proximity residual, not an exact or conservative signed distance. Direction is radial orientation, not curve tangent.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.repeated_harmonic_line_field_2d.description", english_text: "Finite repeated harmonic lines with Gaussian cores and exponential glow.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.repeated_harmonic_line_field_2d.uses", english_text: "Finite repeated harmonic lines with Gaussian cores and exponential glow.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.repeated_harmonic_line_field_2d.notes", english_text: "Distance is transverse at the sampled longitudinal coordinate, not Euclidean curve distance. Nearest index uses lowest index on ties. Average divides by all lines; maximum combined is maximum per-line sum. Core and glow truncated at 6 and 24 widths respectively; rejection preserves nearest distance. Phase offset radians.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.repeated_ring_accumulation.description", english_text: "Accumulates projected circular outlines along a camera-relative depth interval, sampling two connected scalar 3D fields for independent horizontal and vertical path offsets.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.repeated_ring_accumulation.uses", english_text: "Repeated rings, abstract perspective corridors and depth-layered luminous outlines.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.repeated_ring_accumulation.notes", english_text: "Both Path X and Path Y require connected Field 3D callable outputs. They are sampled with vec3(0,0,world_depth) for each ring. Camera position and screen UV are explicit. Up to 128 rings. Output is bounded by optional exposure tonemapping. Unlike a raymarcher, this performs projected ring accumulation.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.rotated_harmonic_field_3d.description", english_text: "Accumulates three-axis harmonic signals across rotated frequency layers.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.rotated_harmonic_field_3d.uses", english_text: "Structured turbulence, density fields and abstract spatial textures.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.rotated_harmonic_field_3d.notes", english_text: "Rotation is around the origin; zero axis disables rotation. Animation speed is phase radians per second. Maximum and Minimum compare amplitude-weighted active layers; zero-weight layers are excluded. Normalized sum divides by weight sum; normalized output rescales Sum by weight sum and maps signed responses to 0–1. Alternating polarity starts positive and flips each layer; normalization uses absolute weights and signed mapping for all alternating responses. Interlayer rotation uses zero-based layer index or the positive frequency progression ratio (independent of external multiplier, including zero). Angles wrap before trigonometry; scaling applies even with a zero rotation axis. Large frequencies and scales may alias or lose precision.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.rotating_angular_sweep_field_2d.description", english_text: "Directional angular trail and radial clipping.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.rotating_angular_sweep_field_2d.uses", english_text: "Directional angular trail and radial clipping.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.rotating_angular_sweep_field_2d.notes", english_text: "Positive rotation is counterclockwise in mathematical XY. Negative speed reverses trail direction. Zero speed uses positive direction. Angular Distance is trailing angle in radians. Sweep Phase is turns in [0,1). Beam Width is full angular width.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.scalar_band_envelope.description", english_text: "Analytical selected-band envelope and scalar classification.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.scalar_band_envelope.uses", english_text: "Layered scalar fields and masks.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.scalar_band_envelope.notes", english_text: "Zero-based band selector. Reject suppresses envelope and membership outside range; metadata remains clamped. Repeat wraps input, not selected envelope across seam.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.scalar_ribbon_mask.description", english_text: "Converts a scalar field into a soft ribbon around a selected center.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.scalar_ribbon_mask.uses", english_text: "Contour bands, plasma veils, isolines and soft threshold regions.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.scalar_ribbon_mask.notes", english_text: "Width is full band radius. Inner Softness controls the flat interior fraction; values are clamped to maintain smoothstep ordering.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.sdf_raymarch.description", english_text: "Ray marches a callable signed-distance field with selectable internal or external perspective camera, surface shading, and proximity glow.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.sdf_raymarch.uses", english_text: "Corridors, caves and other procedural signed-distance geometry.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.sdf_raymarch.notes", english_text: "Color, hit normal, ambient occlusion and signed curvature are calculated from the same ray-march hit. AO=1 is unoccluded; curvature is scaled and clamped to [-1,1]. No texture dependencies. Glow is accumulated during the same march; falloff is applied per sample. External Camera uses connected Ray Origin and Ray Direction; existing internal camera remains the default. External direction is normalized; zero-length external direction falls back to the internal camera. Additional outputs provide the primary hit position, incoming ray direction and hit mask without retracing. These outputs are zero for a miss.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.second_order_cellular_field_3d.description", english_text: "Computes nearest and second-nearest 3D feature distances from a deterministic jittered cubic lattice.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.second_order_cellular_field_3d.uses", english_text: "Cell interiors, borders, bevel-like patterns, mineral and organic surface detail.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.second_order_cellular_field_3d.notes", english_text: "Independent F1/F2 lattice-neighbor search, distinct from existing 3D Cellular Tile Field (which measures cubic tile edges). A procedural alternative inspired by general cellular mathematics, not a copy of Biomine cellular expressions. Compact mode selects eight neighboring cell centers before jitter; approximate. Distances in lattice units; positions and displacement in world units.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.segmented_radial_ring.description", english_text: "Creates a repeating angular segment mask along a radially displaced ring.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.segmented_radial_ring.uses", english_text: "Spectrum rings, segmented halos, radial gauges and circular visualizers.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.segmented_radial_ring.notes", english_text: "Feed Spectrum Intensity into Displacement for a spectrum-like ring. Coordinates are centered at the origin.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.sinusoidal_ribbon_field.description", english_text: "Generates a soft ribbon around an animated sinusoidal centerline in 2D.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.sinusoidal_ribbon_field.uses", english_text: "Animated wave ribbons, light trails and procedural band masks.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.sinusoidal_ribbon_field.notes", english_text: "Original independent implementation of a general sinusoidal distance-to-curve mask; no GLSL expressions copied from Aurora_xL.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.soft_interference_field.description", english_text: "Combines three low-frequency moving wave directions after a gentle nonlinear coordinate deformation.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.soft_interference_field.uses", english_text: "Broad plasma veils, fluid gradients, animated masks and soft moving backgrounds.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.soft_interference_field.notes", english_text: "Output is approximately -1 to +1. Frequency scales the spatial domain; Distortion controls the pre-wave warp.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.soft_line_distance_mask_2d.description", english_text: "Generates a soft mask around a single infinite straight line in a 2D coordinate plane.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.soft_line_distance_mask_2d.uses", english_text: "Line art, isolated stripes, geometric contours and spatial masks.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.soft_line_distance_mask_2d.notes", english_text: "Orientation is the direction of the line in radians; zero is horizontal. Center is a point on the line. Half Width defines the fully opaque region; Edge Softness extends outward from that region. No repetition or color is applied.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.soft_shape_mask_2d.description", english_text: "Generates soft disks, rings, diamonds, rectangles and elliptical petals from 2D coordinates.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.soft_shape_mask_2d.uses", english_text: "Soft shape layering, kaleidoscopic ornaments, geometric masks and procedural patterns.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.soft_shape_mask_2d.notes", english_text: "Shape index: 0 Disk, 1 Ring, 2 Diamond, 3 Box, 4 Petal. Position and Center are in the same coordinate space. Angle is in radians; Size X/Y control box and petal proportions. Ellipse and Heart use Radius times Size X/Y as semi-axis scales. Heart is a soft union of lobes and tapered body, not an exact SDF. Existing Petal is already elliptical; Ellipse adds radius scaling.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.sparse_random_cell_field_2d.description", english_text: "Assigns independent deterministic occupancy and brightness to grid cells.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.sparse_random_cell_field_2d.uses", english_text: "Stars, stippling, sparse cellular masks and debris.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.sparse_random_cell_field_2d.notes", english_text: "Piecewise constant cell values; seed rounded to integer. Probability zero and one give empty and full occupancy. No particle loop.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.spherical_voronoi_field_3d.description", english_text: "Angular nearest-site partition of a sphere using bounded Fibonacci sites.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.spherical_voronoi_field_3d.uses", english_text: "Cellular tessellation and decorative geometry.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.spherical_voronoi_field_3d.notes", english_text: "Bounded stateless evaluation; validity indicates supported domain, not a numerical error bound.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.super_gaussian_attenuation_field_2d.description", english_text: "Adjustable spatial attenuation envelope.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.super_gaussian_attenuation_field_2d.uses", english_text: "Adjustable spatial attenuation envelope.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.super_gaussian_attenuation_field_2d.notes", english_text: "Width is the 1/e radius along each axis. Inverse is one minus the unit envelope, independent of intensity. Separable distance is the Lp norm.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.tapered_gaussian_ribbon_field_2d.description", english_text: "Oriented tapered ribbon with generalized Gaussian transverse response.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.tapered_gaussian_ribbon_field_2d.uses", english_text: "Oriented tapered ribbon with generalized Gaussian transverse response.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.tapered_gaussian_ribbon_field_2d.notes", english_text: "Longitudinal coordinate is unbounded fraction along segment; transverse distance is unsigned. Endpoint softness is a fraction of segment length outside each endpoint. Extended mode holds endpoint widths. Degenerate segment returns zero.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.temporal_frequency_layering_3d.description", english_text: "Repeatedly samples a connected position-dependent scalar 3D field with independently scaled spatial and temporal frequencies.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.temporal_frequency_layering_3d.uses", english_text: "Animated fractal noise, layered cellular fields, turbulence and parallax-like motion.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.temporal_frequency_layering_3d.notes", english_text: "Requires a connected position-dependent scalar source. Samples up to eight layers. Each octave changes the sample position and the time-offset independently. The field is normalized by accumulated nonnegative amplitude. Uses a compiler-generated callable rather than copying source shader code.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.traveling_segment_pulse_field_2d.description", english_text: "Pulse length and phase in segment fractions; pulse position identifies nearest pulse center. Up to sixteen pulses; single pass ends outside phase 0–1.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.traveling_segment_pulse_field_2d.uses", english_text: "Traveling Segment Pulse Field 2D", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.traveling_segment_pulse_field_2d.notes", english_text: "Pulse length and phase in segment fractions; pulse position identifies nearest pulse center. Up to sixteen pulses; single pass ends outside phase 0–1.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.triangular_lattice_cellular_field_2d.description", english_text: "Triangular Lattice Cellular Field 2D", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.triangular_lattice_cellular_field_2d.uses", english_text: "Procedural coordinate and field composition.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.triangular_lattice_cellular_field_2d.notes", english_text: "Three-vertex mode is approximate. Extended 9x9 search; displacement <=0.5 lattice units. Two containing triangle vertices are within 1.5 units; excluded vertices have at least 4 coordinate units along one lattice axis, implying Euclidean separation >=3.46 before displacement. Raw distances in world units; normalized in lattice units. Barycentric weights refer to undisplaced containing triangle.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.trigonometric_interference_field_3d.description", english_text: "Combines two independently parameterized harmonic vectors into a bounded deterministic interference field.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.trigonometric_interference_field_3d.uses", english_text: "Procedural materials, geometry displacement, interference textures and density modulation.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.trigonometric_interference_field_3d.notes", english_text: "Not stochastic noise. Euler rotation applies X then Y then Z. Shared uses the same unrotated position for both vectors; Independent rotates the secondary position; Counter-Rotated rotates the primary and applies the inverse rotation to the secondary. Phase modulation is in radians and affects the secondary vector; speeds are radians per second. Frequency multiplier is signed. Components are signed products; scalar field is their arithmetic mean.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.variable_radius_disc_chain_field_2d.description", english_text: "Bounded local union of 17 discs. Radius limited to three spacings, height to two spacings; local field is not a global exact distance far from the chain.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.variable_radius_disc_chain_field_2d.uses", english_text: "Variable-Radius Disc Chain Field 2D", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.variable_radius_disc_chain_field_2d.notes", english_text: "Bounded local union of 17 discs. Radius limited to three spacings, height to two spacings; local field is not a global exact distance far from the chain.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.vignette_mask.description", english_text: "Separable polynomial vignette mask with optional nonnegative clamping.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.vignette_mask.uses", english_text: "Edge attenuation, masks, and modulation of scalar fields.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.vignette_mask.notes", english_text: "Input must be normalized UV in [0,1], unlike centered Maker UV. Unconnected default uses fragment coordinates and resolution; confirm uniform naming in shader generator. Polynomial may be negative.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.weighted_power_diagram_field_2d.description", english_text: "Finite neighborhood power diagram with deterministic weighted sites; boundary residual in scaled coordinates.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.weighted_power_diagram_field_2d.uses", english_text: "Cellular tessellation and decorative geometry.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.weighted_power_diagram_field_2d.notes", english_text: "Bounded stateless evaluation; validity indicates supported domain, not a numerical error bound.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.asymmetric_cycle_controller.description", english_text: "Independent rise, plateau, fall and rest fractions with smooth transitions.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.asymmetric_cycle_controller.notes", english_text: "Time is in seconds unless otherwise specified; no persistent state.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.asymmetric_cycle_controller.uses", english_text: "Stateless temporal modulation.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.beat_phase_envelope.description", english_text: "Derives beat and bar progress and exponential onset envelopes from a tempo.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.beat_phase_envelope.notes", english_text: "Procedural timing only; does not analyze audio. Beat and bar pulses decay from each cycle onset.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.beat_phase_envelope.uses", english_text: "Musical timing, synchronized pulses and rhythmic procedural animation.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.cell_indexed_temporal_oscillator_2d.description", english_text: "Deterministic cell oscillation; phase is measured in cycles.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.cell_indexed_temporal_oscillator_2d.notes", english_text: "Deterministic cell oscillation; phase is measured in cycles.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.cell_indexed_temporal_oscillator_2d.uses", english_text: "Cell-Indexed Temporal Oscillator 2D", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.cubic_bezier_timing_curve.description", english_text: "Invert monotonic cubic Bezier time coordinate using bounded bisection.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.cubic_bezier_timing_curve.notes", english_text: "Time is in seconds unless otherwise specified; no persistent state.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.cubic_bezier_timing_curve.uses", english_text: "Stateless temporal modulation.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.cyclic_scalar_spline.description", english_text: "Closed time-parameterized Hermite spline with optional linear interpolation.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.cyclic_scalar_spline.notes", english_text: "Uniform segment time; cubic overshoot is intentional. Derivative is with respect to input time, not playback wall time. Linear derivatives can jump at knots.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.cyclic_scalar_spline.uses", english_text: "Closed time-parameterized Hermite spline with optional linear interpolation.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.cyclic_three_state_blend.description", english_text: "Stateless three-state cycle. Transition occurs at end of each state. Progress is raw transition fraction; weights use selected easing. Negative time wraps.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.cyclic_three_state_blend.notes", english_text: "Stateless three-state cycle. Transition occurs at end of each state. Progress is raw transition fraction; weights use selected easing. Negative time wraps.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.cyclic_three_state_blend.uses", english_text: "Procedural geometry and animation compositions.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.damped_spring_animation_response.description", english_text: "Analytic underdamped step response with overshoot and velocity.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.damped_spring_animation_response.notes", english_text: "Time is in seconds unless otherwise specified; no persistent state.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.damped_spring_animation_response.uses", english_text: "Stateless temporal modulation.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.easing_curve.description", english_text: "Remaps a normalized scalar through selectable easing curves.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.easing_curve.notes", english_text: "Input is clamped to 0..1. Modes: linear, smoothstep, smootherstep, ease-in quadratic, ease-out quadratic, ease-in-out quadratic.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.easing_curve.uses", english_text: "Smooth parameter transitions, controlled acceleration, and motion shaping.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.generalized_adsr_envelope.description", english_text: "Repeating attack decay sustain release envelope with independent stage durations.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.generalized_adsr_envelope.notes", english_text: "Time is in seconds unless otherwise specified; no persistent state.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.generalized_adsr_envelope.uses", english_text: "Stateless temporal modulation.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.generalized_temporal_phase_sequencer.description", english_text: "Four independently weighted stage durations with local progress and index.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.generalized_temporal_phase_sequencer.notes", english_text: "Time is in seconds unless otherwise specified; no persistent state.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.generalized_temporal_phase_sequencer.uses", english_text: "Stateless temporal modulation.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.interpolated_procedural_sequence.description", english_text: "Interpolates deterministic scalar states at evenly spaced time boundaries.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.interpolated_procedural_sequence.notes", english_text: "State Index is the signed floor of time divided by duration. Transition Progress is the raw fractional state progress, independent of easing. Random states use integer hashing; phase settings affect sine and cosine only. State coordinate is clamped to +/- 8388606 for safe integer conversion and adjacent-state precision; extreme times saturate. Reversed value endpoints invert the output range.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.interpolated_procedural_sequence.uses", english_text: "Procedural parameter animation, evolving geometry and material variation.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.looping_time_controller.description", english_text: "Converts continuous time to a stable repeating cycle.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.looping_time_controller.notes", english_text: "Duration is in seconds and is clamped away from zero. Cycle Time is expressed in seconds; Progress ranges from 0 to 1.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.looping_time_controller.uses", english_text: "Looped procedural animation, synchronization, and cycle-based sequencing.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.modulated_travel_time.description", english_text: "Analytic integral of a nonnegative sinusoidally modulated travel speed.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.modulated_travel_time.notes", english_text: "Generic analytic integration; not a reproduction of the source shader. The modulation depth is clamped to [0,1] so travel is monotonic. Phase is in radians.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.modulated_travel_time.uses", english_text: "Smooth camera progression, looping motion, and variable-rate animation.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.multi_harmonic_temporal_oscillator.description", english_text: "Three independently weighted integer harmonics of a shared fundamental.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.multi_harmonic_temporal_oscillator.notes", english_text: "Time is in seconds unless otherwise specified; no persistent state.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.multi_harmonic_temporal_oscillator.uses", english_text: "Stateless temporal modulation.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.particle_lifetime_envelope.description", english_text: "Smoothly attenuates an effect between two normalized lifetime thresholds.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.particle_lifetime_envelope.notes", english_text: "Progress normally ranges from zero to one; thresholds are clamped and ordered to avoid a degenerate smoothstep. Fade In-Out multiplies attack and release; equal thresholds use a step. Original nondegenerate smooth Fade Out is retained.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.particle_lifetime_envelope.uses", english_text: "Particle fading, timed opacity and staged effect decay.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.periodic_temporal_chirp.description", english_text: "Smooth periodic frequency modulation with analytic integrated phase.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.periodic_temporal_chirp.notes", english_text: "Time is in seconds unless otherwise specified; no persistent state.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.periodic_temporal_chirp.uses", english_text: "Stateless temporal modulation.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.phased_step_cycle.description", english_text: "Phased Step Cycle procedural geometry and animation utility.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.phased_step_cycle.notes", english_text: "Phase in cycles. Travel extent is half range. Positive index lag delays phase. Signed amplitude scales both offsets.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.phased_step_cycle.uses", english_text: "Phased Step Cycle procedural geometry and animation utility.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.ping_pong_oscillator.description", english_text: "Linearly oscillates between two limits, with an optional smooth turnaround.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.ping_pong_oscillator.notes", english_text: "Time input is in seconds. Frequency is complete round trips per second. Smoothness 0 gives a triangular wave; 1 gives eased reversals.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.ping_pong_oscillator.uses", english_text: "Back-and-forth motion, parameter modulation, and looping intensity changes.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.quasiperiodic_temporal_controller.description", english_text: "Superposition of incommensurate frequencies with golden-ratio and square-root-two ratios.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.quasiperiodic_temporal_controller.notes", english_text: "Time is in seconds unless otherwise specified; no persistent state.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.quasiperiodic_temporal_controller.uses", english_text: "Stateless temporal modulation.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.spatially_propagating_animation_phase.description", english_text: "Planar traveling phase front with adjustable direction and propagation wavelength.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.spatially_propagating_animation_phase.notes", english_text: "Time is in seconds unless otherwise specified; no persistent state.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.spatially_propagating_animation_phase.uses", english_text: "Stateless temporal modulation.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.staggered_emission_phase.description", english_text: "Creates a deterministic offset emission phase and cycle index for one indexed particle.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.staggered_emission_phase.notes", english_text: "Evaluates one particle index per graph node; does not iterate over a particle collection. Cycle index can seed other procedural modules.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.staggered_emission_phase.uses", english_text: "Independently staggered particle bursts, repeatable emitter scheduling and indexed animation.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.temporal_wave_packet_envelope.description", english_text: "Gaussian-localized oscillatory packet with configurable center and width.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.temporal_wave_packet_envelope.notes", english_text: "Time is in seconds unless otherwise specified; no persistent state.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.animation.temporal_wave_packet_envelope.uses", english_text: "Stateless temporal modulation.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.camera_dolly_zoom_controller.description", english_text: "Dolly along target axis and optionally compensate FOV to preserve target-plane framing.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.camera_dolly_zoom_controller.notes", english_text: "Angles in degrees; normalized UV in 0..1; camera coordinates are world-space.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.camera_dolly_zoom_controller.uses", english_text: "Stateless camera and ray generation.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.camera_roll_orientation_transformation.description", english_text: "Construct an orthonormal camera frame and apply local yaw, pitch and roll.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.camera_roll_orientation_transformation.notes", english_text: "Angles in degrees; normalized UV in 0..1; camera coordinates are world-space.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.camera_roll_orientation_transformation.uses", english_text: "Stateless camera and ray generation.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.cinematic_camera_sway.description", english_text: "Local camera-frame translation and independent angular sway with incommensurate temporal frequencies.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.cinematic_camera_sway.notes", english_text: "Angles in degrees; normalized UV in 0..1; camera coordinates are world-space.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.cinematic_camera_sway.uses", english_text: "Stateless camera and ray generation.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.cylindrical_camera_ray_generator.description", english_text: "Horizontal angular sweep with rectilinear vertical perspective; inverse of cylindrical direction mapping.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.cylindrical_camera_ray_generator.notes", english_text: "Angles in degrees; normalized UV in 0..1; camera coordinates are world-space.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.cylindrical_camera_ray_generator.uses", english_text: "Stateless camera and ray generation.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.generalized_fisheye_camera_ray_generator.description", english_text: "Equidistant, equisolid and stereographic fisheye lenses with unit-disc validity mask.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.generalized_fisheye_camera_ray_generator.notes", english_text: "Angles in degrees; normalized UV in 0..1; camera coordinates are world-space.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.generalized_fisheye_camera_ray_generator.uses", english_text: "Stateless camera and ray generation.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.helical_camera_path.description", english_text: "Cylindrical helical camera path with axial progression and adjustable look-ahead height.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.helical_camera_path.notes", english_text: "Angles in degrees; normalized UV in 0..1; camera coordinates are world-space.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.helical_camera_path.uses", english_text: "Stateless camera and ray generation.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.look_at_camera_direction.description", english_text: "World-space camera ray direction constructed from eye, target, up and screen coordinates.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.look_at_camera_direction.notes", english_text: "Independently designed. UV is interpreted in the range 0..1. Handles degenerate eye-target and up-axis alignment with deterministic fallbacks. FOV is in degrees. Default UV now uses normalized framebuffer coordinates, matching the documented 0..1 range. Eye Position is available for SDF Ray March Ray Origin.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.look_at_camera_direction.uses", english_text: "Ray directions for procedural camera movement and 3D ray-based effects.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.orthographic_camera_ray_generator.description", english_text: "Parallel rays with screen-dependent origins and a constant world-space direction.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.orthographic_camera_ray_generator.notes", english_text: "Angles in degrees; normalized UV in 0..1; camera coordinates are world-space.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.orthographic_camera_ray_generator.uses", english_text: "Stateless camera and ray generation.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.panoramic_camera_ray_generator.description", english_text: "Equirectangular angular mapping from normalized UV to world-space spherical rays.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.panoramic_camera_ray_generator.notes", english_text: "Angles in degrees; normalized UV in 0..1; camera coordinates are world-space.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.panoramic_camera_ray_generator.uses", english_text: "Stateless camera and ray generation.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.sinusoidal_path.description", english_text: "Longitudinal path offset formed from two periodic oscillations.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.sinusoidal_path.notes", english_text: "Returns a vec2 offset. Period controls are positive divisors; both oscillations use the supplied Z coordinate.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.camera.sinusoidal_path.uses", english_text: "Curving tunnel centerlines and camera positions.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.color.complex_domain_coloring.description", english_text: "Complex Domain Coloring", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.color.complex_domain_coloring.notes", english_text: "Phase maps to hue in turns, magnitude to bounded brightness, optional logarithmic radial and angular contours. Zero is black with undefined phase. Integer angular frequency gives seamless angular contours; fractional values can produce a seam. RGB output is a numerical palette, not perceptually uniform.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.color.complex_domain_coloring.uses", english_text: "Mathematical field and color composition.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.color.luminance_based_color_quantization.description", english_text: "Quantize luminance while preserving RGB ratios where possible.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.color.luminance_based_color_quantization.notes", english_text: "Linear RGB unless otherwise stated.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.color.luminance_based_color_quantization.uses", english_text: "Stateless color generation and grading.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.color.ordered_color_dithering.description", english_text: "Deterministic 4x4 Bayer ordered RGB quantization in supplied grid coordinates.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.color.ordered_color_dithering.notes", english_text: "Linear RGB unless otherwise stated.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.color.ordered_color_dithering.uses", english_text: "Stateless color generation and grading.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.coordinates.ammann_beenker_tiling_field_2d.description", english_text: "Ammann–Beenker Tiling Field 2D", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.coordinates.ammann_beenker_tiling_field_2d.notes", english_text: "Dual multigrid rhombi, bounded local intersection search. Validity identifies unresolved samples. Tile type distinguishes acute rhombus families (square vs rhombus for eightfold). Generic grid offsets avoid most singular intersections; finite precision and singular grids can cause ambiguity. No matching-rule decorations.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.coordinates.ammann_beenker_tiling_field_2d.uses", english_text: "Procedural geometric patterns and independent color composition.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.coordinates.archimedean_tiling_coordinates_2d.description", english_text: "Archimedean Tiling Coordinates 2D", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.coordinates.archimedean_tiling_coordinates_2d.notes", english_text: "Exact 4.8.8 truncated-square tiling or 3.6.3.6 trihexagonal tiling. Boundary distance measured within selected convex polygon; local coordinates centered on tile.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.coordinates.archimedean_tiling_coordinates_2d.uses", english_text: "Procedural geometric patterns and independent color composition.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.coordinates.hyperbolic_tessellation_field_2d.description", english_text: "Hyperbolic Tessellation Field 2D", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.coordinates.hyperbolic_tessellation_field_2d.notes", english_text: "Poincare disk reflection into a (2,p,q) fundamental triangle. Boundary is Euclidean distance to chamber mirrors in folded coordinates, not polygon edge distance in original disk. Invalid outside disk, nonhyperbolic orders or exhausted reflection budget.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.coordinates.hyperbolic_tessellation_field_2d.uses", english_text: "Procedural geometric patterns and independent color composition.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.coordinates.orthographic_fisheye_ray_projection.description", english_text: "Unit-disc orthographic fisheye lens, not an orthographic parallel-ray camera. View angle in radians; invalid rays return a clamped direction with zero mask.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.coordinates.orthographic_fisheye_ray_projection.notes", english_text: "Unit-disc orthographic fisheye lens, not an orthographic parallel-ray camera. View angle in radians; invalid rays return a clamped direction with zero mask.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.coordinates.orthographic_fisheye_ray_projection.uses", english_text: "Orthographic Fisheye Ray Projection", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.coordinates.penrose_tiling_coordinate_field_2d.description", english_text: "Penrose Tiling Coordinate Field 2D", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.coordinates.penrose_tiling_coordinate_field_2d.notes", english_text: "Dual multigrid rhombi, bounded local intersection search. Validity identifies unresolved samples. Tile type distinguishes acute rhombus families (square vs rhombus for eightfold). Generic grid offsets avoid most singular intersections; finite precision and singular grids can cause ambiguity. No matching-rule decorations.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.coordinates.penrose_tiling_coordinate_field_2d.uses", english_text: "Procedural geometric patterns and independent color composition.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.aeolian_ripple_field_2d.description", english_text: "Asymmetric wind ripple profile with transverse crest modulation and secondary ripple bands.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.aeolian_ripple_field_2d.notes", english_text: "Stateless analytical approximation; no physical simulation.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.aeolian_ripple_field_2d.uses", english_text: "Procedural terrain and geological morphology.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.analytical_terrain_erosion_field_2d.description", english_text: "Slope-oriented incision of a supplied height field using a supplied gradient; procedural erosion approximation.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.analytical_terrain_erosion_field_2d.notes", english_text: "Stateless analytical approximation; no physical simulation.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.analytical_terrain_erosion_field_2d.uses", english_text: "Procedural terrain and geological morphology.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.animated_layered_particle_field.description", english_text: "Animated, depth-layered field of softly edged circular particles with adjustable density, movement and size.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.animated_layered_particle_field.notes", english_text: "Original deterministic integer-cell hash and independent layer motion. Output is a scalar mask that can feed any editable palette or color module; no borrowed third-party hash or repetition code.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.animated_layered_particle_field.uses", english_text: "Floating particles, drifting dust, bokeh, snow-like fields and abstract bubbles.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.diamond_crystal_lattice_field_3d.description", english_text: "Diamond cubic point lattice: two FCC sublattices offset by one quarter of the cubic cell.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.diamond_crystal_lattice_field_3d.notes", english_text: "Bounded stateless evaluation; finite neighborhoods and procedural approximations.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.diamond_crystal_lattice_field_3d.uses", english_text: "Procedural geometry, masks and coloration.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.ford_circle_packing_field_2d.description", english_text: "Finite periodic Ford circles for reduced rational p/q.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.ford_circle_packing_field_2d.notes", english_text: "Bounded stateless evaluation; validity indicates supported domain, not a numerical error bound.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.ford_circle_packing_field_2d.uses", english_text: "Modular and number theoretic patterns.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.generalized_bravais_lattice_field_3d.description", english_text: "Periodic cubic, body-centered cubic and face-centered cubic point lattices with independent axial spacing.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.generalized_bravais_lattice_field_3d.notes", english_text: "Bounded stateless evaluation; finite neighborhoods and procedural approximations.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.generalized_bravais_lattice_field_3d.uses", english_text: "Procedural geometry, masks and coloration.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.generalized_columnar_joint_field_3d.description", english_text: "Jittered hexagonal column centers with axial bending and approximate Voronoi joint proximity.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.generalized_columnar_joint_field_3d.notes", english_text: "Stateless analytical approximation; no physical simulation.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.generalized_columnar_joint_field_3d.uses", english_text: "Procedural terrain and geological morphology.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.geological_strata_field_3d.description", english_text: "Folded sedimentary bands with fault displacement and variable thickness.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.geological_strata_field_3d.notes", english_text: "Stateless analytical approximation; no physical simulation.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.geological_strata_field_3d.uses", english_text: "Procedural terrain and geological morphology.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.gradient_compensated_contour_field.description", english_text: "First-order spatial distance approximation, not an exact SDF.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.gradient_compensated_contour_field.notes", english_text: "First-order spatial distance approximation, not an exact SDF.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.gradient_compensated_contour_field.uses", english_text: "Gradient-Compensated Contour Field", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.hexagonal_dendritic_snowflake_field_2d.description", english_text: "Sixfold symmetric geometric snowflake with hierarchical paired side branches; not a crystal growth simulation.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.hexagonal_dendritic_snowflake_field_2d.notes", english_text: "Bounded stateless evaluation; finite neighborhoods and procedural approximations.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.hexagonal_dendritic_snowflake_field_2d.uses", english_text: "Procedural geometry, masks and coloration.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.hierarchical_drainage_ridge_field_2d.description", english_text: "Hierarchical branching valley network from repeated folded coordinates; not a watershed solver.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.hierarchical_drainage_ridge_field_2d.notes", english_text: "Stateless analytical approximation; no physical simulation.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.hierarchical_drainage_ridge_field_2d.uses", english_text: "Procedural terrain and geological morphology.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.independent_floating_particle_field_2d.description", english_text: "Finite deterministic collection of independently drifting luminous particles with periodic boundaries.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.independent_floating_particle_field_2d.notes", english_text: "Extents are half-width and half-height in position units. Motion wraps on both axes using nearest periodic images. Frequency is cycles per time unit. Radius endpoints are sorted. Intensities are additive and unclamped. Each connected output may require a separate evaluation; combined intensity evaluates both contributions in one loop.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.independent_floating_particle_field_2d.uses", english_text: "Floating lights, embers, dust, bubbles and snow-like effects.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.modular_cell_classification_2d.description", english_text: "Classifies rectangular grid cells using weighted integer coordinates and positive modular arithmetic.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.modular_cell_classification_2d.notes", english_text: "Integer controls round to nearest integer (ties toward positive infinity). Selected class wraps modulo class count. Local position is centered in each cell, in input units. Class index is the callable scalar output.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.modular_cell_classification_2d.uses", english_text: "Spatial masks, repeating material assignments and mosaics.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.modular_fundamental_domain_field_2d.description", english_text: "Bounded PSL(2,Z) reduction in upper half plane.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.modular_fundamental_domain_field_2d.notes", english_text: "Bounded stateless evaluation; validity indicates supported domain, not a numerical error bound.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.modular_fundamental_domain_field_2d.uses", english_text: "Modular and number theoretic patterns.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.modulated_spherical_shell_density_field_3d.description", english_text: "Density modulation defaults to one; combined density capped, component densities uncapped.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.modulated_spherical_shell_density_field_3d.notes", english_text: "Density modulation defaults to one; combined density capped, component densities uncapped.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.modulated_spherical_shell_density_field_3d.uses", english_text: "Modulated Spherical Shell Density Field 3D", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.multiscale_gyroid_density_field_3d.description", english_text: "Bounded multiscale periodic density.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.multiscale_gyroid_density_field_3d.notes", english_text: "Normalized Field maps the selected response to 0–1. Signed Field is the weighted signed gyroid mean. Density is thresholded normalized response. Rotation is about a fixed diagonal axis.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.multiscale_gyroid_density_field_3d.uses", english_text: "Bounded multiscale periodic density.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.procedural_lattice_lines.description", english_text: "Creates repeating oriented line cores and a separate Gaussian glow field.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.procedural_lattice_lines.notes", english_text: "The two outputs are scalar masks, not RGB. Angle is in radians. Width and Glow Radius are measured in coordinate units.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.procedural_lattice_lines.uses", english_text: "Grids, diamond lattices, neon linework and intersections formed by combining two instances.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.quadratic_residue_pattern_field_2d.description", english_text: "Discrete quadratic residues and modular parabola on periodic integer grid.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.quadratic_residue_pattern_field_2d.notes", english_text: "Bounded stateless evaluation; validity indicates supported domain, not a numerical error bound.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.quadratic_residue_pattern_field_2d.uses", english_text: "Modular and number theoretic patterns.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.quasicrystalline_interference_field_3d.description", english_text: "Icosahedral golden-ratio wavevector star; quasiperiodic interference without simulation.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.quasicrystalline_interference_field_3d.notes", english_text: "Bounded stateless evaluation; finite neighborhoods and procedural approximations.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.quasicrystalline_interference_field_3d.uses", english_text: "Procedural geometry, masks and coloration.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.randomized_bokeh_disc_field.description", english_text: "Produces a randomized soft disc mask and independent halo intensity for each grid cell. Also provides independently adjustable radial disc brightness.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.randomized_bokeh_disc_field.notes", english_text: "Feed Local Position and Cell Coordinates from Staggered Grid Coordinates 2D. Radius and softness use the same coordinate units as the local position. Per-cell variation is deterministic and does not require textures. Disc Intensity multiplies Disc Mask by a smooth radial brightness profile using the randomized elliptical radius. Rim Width is a fraction of that radius; equal center and rim brightness of 1 reproduces Disc Mask. Existing outputs are unaffected.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.randomized_bokeh_disc_field.uses", english_text: "Procedural bokeh, glowing light points, soft particle masks and irregular circular motifs.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.rayleigh_spectral_scattering_response.description", english_text: "Rayleigh Spectral Scattering Response", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.rayleigh_spectral_scattering_response.notes", english_text: "Single scattering Rayleigh angular phase normalized over solid angle; RGB relative wavelength^-4 weighting, not atmospheric transport.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.rayleigh_spectral_scattering_response.uses", english_text: "Procedural optical patterns and color composition.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.reciprocal_lattice_interference_field_2d.description", english_text: "Coherent superposition of reciprocal vectors of an oblique direct lattice.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.reciprocal_lattice_interference_field_2d.notes", english_text: "Bounded stateless evaluation; finite neighborhoods and procedural approximations.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.reciprocal_lattice_interference_field_2d.uses", english_text: "Procedural geometry, masks and coloration.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.stellar_ray_accumulation_3d.description", english_text: "Accumulates luminous points and chromatic trails across cyclic depth planes.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.stellar_ray_accumulation_3d.notes", english_text: "World XY depth planes; rays parallel to the planes return zero. Depth is measured along the signed Z axis from the ray origin. One seeded candidate per sampled cell; trails are local to that cell and may clip at cell boundaries. Color is linear and unclamped; intensity is luminance of the tinted result; mask is peak coverage before gain. No external callable inputs.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.stellar_ray_accumulation_3d.uses", english_text: "Procedural starfields, depth motion and luminous particle trails.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.tapered_trail_field_2d.description", english_text: "Finite directional soft trail with variable half-width and longitudinal attenuation.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.tapered_trail_field_2d.notes", english_text: "Direction points from anchor toward trail end. Widths are half-widths in position units. End Softness is a fraction of length, fading inward at both ends. Invalid direction or length returns zero outputs. Progress and width clamp to endpoints outside the trail.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.tapered_trail_field_2d.uses", english_text: "Particle streaks, condensation trails, beams and comet tails.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.truchet_tile_distance_field_2d.description", english_text: "Truchet Tile Distance Field 2D", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.truchet_tile_distance_field_2d.notes", english_text: "Centered normalized tile coordinates; mixed-resolution edges not guaranteed to connect.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.truchet_tile_distance_field_2d.uses", english_text: "Truchet Tile Distance Field 2D", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.volume_density_ray_integrator.description", english_text: "Samples a connected 3D scalar density field along a ray and integrates absorption and constant-color emission.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.volume_density_ray_integrator.notes", english_text: "Requires a connected position-dependent scalar density source. Density is sampled at each ray step; negative values are clamped to zero. Fixed midpoint integration (up to 64 steps), exponential attenuation and early termination. Direction is normalized; zero-length direction produces transparent output. Color is premultiplied accumulated emission, not a full scattering simulation.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.fields.volume_density_ray_integrator.uses", english_text: "Clouds, fog, smoke, volumetric light and procedural media.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.geometry.3d_cellular_tile_field.description", english_text: "Repeated three-dimensional cells with a controllable boundary response.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.geometry.3d_cellular_tile_field.notes", english_text: "Uses centered repeated coordinates and the distance to the nearest cell boundary; gain controls output intensity.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.geometry.3d_cellular_tile_field.uses", english_text: "Abstract faceted surfaces and cellular masks.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.geometry.generalized_girih_geometric_field_2d.description", english_text: "Girih-inspired periodic star strapwork: intersecting rotated families of parallel lines, not an authentic five-tile Girih tessellation. Distance is to the nearest strap centerline.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.geometry.generalized_girih_geometric_field_2d.notes", english_text: "Girih-inspired periodic star strapwork: intersecting rotated families of parallel lines, not an authentic five-tile Girih tessellation. Distance is to the nearest strap centerline.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.geometry.generalized_girih_geometric_field_2d.uses", english_text: "Decorative geometric fields and reusable composition.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.geometry.interlaced_geometric_weave_field_2d.description", english_text: "Orthogonal periodic ribbon weave with alternating crossing parity, top-strand selection and a smooth raised profile. Not a physical cloth simulation.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.geometry.interlaced_geometric_weave_field_2d.notes", english_text: "Orthogonal periodic ribbon weave with alternating crossing parity, top-strand selection and a smooth raised profile. Not a physical cloth simulation.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.geometry.interlaced_geometric_weave_field_2d.uses", english_text: "Decorative geometric fields and reusable composition.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.analytical_subsurface_scattering_response.description", english_text: "Artistic wrapped diffuse and thickness-dependent backlighting approximation.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.analytical_subsurface_scattering_response.notes", english_text: "Directions point away from the surface. Linear RGB where applicable. No persistent state or full light transport.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.analytical_subsurface_scattering_response.uses", english_text: "Reusable analytical material shading.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.anisotropic_microfacet_lighting.description", english_text: "Anisotropic GGX distribution with Smith masking and Schlick Fresnel.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.anisotropic_microfacet_lighting.notes", english_text: "Directions point away from the surface. Linear RGB where applicable. No persistent state or full light transport.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.anisotropic_microfacet_lighting.uses", english_text: "Reusable analytical material shading.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.atmospheric_height_fog.description", english_text: "Analytical exponential height density integrated along a straight segment; bounded optical depth.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.atmospheric_height_fog.notes", english_text: "Linear RGB where applicable; directions point away from the surface. No full light transport.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.atmospheric_height_fog.uses", english_text: "Analytical stateless lighting and artistic shading.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.beer_lambert_transmittance.description", english_text: "Exponential transmission of light through a homogeneous participating medium.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.beer_lambert_transmittance.notes", english_text: "Density, extinction and distance are clamped nonnegative; optical depth is capped for numerical stability.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.beer_lambert_transmittance.uses", english_text: "Optical attenuation, fog, absorption, and volumetric shading.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.clearcoat_layer_lighting.description", english_text: "Approximate dielectric coat over supplied base shading with Fresnel attenuation and GGX highlight.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.clearcoat_layer_lighting.notes", english_text: "Linear RGB where applicable; directions point away from the surface. No full light transport.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.clearcoat_layer_lighting.uses", english_text: "Analytical stateless lighting and artistic shading.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.conductor_fresnel_rgb_response.description", english_text: "Unpolarized conductor Fresnel reflectance using RGB optical constants eta and extinction k.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.conductor_fresnel_rgb_response.notes", english_text: "Linear RGB where applicable; directions point away from the surface. No full light transport.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.conductor_fresnel_rgb_response.uses", english_text: "Analytical stateless lighting and artistic shading.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.distance_fog.description", english_text: "Blend a scene color toward fog color by linear near/far depth.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.distance_fog.notes", english_text: "Near and far define the linear depth interval; density scales the interpolation factor, clamped to [0,1].", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.distance_fog.uses", english_text: "Depth fade for raymarched scenes.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.ggx_microfacet_lighting.description", english_text: "GGX Microfacet Lighting", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.ggx_microfacet_lighting.notes", english_text: "Linear RGB direct lighting; no distance attenuation or tone mapping.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.ggx_microfacet_lighting.uses", english_text: "GGX Microfacet Lighting", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.henyey_greenstein_scattering.description", english_text: "Evaluates single or dual angular scattering phase functions.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.henyey_greenstein_scattering.notes", english_text: "Incident direction is light propagation toward the sample; outgoing direction points from sample toward viewer. Zero directions return zero scattering and cosine. Physical normalization integrates to one before intensity scaling; relative omits 4 pi. HDR output is intentional.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.henyey_greenstein_scattering.uses", english_text: "Fog, clouds, dust and directional volumetric illumination.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.oren_nayar_diffuse_lighting.description", english_text: "Common simplified Oren–Nayar rough diffuse model, cosine weighted.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.oren_nayar_diffuse_lighting.notes", english_text: "Directions point away from the surface. Linear RGB where applicable. No persistent state or full light transport.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.oren_nayar_diffuse_lighting.uses", english_text: "Reusable analytical material shading.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.pearlescent_material_response.description", english_text: "Artistic layered body and grazing-angle pearl coloration, not spectral simulation.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.pearlescent_material_response.notes", english_text: "Directions point away from the surface. Linear RGB where applicable. No persistent state or full light transport.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.pearlescent_material_response.uses", english_text: "Reusable analytical material shading.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.procedural_microfacet_glint_field.description", english_text: "Cell-hashed oriented microfacets with bounded angular glint response; no texture sampling.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.procedural_microfacet_glint_field.notes", english_text: "Directions point away from the surface. Linear RGB where applicable. No persistent state or full light transport.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.procedural_microfacet_glint_field.uses", english_text: "Reusable analytical material shading.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.retroreflective_material_response.description", english_text: "Bounded empirical retroreflection lobe centered on the incident light direction.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.retroreflective_material_response.notes", english_text: "Directions point away from the surface. Linear RGB where applicable. No persistent state or full light transport.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.retroreflective_material_response.uses", english_text: "Reusable analytical material shading.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.rgb_beer_lambert_transmittance.description", english_text: "Applies independent exponential absorption to RGB channels.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.rgb_beer_lambert_transmittance.notes", english_text: "Nonnegative density, distance and extinction. Optical depth is capped at 80. Incident HDR color is not clamped.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.rgb_beer_lambert_transmittance.uses", english_text: "Colored glass, fog and wavelength-dependent attenuation.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.two_tone_gooch_shading.description", english_text: "Illustrative warm-to-cool shading with optional specular accent.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.two_tone_gooch_shading.notes", english_text: "Linear RGB where applicable; directions point away from the surface. No full light transport.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.two_tone_gooch_shading.uses", english_text: "Analytical stateless lighting and artistic shading.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.velvet_fabric_sheen_response.description", english_text: "Artistic grazing-angle fabric sheen with retro-facing half-vector distribution.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.velvet_fabric_sheen_response.notes", english_text: "Linear RGB where applicable; directions point away from the surface. No full light transport.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.velvet_fabric_sheen_response.uses", english_text: "Analytical stateless lighting and artistic shading.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.ward_anisotropic_specular_response.description", english_text: "Ward exponential anisotropic BRDF, distinct from GGX long-tailed distribution.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.ward_anisotropic_specular_response.notes", english_text: "Linear RGB where applicable; directions point away from the surface. No full light transport.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.lighting.ward_anisotropic_specular_response.uses", english_text: "Analytical stateless lighting and artistic shading.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.noise.triangular_lattice_field.description", english_text: "Continuous piecewise-linear value field interpolated over equilateral triangular cells.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.noise.triangular_lattice_field.notes", english_text: "Independent equilateral lattice implementation. Seed is converted to a nonnegative integer; changing it changes vertex values.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.noise.triangular_lattice_field.uses", english_text: "Faceted terrain height fields, low-poly textures, and deterministic geometric variation.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.patterns.hexagonal_grid_pattern.description", english_text: "Builds hexagonal outline, filled-cell and center-spot masks from a cell-local position.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.patterns.hexagonal_grid_pattern.notes", english_text: "Connect Local Position from Hexagonal Grid Coordinates 2D. Use the same Cell Radius in both modules. Outline Width and Edge Softness are world-space distances. Outputs are scalar masks in [0,1]. Boundary Distance is the signed supporting-plane margin (not exact Euclidean distance outside corners). Normalized Radius is unbounded outside the cell. Sector zero begins at 30 degrees; origin returns zero.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.patterns.hexagonal_grid_pattern.uses", english_text: "Honeycomb outlines, glowing cell centers and six-sided decorative masks.", translator_context: "Maker official module metadata: uses." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.test.universal_test.description", english_text: "Universal diagnostic module with adjustable sampling and independent callable 2D/3D producers.", translator_context: "Maker official module metadata: description." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.test.universal_test.notes", english_text: "X/Y/Z and UV X/Y parameters are adjustable. Callable 2D/3D inputs are optional and default to a deterministic radial/circular field. The preview prioritizes Field 3D, Field 2D, then the original diagnostic inputs. Position Reference uses configured sample position rather than screen coordinates. Callable producer outputs are independent: 2D evaluates length(p)-1.0; 3D evaluates length(p)-1.0. Output Color is the bottom connector.", translator_context: "Maker official module metadata: notes." },
    FactoryTranslationKey { key: "maker.metadata.screenshaver.test.universal_test.uses", english_text: "Use position reference to test normal estimation, or connect callable Field 2D / Field 3D outputs to other diagnostic instances for deterministic field sampling.", translator_context: "Maker official module metadata: uses." },
];
