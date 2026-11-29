// Spanish (United States) factory translations for Screenshaver.

use super::FactoryTranslation;

pub(crate) const TRANSLATIONS: &[FactoryTranslation] = &[
    FactoryTranslation { locale: "es-US", key: "maker.module_library", translated_text: "Biblioteca de módulos" },
    FactoryTranslation { locale: "es-US", key: "maker.shader_discovery", translated_text: "Descubrimiento de shaders" },
    FactoryTranslation { locale: "es-US", key: "maker.live_preview", translated_text: "Vista previa del shader en vivo" },
    FactoryTranslation { locale: "es-US", key: "maker.node_graph", translated_text: "Grafo de nodos" },
    FactoryTranslation { locale: "es-US", key: "language.tab", translated_text: "Idioma" },
    FactoryTranslation { locale: "es-US", key: "language.help", translated_text: "Seleccione un idioma de interfaz. Confirme la vista previa en 20 segundos para guardarlo." },
    FactoryTranslation { locale: "es-US", key: "language.confirm", translated_text: "¿Conservar este idioma de interfaz?" },
    FactoryTranslation { locale: "es-US", key: "language.revert_in", translated_text: "Reversión automática en segundos" },
    FactoryTranslation { locale: "es-US", key: "language.keep", translated_text: "Conservar idioma" },
    FactoryTranslation { locale: "es-US", key: "language.revert", translated_text: "Revertir" },
    FactoryTranslation { locale: "es-US", key: "lyrics.no_translation", translated_text: "Sin traducción" },
    FactoryTranslation { locale: "es-US", key: "lyrics.translation_language", translated_text: "Idioma de traducción" },
    FactoryTranslation { locale: "es-US", key: "lyrics.show_original", translated_text: "Mostrar la letra original junto a la traducción" },
    FactoryTranslation {
        locale: "es-US",
        key: "target.screensaver",
        translated_text: "Protector de pantalla",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "target.wallpaper",
        translated_text: "Fondo de pantalla",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "warning.desktop_icon_compatibility_title",
        translated_text: "Advertencia de compatibilidad de iconos del escritorio",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "warning.screen_locking_unavailable_title",
        translated_text: "Bloqueo de pantalla no disponible",
    },


    FactoryTranslation {
        locale: "es-US",
        key: "backup.created",
        translated_text: "Copia de seguridad creada: {path}",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "backup.directory_create_failed",
        translated_text: "No se pudo crear el directorio de copias de seguridad de Screenshaver '{path}': {error}",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "backup.configuration_unavailable",
        translated_text: "La configuración de copias de seguridad no está disponible: {error}",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "backup.heading",
        translated_text: "Copias de seguridad completas",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "backup.schedule_prefix",
        translated_text: "Crear copias de seguridad completas de Screenshaver cada",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "backup.days",
        translated_text: "días",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "backup.configuration_saved",
        translated_text: "Configuración de copias de seguridad guardada.",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "backup.last_reference",
        translated_text: "Referencia de la última copia de seguridad: {reference}",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "backup.folder",
        translated_text: "Carpeta de copias de seguridad: {path}",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "backup.now",
        translated_text: "Crear copia ahora",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "backup.creating",
        translated_text: "Creando copia de seguridad completa de Screenshaver...",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "backup.failed",
        translated_text: "Error al crear la copia de seguridad: {error}",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore",
        translated_text: "Restaurar desde copia de seguridad",
    },



// Restore from Backup.
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.archive_open_failed",
        translated_text: "No se pudo abrir el archivo de copia de seguridad '{path}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.cancel",
        translated_text: "Cancelar restauración",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.cancelled",
        translated_text: "Restauración cancelada. No se modificó ningún archivo activo de Screenshaver.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.configuration_directory_prepare_failed",
        translated_text: "No se pudo preparar el directorio de configuración de Screenshaver '{path}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.confirm",
        translated_text: "Confirmar restauración",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.confirmation_explanation",
        translated_text: "La copia de seguridad seleccionada superó la verificación. Al confirmar, se reemplazarán la base de datos actual de Screenshaver y los shaders administrados. Antes del cambio se creará una copia de reversión verificada de la instalación actual.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.copy_failed",
        translated_text: "No se pudo copiar '{source}' a '{destination}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.database_cutover_begin_failed",
        translated_text: "No se pudo iniciar el cambio de la base de datos para la restauración: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.database_cutover_prepare_failed",
        translated_text: "No se pudo preparar la base de datos restaurada para el cambio: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.database_install_failed_retained",
        translated_text: "No se pudo instalar la base de datos restaurada; se conservó la base de datos original: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.database_open_failed",
        translated_text: "No se pudo abrir la base de datos de restauración '{path}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.database_rollback_failed",
        translated_text: "No se pudo restaurar la base de datos previa a la restauración: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.directory_create_failed",
        translated_text: "No se pudo crear el directorio de restauración '{path}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.directory_entry_read_failed",
        translated_text: "No se pudo leer una entrada del directorio '{path}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.directory_enumerate_failed",
        translated_text: "No se pudo enumerar '{path}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.duplicate_member",
        translated_text: "El archivo de copia de seguridad contiene el elemento duplicado '{member}'; se rechazó la restauración",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.entry_inspect_failed",
        translated_text: "No se pudo inspeccionar '{path}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.export_not_backup",
        translated_text: "El archivo de Screenshaver seleccionado es una exportación, no una copia de seguridad completa",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.failed",
        translated_text: "Error al restaurar la copia de seguridad: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.failed_database_preserve_failed",
        translated_text: "No se pudo conservar la base de datos restaurada que falló: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.failed_shader_directory_preserve_failed",
        translated_text: "No se pudo conservar el directorio de shaders restaurado que falló: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.final_validation_and_rollback_failed",
        translated_text: "La base de datos restaurada no superó la validación final: {error}. La reversión automática también falló: {rollback_error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.final_validation_failed_rolled_back",
        translated_text: "La base de datos restaurada no superó la validación final; se restauró el estado previo: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.installing",
        translated_text: "Instalando la copia de seguridad verificada de Screenshaver...",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.invalid_managed_shader_member",
        translated_text: "La copia de seguridad contiene un elemento de shader administrado no válido '{member}'",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.live_database_missing",
        translated_text: "La base de datos activa '{path}' no existe; se rechazó la restauración",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.managed_shader_stage_failed",
        translated_text: "No se pudo preparar el shader administrado '{filename}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.manifest_member_missing",
        translated_text: "El manifiesto de la copia de seguridad hace referencia al elemento ausente '{member}'",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.manifest_parse_failed",
        translated_text: "No se pudo analizar el manifiesto de la copia de seguridad: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.member_sha256_failed",
        translated_text: "El elemento '{member}' de la copia de seguridad no superó la verificación SHA-256",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.package_sha256_failed",
        translated_text: "La copia de seguridad no superó la verificación SHA-256 del paquete",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.path_remove_failed",
        translated_text: "No se pudo eliminar '{path}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.ready_to_install",
        translated_text: "La restauración está lista para instalarse",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.rollback_directory_create_failed",
        translated_text: "No se pudo crear el directorio de reversión de la restauración: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.rollback_snapshot_create_failed",
        translated_text: "No se pudo crear la instantánea de base de datos previa a la restauración '{path}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.schema_mismatch",
        translated_text: "El manifiesto de la copia de seguridad indica el esquema de base de datos {manifest_schema}, pero la base de datos preparada indica el esquema {database_schema}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.selected_backup",
        translated_text: "Copia de seguridad: {path}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.shader_cutover_begin_failed",
        translated_text: "No se pudo iniciar la restauración de shaders administrados; se restauró la base de datos original: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.shader_install_and_rollback_failed",
        translated_text: "No se pudieron instalar los shaders administrados restaurados: {error}. La reversión automática también falló: {rollback_error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.shader_install_failed_rolled_back",
        translated_text: "No se pudieron instalar los shaders administrados restaurados; se restauró el estado previo: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.snapshot_missing_from_manifest",
        translated_text: "El manifiesto de la copia de seguridad no identifica una instantánea de la base de datos",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.snapshot_payload_missing",
        translated_text: "La copia de seguridad no contiene la instantánea de base de datos declarada",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.staged_database_write_failed",
        translated_text: "No se pudo escribir la base de datos de restauración preparada '{path}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.staged_shader_directory_create_failed",
        translated_text: "No se pudo crear el directorio preparado de shaders administrados '{path}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.staged_successfully",
        translated_text: "Copia de seguridad verificada y preparada correctamente: {archive} | creada {created} | Screenshaver {version} | esquema de base de datos {source_schema} -> {staged_schema} | shaders administrados {shader_count} | preparación {staging}. No se modificó ningún archivo activo de Screenshaver.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.staging_create_failed",
        translated_text: "No se pudo crear el directorio de preparación de restauración '{path}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.staging_failed",
        translated_text: "Error al preparar la restauración de la copia de seguridad: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.stale_staging_remove_failed",
        translated_text: "No se pudo eliminar el directorio obsoleto de preparación de restauración '{path}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.success",
        translated_text: "Copia de seguridad restaurada correctamente. La base de datos y los shaders administrados restaurados superaron la validación final. Cierre el Administrador de efectos para que Screenshaver pueda volver a cargar la configuración restaurada.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.unsafe_member",
        translated_text: "El archivo de copia de seguridad contiene una ruta de elemento no segura '{member}'; se rechazó la restauración",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.unsupported_filesystem_entry",
        translated_text: "La restauración se negó a copiar la entrada del sistema de archivos no compatible '{path}'",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.unsupported_format",
        translated_text: "Formato de copia de seguridad de Screenshaver no compatible '{format}' versión {version}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.unsupported_snapshot_path",
        translated_text: "El manifiesto de la copia de seguridad contiene una ruta de instantánea de base de datos no compatible '{path}'",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.zip_member_inspect_failed",
        translated_text: "No se pudo inspeccionar el elemento {index} del ZIP de copia de seguridad: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.zip_member_read_failed",
        translated_text: "No se pudo leer el elemento '{member}' del ZIP de copia de seguridad: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "backup.restore.zip_read_failed",
        translated_text: "No se pudo leer el archivo ZIP de copia de seguridad: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "database.restore.historical_staged_replace_failed",
        translated_text: "No se pudo reemplazar la base de datos histórica de restauración preparada '{path}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "database.restore.reconstructed_promote_failed",
        translated_text: "No se pudo promover la base de datos de restauración preparada reconstruida de '{source}' a '{destination}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "database.restore.reconstruction_failed",
        translated_text: "Falló la reconstrucción de la base de datos de restauración preparada del esquema {source_schema} al esquema {destination_schema}: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "database.restore.reconstruction_validation_failed",
        translated_text: "La base de datos de restauración preparada reconstruida desde el esquema {source_schema} no superó la validación: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "database.restore.staged_database_missing",
        translated_text: "No se pudo preparar la base de datos de restauración porque '{path}' no existe",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "tab.appearance",
        translated_text: "Apariencia",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "tab.rendering",
        translated_text: "Renderizado",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "tab.lyrics",
        translated_text: "Letras",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "tab.data_io",
        translated_text: "Datos E/S",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "config.unavailable",
        translated_text: "La configuración no está disponible.",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "config.save",
        translated_text: "Guardar configuración",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "config.saving",
        translated_text: "Guardando configuración...",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "common.cancel",
        translated_text: "Cancelar",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "config.discarded",
        translated_text: "Cambios de configuración descartados.",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "data_io.heading",
        translated_text: "Datos E/S",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "data_io.description",
        translated_text: "Cree copias de seguridad de recuperación o importe y exporte datos portátiles de Screenshaver.",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "data_io.portable_data",
        translated_text: "Datos portátiles",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "data_io.import",
        translated_text: "Importar...",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "data_io.export",
        translated_text: "Exportar...",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "appearance.heading",
        translated_text: "Valores predeterminados de apariencia",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "appearance.show_splash",
        translated_text: "Mostrar pantalla de presentación",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "appearance.screensaver_subtitles",
        translated_text: "Subtítulos del protector de pantalla",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "appearance.subtitle_placement",
        translated_text: "Ubicación de subtítulos:",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "appearance.wallpaper_notifications",
        translated_text: "Notificaciones del fondo de pantalla",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "placement.top_left",
        translated_text: "Arriba a la izquierda",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "placement.top_center",
        translated_text: "Arriba al centro",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "placement.top_right",
        translated_text: "Arriba a la derecha",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "placement.bottom_left",
        translated_text: "Abajo a la izquierda",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "placement.bottom_center",
        translated_text: "Abajo al centro",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "placement.bottom_right",
        translated_text: "Abajo a la derecha",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "target.screensaver_settings",
        translated_text: "Configuración y valores predeterminados del protector de pantalla",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "target.wallpaper_settings",
        translated_text: "Configuración y valores predeterminados del fondo de pantalla",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "common.enabled",
        translated_text: "Habilitado",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "target.display_format",
        translated_text: "Formato de visualización:",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "target.display_format_help",
        translated_text: "Selecciona si el fondo de pantalla se presenta a pantalla completa o en una ventana normal administrada por el escritorio.",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "target.full_screen",
        translated_text: "Pantalla completa",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "target.windowshader",
        translated_text: "Windowshader",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "target.mode",
        translated_text: "Modo:",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "mode.ordered",
        translated_text: "Ordenado",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "mode.random",
        translated_text: "Aleatorio",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "mode.single",
        translated_text: "Único",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "mode.playlist",
        translated_text: "Lista de reproducción",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "target.policy",
        translated_text: "Política:",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "target.select_policy",
        translated_text: "<seleccionar política>",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "target.single_policy_selected",
        translated_text: "Política única de {target} seleccionada: {name}.",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "target.no_eligible_policies",
        translated_text: "No hay políticas elegibles",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "target.playlist",
        translated_text: "Lista de reproducción:",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "target.select_playlist",
        translated_text: "<seleccionar lista de reproducción>",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "target.no_playlists",
        translated_text: "No hay listas de reproducción disponibles",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "target.playlist_selected",
        translated_text: "Lista de reproducción de {target} seleccionada: {name}.",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "target.playlists_unavailable",
        translated_text: "No se pudieron cargar las listas de reproducción",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "target.interval",
        translated_text: "Intervalo:",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "unit.seconds_lower",
        translated_text: "segundos",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "target.idle_timeout",
        translated_text: "Tiempo de inactividad:",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "unit.seconds",
        translated_text: "Segundos",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "unit.minutes",
        translated_text: "Minutos",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "unit.hours",
        translated_text: "Horas",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "target.animation_speed",
        translated_text: "Velocidad de animación:",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "target.texture",
        translated_text: "Textura:",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "common.random",
        translated_text: "Aleatorio",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "target.texture_catalog_unavailable",
        translated_text: "Catálogo de texturas no disponible",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "target.texture_choices_failed",
        translated_text: "No se pudieron cargar las opciones de textura: {error}",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "target.palette",
        translated_text: "Paleta:",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "target.texture_primitives",
        translated_text: "Primitivas de textura:",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "target.single_policy_required",
        translated_text: "Seleccione una política de shader para el modo de visualización Único de {target}.",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "lyrics.heading",
        translated_text: "Letras",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "lyrics.display",
        translated_text: "Mostrar letras sincronizadas de canciones (solo windowshader)",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "lyrics.display_help",
        translated_text: "Muestra letras sincronizadas de la canción que se está reproduciendo sobre el sombreador de ventana. Las letras se obtienen automáticamente cuando están disponibles.",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "rendering.heading",
        translated_text: "Valores predeterminados de renderizado",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "rendering.fps",
        translated_text: "FPS renderizados:",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "rendering.anti_aliasing",
        translated_text: "Antialiasing:",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "rendering.dithering",
        translated_text: "Tramado:",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "rendering.color_precision",
        translated_text: "Precisión de color:",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "rendering.render_scale",
        translated_text: "Escala de renderizado:",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "rendering.off",
        translated_text: "Desactivado",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "rendering.fxaa",
        translated_text: "FXAA",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "rendering.subtle",
        translated_text: "Sutil",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "rendering.auto",
        translated_text: "Automática",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "rendering.standard",
        translated_text: "Estándar",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "rendering.high",
        translated_text: "Alta",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "target.palette_unavailable",
        translated_text: "Paleta seleccionada no disponible",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "target.palette_choices_failed",
        translated_text: "No se pudieron cargar las opciones de la paleta seleccionada: {error}",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "target.palette_selected",
        translated_text: "Paleta predeterminada de {target} seleccionada: {name}.",
    },


    FactoryTranslation {
        locale: "es-US",
        key: "post.tab.visual_quality",
        translated_text: "Calidad visual",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.tab.image_transforms",
        translated_text: "Transformaciones de imagen",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.tab.audiovisual",
        translated_text: "Audiovisual",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.tab.audio_motion",
        translated_text: "Movimiento de audio",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.common.unchanged",
        translated_text: "Sin cambios",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.common.enabled",
        translated_text: "Habilitado",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.common.disabled",
        translated_text: "Deshabilitado",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.common.off",
        translated_text: "Desactivado",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.visual.anti_aliasing",
        translated_text: "Antialiasing:",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.visual.anti_aliasing_help",
        translated_text: "Controla el suavizado de bordes del shader renderizado.",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.visual.dithering",
        translated_text: "Tramado:",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.visual.dithering_help",
        translated_text: "Controla un tramado sutil para reducir las bandas de color visibles.",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.visual.subtle",
        translated_text: "Sutil",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.visual.color_precision",
        translated_text: "Precisión de color:",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.visual.color_precision_help",
        translated_text: "Selecciona la precisión de color utilizada por el posprocesamiento.",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.visual.automatic",
        translated_text: "Automática",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.visual.standard_precision",
        translated_text: "Precisión estándar",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.visual.high_precision",
        translated_text: "Alta precisión",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.transform.invert_colors",
        translated_text: "Invertir colores",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.transform.invert_colors_help",
        translated_text: "Invierte los colores finales renderizados.",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.transform.flip_horizontal",
        translated_text: "Voltear horizontalmente",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.transform.flip_horizontal_help",
        translated_text: "Refleja horizontalmente la imagen final.",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.transform.flip_vertical",
        translated_text: "Voltear verticalmente",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.transform.flip_vertical_help",
        translated_text: "Refleja verticalmente la imagen final.",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.transform.hue_rotation",
        translated_text: "Rotación de tono:",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.transform.hue_rotation_help",
        translated_text: "Rota los colores mostrados del shader alrededor del círculo cromático.",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.audio.effect",
        translated_text: "Efecto audiovisual:",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.audio.effect_help",
        translated_text: "Selecciona el efecto de posprocesamiento controlado por audio: Desactivado, Resplandor de audio, Resplandor espectral o Resplandor de sonoridad.",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.audio.audio_bloom",
        translated_text: "Resplandor de audio",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.audio.spectral_bloom",
        translated_text: "Resplandor espectral",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.audio.loudness_bloom",
        translated_text: "Resplandor de sonoridad",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.audio.bloom_intensity",
        translated_text: "Intensidad de bloom:",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.audio.bloom_intensity_help",
        translated_text: "Controla la intensidad del modo de resplandor seleccionado.",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.audio.bloom_saturation",
        translated_text: "Saturación de bloom:",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.audio.bloom_saturation_help",
        translated_text: "Aumenta la saturación de color del bloom desde el nivel neutro 1.0 hasta 2.0 sin cambiar los colores mostrados del shader.",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.audio.bloom_threshold",
        translated_text: "Umbral de bloom:",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.audio.bloom_threshold_help",
        translated_text: "Controla el umbral de brillo utilizado para extraer el resplandor.",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.audio.frequency_rotation",
        translated_text: "Rotación de frecuencia:",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.audio.frequency_rotation_help",
        translated_text: "Rota la asignación de frecuencia a color de audio/espectral. Se deshabilita para Resplandor de sonoridad.",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.audio.invert_frequency",
        translated_text: "Invertir asignación de frecuencia",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.audio.invert_frequency_help",
        translated_text: "Invierte la asignación de frecuencia-color de baja a alta de audio/espectral. Se deshabilita para Resplandor de sonoridad.",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.motion.effect",
        translated_text: "Efecto de movimiento de audio:",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.motion.effect_help",
        translated_text: "Selecciona un efecto de movimiento de fotograma completo controlado por audio. Altavoz de graves infernal utiliza la sincronización vocal de LRCMUX para el movimiento de cono inverso. Deformación espejo FFT utiliza una traza FFT reflejada de 48 canales. Hélice polar utiliza la misma respuesta FFT de 48 canales en una deformación radial giratoria.",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.motion.woofer",
        translated_text: "Altavoz de graves infernal",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.motion.fft_mirror",
        translated_text: "Deformación espejo FFT",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.motion.polar_propeller",
        translated_text: "Hélice polar",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.bulk.exclude",
        translated_text: "Haga clic para excluir este valor de la edición masiva",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "post.bulk.include",
        translated_text: "Haga clic para incluir este valor en la edición masiva",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.window_title",
        translated_text: "Exportar datos de Screenshaver",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.stage.select_focus",
        translated_text: "Seleccionar enfoque de exportación",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.stage.select_data",
        translated_text: "Seleccionar datos",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.destination",
        translated_text: "Destino",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.review_confirm",
        translated_text: "Revisar y confirmar",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.results",
        translated_text: "Resultados",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.policies",
        translated_text: "Políticas",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.shaders",
        translated_text: "Shaders",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.playlists",
        translated_text: "Listas de reproducción",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.select_policies",
        translated_text: "Seleccionar políticas",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.select_shaders",
        translated_text: "Seleccionar shaders",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.select_playlists",
        translated_text: "Seleccionar listas de reproducción",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.focus",
        translated_text: "Enfoque de exportación:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.focus_heading",
        translated_text: "Enfoque de exportación",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.focus_help",
        translated_text: "Seleccione el tipo de datos de Screenshaver que determinará el contenido de esta exportación. Políticas le permite elegir políticas e incluye automáticamente los shaders requeridos y las listas de reproducción relacionadas. Shaders le permite elegir shaders e incluye automáticamente sus políticas y listas de reproducción asociadas. Listas de reproducción le permite elegir listas de reproducción e incluye automáticamente sus políticas miembro y los shaders requeridos. Los elementos incluidos automáticamente son de solo lectura.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.destination_help",
        translated_text: "Elija el directorio donde se creará el archivo portátil de exportación de Screenshaver.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.select_all",
        translated_text: "Seleccionar todo",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.clear_all",
        translated_text: "Borrar selección",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.selected_count",
        translated_text: "{selected} de {total} seleccionados",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.policies_included",
        translated_text: "Políticas incluidas ({count})",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.shaders_included",
        translated_text: "Shaders incluidos ({count})",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.playlists_included",
        translated_text: "Listas de reproducción incluidas ({count})",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.resolve_failed",
        translated_text: "No se pudieron resolver las políticas efectivas de exportación: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.policies_resolved",
        translated_text: "{count} políticas incluidas resueltas y validadas para la exportación portátil.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.select_at_least_one",
        translated_text: "Seleccione al menos un elemento de {type} para continuar.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.destination_folder",
        translated_text: "Carpeta de destino:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.browse",
        translated_text: "Examinar...",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.filename",
        translated_text: "Nombre del archivo de exportación:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.filename_invalid",
        translated_text: "Introduzca un nombre de archivo sin separadores de directorio.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.filename_exists",
        translated_text: "Ese nombre de archivo ya existe. La exportación usará: {filename}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.contents",
        translated_text: "Contenido de la exportación",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.policies_colon",
        translated_text: "Políticas:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.shaders_colon",
        translated_text: "Shaders:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.playlists_colon",
        translated_text: "Listas de reproducción:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.format_name",
        translated_text: "Formato de exportación Screenshaver 1",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.format",
        translated_text: "Formato de exportación",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.review_safety",
        translated_text: "No se modificará ninguna configuración de Screenshaver. La exportación crea una copia portátil de los elementos mostrados arriba.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.export_colon",
        translated_text: "Exportación:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.passed",
        translated_text: "CORRECTA",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.failed",
        translated_text: "FALLIDA",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.archive",
        translated_text: "Archivo: {path}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.result_counts",
        translated_text: "Políticas: {policies}    Shaders: {shaders}    Listas de reproducción: {playlists}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.no_archive_installed",
        translated_text: "No se instaló ningún archivo de exportación completado.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.not_run",
        translated_text: "La exportación no se ha ejecutado.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.back",
        translated_text: "< Atrás",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.action",
        translated_text: "Exportar",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.next",
        translated_text: "Siguiente >",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.finish",
        translated_text: "Finalizar",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.window_title",
        translated_text: "Importar datos de Screenshaver",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.stage.select_archive",
        translated_text: "Seleccionar archivo",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.stage.inspect_archive",
        translated_text: "Inspeccionar archivo",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.stage.resolve_conflicts",
        translated_text: "Resolver conflictos",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.review_confirm",
        translated_text: "Revisar y confirmar",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.results",
        translated_text: "Resultados",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.select_archive_help",
        translated_text: "Seleccione un archivo de exportación de Screenshaver para inspeccionarlo. En esta etapa no se modificará ningún dato de Screenshaver.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.archive_colon",
        translated_text: "Archivo:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.archive_ready",
        translated_text: "El archivo está listo para una inspección de solo lectura.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.no_archive_selected",
        translated_text: "No se ha seleccionado ningún archivo.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.inspection_not_run",
        translated_text: "La inspección del archivo no se ha ejecutado.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.archive_inspection_colon",
        translated_text: "Inspección del archivo:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.pass",
        translated_text: "CORRECTO",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.fail",
        translated_text: "FALLO",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.export_format_colon",
        translated_text: "Formato de exportación:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.source_screenshaver_colon",
        translated_text: "Screenshaver de origen:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.source_db_schema_colon",
        translated_text: "Esquema de BD de origen:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.inspection_read_only",
        translated_text: "La inspección es de solo lectura. No se ha realizado ningún cambio en Screenshaver.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.browse",
        translated_text: "Examinar...",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.archive_inspection_status",
        translated_text: "Inspección del archivo: {status}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.passed",
        translated_text: "SUPERADA",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.failed_status",
        translated_text: "FALLIDA",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.export_focus_colon",
        translated_text: "Enfoque de exportación:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.stage.select_contents",
        translated_text: "Seleccionar contenido para importar",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.package_objects_selected",
        translated_text: "{count} objetos del paquete seleccionados automáticamente",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.policies",
        translated_text: "Políticas",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.policy_requires_shader",
        translated_text: "[{target}] — requiere el ID de sombreador del paquete {id}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.shaders",
        translated_text: "Sombreadores",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.package_id",
        translated_text: "ID del paquete {id}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.member_count",
        translated_text: "{count} miembros",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.shaders_colon",
        translated_text: "Sombreadores:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.policies_colon",
        translated_text: "Políticas:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.playlists_colon",
        translated_text: "Listas de reproducción:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.back",
        translated_text: "< Atrás",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.next",
        translated_text: "Siguiente >",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.byte_count",
        translated_text: "{count} bytes",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.zip_summary",
        translated_text: "{entries} entradas; {bytes} bytes expandidos",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.object_type.shader",
        translated_text: "Sombreador",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.object_type.policy",
        translated_text: "Política",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.object_type.playlist",
        translated_text: "Lista de reproducción",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.object_type.receiving_installation",
        translated_text: "Instalación de destino",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.conflict.new",
        translated_text: "NUEVO",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.conflict.duplicate",
        translated_text: "DUPLICADO",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.conflict.conflict",
        translated_text: "CONFLICTO",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.conflict_help",
        translated_text: "La importación es aditiva y no destructiva. Los conflictos de nombre reales se resuelven automáticamente cambiando el nombre del objeto importado; los objetos existentes nunca se modifican ni se descartan.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.conflict_not_run",
        translated_text: "La detección de conflictos no se ha ejecutado.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.conflict_counts",
        translated_text: "{new} nuevos, {duplicates} duplicados, {conflicts} conflictos",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.automatic_rename",
        translated_text: "Resolución automática: Cambiar nombre → {name}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.rename_blocked",
        translated_text: "No se pudo generar un cambio de nombre automático; la importación está bloqueada.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.proposed_dependency_plan",
        translated_text: "Plan de dependencias propuesto",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.dependencies_resolved",
        translated_text: "Todos los objetos y dependencias del paquete tienen destinos deterministas.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.conflict_read_only",
        translated_text: "Este informe es de solo lectura. No se ha modificado ninguna fila de la base de datos ni ningún archivo de shader.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.keep_existing",
        translated_text: "Conservar {type} existente ID {id}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.import_new",
        translated_text: "Importar nuevo {type}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.unresolved_conflict",
        translated_text: "Conflicto sin resolver",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.review_ready",
        translated_text: "Screenshaver está listo para aplicar a esta instalación el paquete validado con sus dependencias resueltas.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.no_validated_package",
        translated_text: "No hay ningún paquete validado disponible.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.conflict_unavailable",
        translated_text: "La detección de conflictos no está disponible.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.before_import",
        translated_text: "Antes de importar",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.backup_before_changes",
        translated_text: "Screenshaver creará y verificará una copia de seguridad permanente con marca de tiempo de screenshaver.db antes de realizar cambios persistentes.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.behavior",
        translated_text: "Comportamiento de la importación",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.behavior_detail",
        translated_text: "Los archivos de shader nuevos y renombrados automáticamente se instalarán en la carpeta administrada de shaders, las políticas se restaurarán con sus ajustes de renderizado exportados y las listas de reproducción se reconstruirán en orden canónico. Los objetos existentes nunca se modifican. Los objetos duplicados realmente idénticos son reutilizados por las dependencias importadas.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.toml_unchanged",
        translated_text: "screenshaver.toml no se modificará.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.no_result",
        translated_text: "No hay ningún resultado de importación disponible.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.completed",
        translated_text: "La importación se completó correctamente.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.failed",
        translated_text: "La importación falló.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.playlist_memberships_colon",
        translated_text: "Membresías de listas de reproducción:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.shaders_created_colon",
        translated_text: "Shaders creados:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.policies_created_colon",
        translated_text: "Políticas creadas:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.playlists_created_colon",
        translated_text: "Listas de reproducción creadas:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.memberships_created_colon",
        translated_text: "Membresías creadas:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.preimport_backup",
        translated_text: "Copia de seguridad de la base de datos previa a la importación:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.close",
        translated_text: "Cerrar",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.action",
        translated_text: "Importar",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.shader_identical_same_name",
        translated_text: "Ya hay contenido de shader idéntico instalado con el mismo nombre de archivo.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.shader_identical_other_name",
        translated_text: "Ya hay contenido de shader idéntico instalado como '{name}'; se conservará el shader físico existente.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.shader_name_content_conflict",
        translated_text: "El nombre de archivo ya existe en el inventario administrado de shaders, pero su contenido difiere del shader importado.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.shader_new",
        translated_text: "Ningún shader instalado tiene este contenido ni este nombre de archivo administrado.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.policy_new",
        translated_text: "No existe ninguna política {target} con este nombre de política.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.policy_duplicate",
        translated_text: "Una política existente tiene el mismo destino, contenido de shader y configuración de renderizado.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.policy_conflict",
        translated_text: "El nombre de política ya existe para este destino, pero su shader o configuración de renderizado difiere.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.policy_multiple_match",
        translated_text: "Más de una política receptora coincide inesperadamente con este nombre de política y destino.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.playlist_new",
        translated_text: "Ninguna lista de reproducción receptora tiene este nombre.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.playlist_duplicate",
        translated_text: "Una lista de reproducción existente tiene la misma descripción y las mismas políticas resueltas en el mismo orden canónico.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.playlist_conflict",
        translated_text: "El nombre de la lista de reproducción ya existe, pero su descripción o membresía resuelta difiere.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.archive_file",
        translated_text: "Archivo de exportación",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.archive_size",
        translated_text: "Tamaño del archivo",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.zip_container",
        translated_text: "Contenedor ZIP",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.zip_entry_count",
        translated_text: "Cantidad de entradas ZIP",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.zip_entry_access",
        translated_text: "Acceso a entrada ZIP",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.resource_limits",
        translated_text: "Límites de recursos del archivo",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.member_read",
        translated_text: "Lectura de miembro del archivo",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.unique_names",
        translated_text: "Nombres únicos en el archivo",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.archive_paths",
        translated_text: "Rutas del archivo",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.entry_types",
        translated_text: "Tipos de entrada del archivo",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.manifest",
        translated_text: "Manifiesto",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.export_schema",
        translated_text: "Esquema de exportación",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.format_identifier",
        translated_text: "Identificador de formato",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.shader_metadata_structure",
        translated_text: "Estructura de metadatos de shaders",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.shader_archive_paths",
        translated_text: "Rutas de shaders en el archivo",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.package_structure",
        translated_text: "Estructura del paquete",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.missing_content",
        translated_text: "Contenido faltante del archivo",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.unexpected_content",
        translated_text: "Contenido inesperado del archivo",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.manifest_counts",
        translated_text: "Conteos del manifiesto",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.validated_package",
        translated_text: "Paquete validado",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.relationships",
        translated_text: "Relaciones del paquete",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.shader_payloads",
        translated_text: "Contenido de shaders",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.shader_integrity",
        translated_text: "Integridad de shaders",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.shader_encoding",
        translated_text: "Codificación del código de shaders",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.shader_payload_inspection",
        translated_text: "Inspección del contenido de shaders",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.package_sha256",
        translated_text: "SHA-256 del paquete",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.not_regular_file",
        translated_text: "La ruta seleccionada no es un archivo normal.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.resource_limit",
        translated_text: "La expansión del archivo o una entrada individual supera los límites de inspección.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.no_duplicate_names",
        translated_text: "No se detectaron nombres de miembros ZIP duplicados.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.safe_paths",
        translated_text: "No se detectaron rutas absolutas, de recorrido, con NUL ni con barras invertidas.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.safe_entry_types",
        translated_text: "No se detectaron enlaces simbólicos ni entradas de archivos especiales.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.manifest_missing",
        translated_text: "Falta el archivo obligatorio manifest.json.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.counts_match",
        translated_text: "Los conteos de políticas, shaders y listas de reproducción coinciden con los metadatos.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.counts_mismatch",
        translated_text: "Los conteos del manifiesto no coinciden con los metadatos analizados.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.integrity_record_missing",
        translated_text: "Falta el registro de integridad del manifiesto.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.sha_verified",
        translated_text: "SHA-256 verificado.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.sha_mismatch",
        translated_text: "El SHA-256 no coincide o el hash tiene un formato incorrecto.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.relationships_valid",
        translated_text: "Las referencias política→shader y lista de reproducción→política son estructuralmente válidas.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.all_shader_hashes_verified",
        translated_text: "Se verificaron todos los valores SHA-256 de los shaders.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.all_shader_utf8",
        translated_text: "El contenido de todos los shaders es texto UTF-8 válido.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.package_hash_malformed",
        translated_text: "El hash del paquete en el manifiesto tiene un formato incorrecto.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.package_fingerprint_verified",
        translated_text: "Se verificó la huella digital canónica del paquete.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.package_fingerprint_mismatch",
        translated_text: "La huella digital canónica del paquete no coincide con el manifiesto.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.access_archive",
        translated_text: "No se puede acceder al archivo: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.open_archive",
        translated_text: "No se puede abrir el archivo: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.invalid_zip",
        translated_text: "Archivo ZIP no válido: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.zip_entry_error",
        translated_text: "Entrada {index}: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.member_error",
        translated_text: "{name}: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.manifest_invalid",
        translated_text: "manifest.json no es válido: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.format_supported",
        translated_text: "El formato de exportación de Screenshaver {version} es compatible.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.shader_path_not_permitted",
        translated_text: "'{path}' no está permitido por el esquema de exportación.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.shader_files_present",
        translated_text: "Hay {count} archivos de shader declarados presentes.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.playlist_members",
        translated_text: "Miembros de listas de reproducción",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.metadata_title",
        translated_text: "Metadatos de {dataset}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.metadata_hash_title",
        translated_text: "Hash de metadatos de {dataset}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.structure_title",
        translated_text: "Estructura de {dataset}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.required_file_missing",
        translated_text: "Falta el archivo requerido '{file}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.manifest_integrity_missing",
        translated_text: "Falta el registro de integridad del manifiesto.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.sha256_verified",
        translated_text: "SHA-256 verificado.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.sha256_bad",
        translated_text: "El SHA-256 no coincide o el hash tiene un formato incorrecto.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.rows_header_verified",
        translated_text: "{rows} filas; encabezado del esquema verificado.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.required_members_exact",
        translated_text: "Todos los miembros requeridos están presentes y no se encontraron archivos inesperados.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.review_count",
        translated_text: "{new} para importar, {duplicates} idénticos ya presentes",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.package_members",
        translated_text: "Miembros del paquete",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.package_relationships",
        translated_text: "Relaciones del paquete",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.shader_source_encoding",
        translated_text: "Codificación del código fuente de shaders",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.no_duplicate_names",
        translated_text: "No se detectaron nombres duplicados de miembros ZIP.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.paths_safe",
        translated_text: "No se detectaron rutas absolutas, de recorrido, con NUL ni con barras invertidas.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.no_special_entries",
        translated_text: "No se detectaron enlaces simbólicos ni entradas de archivos especiales.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.manifest_missing",
        translated_text: "Falta el archivo requerido manifest.json.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.package_hash_verified",
        translated_text: "Huella digital canónica del paquete verificada.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.package_hash_mismatch",
        translated_text: "La huella digital canónica del paquete no coincide con el manifiesto.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.relationships_valid",
        translated_text: "Las referencias política→shader y lista de reproducción→política son estructuralmente válidas.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.all_shader_hashes_verified",
        translated_text: "Se verificaron todos los valores SHA-256 de los shaders.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.check.all_shader_utf8",
        translated_text: "El contenido de todos los shaders es texto UTF-8 válido.",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "import.dataset.playlists",
        translated_text: "Listas de reproducción",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.dataset.playlist_memberships",
        translated_text: "Membresías de listas de reproducción",
    },


    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.archive_bytes_exceed_limit",
        translated_text: "{actual} bytes supera el límite de inspección de {limit} bytes.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.archive_entries_exceed_limit",
        translated_text: "{actual} entradas supera el límite de {limit} entradas.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.manifest_schema_format_mismatch",
        translated_text: "Manifiesto '{manifest}'; esquema '{schema}'.",
    },


    FactoryTranslation {
        locale: "es-US",
        key: "import.contents_colon",
        translated_text: "Contenido:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.contents_counts",
        translated_text: "{policies} políticas, {shaders} shaders, {playlists} listas de reproducción, {memberships} membresías",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.automatic_resolution_rename",
        translated_text: "Resolución automática: Renombrar → {name}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.unresolved_rename_dependency_counts",
        translated_text: "No se pudieron generar {renames} cambio(s) de nombre por conflicto; quedan {dependencies} referencia(s) de dependencia sin resolver.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.blocked_counts",
        translated_text: "La importación está bloqueada: {conflicts} conflicto(s), {dependencies} referencia(s) de dependencia sin resolver.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.review_blocked_explanation",
        translated_text: "La revisión está disponible para inspección, pero Importar permanecerá deshabilitado si no se puede generar algún cambio de nombre determinista o destino de dependencia.",
    },


    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.local_timestamp_failed",
        translated_text: "No se pudo determinar la marca de tiempo local de importación: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.unique_import_name_failed",
        translated_text: "No se pudo generar un nombre importado único para '{name}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.no_deterministic_rename",
        translated_text: "{type} '{name}' no tiene un cambio de nombre importado determinista.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.missing_package_shader",
        translated_text: "Falta el shader del paquete.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.missing_package_policy",
        translated_text: "Falta la política del paquete.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.missing_package_playlist",
        translated_text: "Falta la lista de reproducción del paquete.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.conflict_discovery_unavailable",
        translated_text: "Detección de conflictos no disponible",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.conflict_database_open_failed",
        translated_text: "No se pudo abrir screenshaver.db para la detección de conflictos de solo lectura: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.shader_hash_prepare_failed",
        translated_text: "No se pudo preparar la búsqueda del hash del shader: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.shader_hash_query_failed",
        translated_text: "No se pudo consultar el hash del shader '{hash}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.shader_hash_decode_failed",
        translated_text: "No se pudo decodificar la búsqueda del hash del shader: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.shader_filename_check_failed",
        translated_text: "No se pudo comprobar el nombre de archivo del shader '{filename}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.policy_name_prepare_failed",
        translated_text: "No se pudo preparar la búsqueda de Nombre de política: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.policy_name_query_failed",
        translated_text: "No se pudo consultar el Nombre de política '{name}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.policy_name_decode_failed",
        translated_text: "No se pudo decodificar la búsqueda de Nombre de política: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.playlist_query_failed",
        translated_text: "No se pudo consultar la lista de reproducción '{name}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.playlist_member_prepare_failed",
        translated_text: "No se pudo preparar la búsqueda de miembros de la lista de reproducción: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.playlist_members_query_failed",
        translated_text: "No se pudieron consultar los miembros de la lista de reproducción: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.playlist_members_decode_failed",
        translated_text: "No se pudieron decodificar los miembros de la lista de reproducción: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.validated_policy_missing_field",
        translated_text: "A la política validada '{policy}' le falta '{field}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.invalid_number_in_field",
        translated_text: "Número no válido '{value}' en {field}.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.invalid_integer_in_field",
        translated_text: "Entero no válido '{value}' en {field}.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.invalid_boolean_in_field",
        translated_text: "Booleano no válido '{value}' en {field}.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.unsupported_policy_target",
        translated_text: "Destino de política importada no compatible '{target}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.receiving_defaults_texture_mode",
        translated_text: "Los valores predeterminados de {target} de la instalación receptora tienen un modo de textura no compatible '{mode}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.receiving_policy_texture_mode",
        translated_text: "La política receptora tiene un modo de textura no compatible '{mode}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.receiving_defaults_palette_mode",
        translated_text: "Los valores predeterminados de {target} de la instalación receptora tienen un modo de paleta no compatible '{mode}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.diag.receiving_policy_palette_mode",
        translated_text: "La política receptora tiene un modo de paleta no compatible '{mode}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.policy_with_id",
        translated_text: "Política {id}",
    },


    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.archive_reinspection_failed",
        translated_text: "El archivo ya no supera la inspección. No se realizaron cambios de importación.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.validated_package_unavailable",
        translated_text: "El paquete validado no está disponible.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.conflict_timestamp_unavailable",
        translated_text: "La marca de tiempo de conflictos de importación no está disponible. No se realizaron cambios de importación.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.destination_name_changed",
        translated_text: "La instalación receptora cambió después de Revisar: '{previous}' ya no es el nombre de destino determinista (ahora es '{current}'). No se realizaron cambios de importación.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.conflict_set_changed",
        translated_text: "La instalación receptora cambió después de Revisar y el conjunto de conflictos ya no es el mismo. No se realizaron cambios de importación.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.new_conflicts_discovered",
        translated_text: "La instalación receptora cambió después de Revisar y se detectaron nuevos conflictos. No se realizaron cambios de importación.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.conflict_resolution_stale",
        translated_text: "La resolución de conflictos de importación está incompleta o desactualizada: {error} No se realizaron cambios de importación.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.unresolved_conflicts",
        translated_text: "La detección de conflictos durante la ejecución encontró {count} conflicto(s) sin resolver:\\n\\n{details}\\n\\nNo se realizaron cambios de importación.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.policy_unresolved_destination",
        translated_text: "La política '{name}' (ID de paquete {id}) tiene un destino sin resolver.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.policy_unresolved_shader",
        translated_text: "La política '{name}' (ID de paquete {id}) requiere el ID de paquete de shader {shader_id} sin resolver.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.playlist_unresolved_destination",
        translated_text: "La lista de reproducción '{name}' (ID de paquete {id}) tiene un destino sin resolver.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.playlist_member_unresolved_policy",
        translated_text: "El miembro {position} '{policy}' de la lista de reproducción '{playlist}' requiere el ID de paquete de política {policy_id} sin resolver.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.unresolved_dependencies",
        translated_text: "La validación de dependencias durante la ejecución encontró {count} referencia(s) de dependencia sin resolver:\\n\\n{details}\\n\\nNo se realizaron cambios de importación.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.failed_database_restored",
        translated_text: "{error} Se restauró la base de datos anterior a la importación. Los archivos de shader recién instalados se eliminaron cuando fue posible.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.failed_restore_also_failed",
        translated_text: "{error} LA RESTAURACIÓN DE LA BASE DE DATOS TAMBIÉN FALLÓ: {restore_error}. La copia de seguridad verificada permanece en '{backup}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.backup_timestamp_failed",
        translated_text: "No se pudo determinar la marca de tiempo de la copia de seguridad anterior a la importación: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.backup_create_failed",
        translated_text: "No se pudo crear la copia de seguridad de la base de datos anterior a la importación '{path}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.backup_open_verify_failed",
        translated_text: "No se pudo abrir la copia de seguridad de la base de datos anterior a la importación para verificarla: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.backup_verify_failed",
        translated_text: "No se pudo verificar la copia de seguridad de la base de datos anterior a la importación: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.backup_integrity_failed",
        translated_text: "La copia de seguridad de la base de datos anterior a la importación no superó la verificación de integridad: {result}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.restore_copy_failed",
        translated_text: "No se pudo restaurar '{database}' desde '{backup}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.restored_database_open_failed",
        translated_text: "No se pudo abrir la base de datos restaurada: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.restored_database_verify_failed",
        translated_text: "No se pudo verificar la base de datos restaurada: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.restored_database_integrity_result",
        translated_text: "La comprobación integrity_check de la base de datos restaurada devolvió '{result}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.shader_directory_create_failed",
        translated_text: "No se pudo crear el directorio administrado de shaders '{path}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.archive_reopen_failed",
        translated_text: "No se pudo volver a abrir el archivo de importación: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.zip_reopen_failed",
        translated_text: "No se pudo volver a abrir el ZIP de importación: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.shader_overwrite_refused",
        translated_text: "Se rechaza sobrescribir el archivo de shader existente inesperado '{path}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.shader_payload_read_failed",
        translated_text: "No se pudo leer la carga útil del shader '{path}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.shader_changed_after_inspection",
        translated_text: "El shader '{filename}' cambió después de la inspección; SHA-256 ya no coincide.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.shader_install_failed",
        translated_text: "No se pudo instalar el shader '{path}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.shader_reconcile_failed",
        translated_text: "No se pudieron conciliar los archivos de shader importados: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.shader_registration_failed",
        translated_text: "El shader importado '{filename}' no se registró como se esperaba: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.transaction_begin_failed",
        translated_text: "No se pudo iniciar la transacción de base de datos de importación: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.policy_no_destination_shader",
        translated_text: "La política '{name}' no tiene un shader de destino resuelto.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.playlist_import_failed",
        translated_text: "No se pudo importar la lista de reproducción '{name}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.playlist_id_no_mapping",
        translated_text: "El ID de paquete de lista de reproducción {id} no tiene asignación de destino.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.policy_id_no_membership_mapping",
        translated_text: "El ID de paquete de política {id} no tiene asignación de destino para la membresía de la lista de reproducción.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.membership_restore_failed",
        translated_text: "No se pudo restaurar la membresía de la lista de reproducción en la posición {position}: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.transaction_commit_failed",
        translated_text: "No se pudo confirmar la transacción de base de datos de importación: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.success_detail",
        translated_text: "El paquete validado se importó correctamente. Los conflictos genuinos se conservaron de forma aditiva con nombres importados deterministas; los objetos existentes de la instalación receptora no se modificaron. Los duplicados verdaderamente idénticos se reutilizaron y las dependencias importadas se asignaron a sus identidades de destino. screenshaver.toml no se modificó.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.imported_policy_missing_field",
        translated_text: "A la política importada '{policy}' le falta '{field}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.invalid_policy_integer",
        translated_text: "Entero no válido '{value}' en el campo de política importada '{field}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.invalid_policy_number",
        translated_text: "Número no válido '{value}' en el campo de política importada '{field}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.invalid_policy_boolean",
        translated_text: "Booleano no válido '{value}' en el campo de política importada '{field}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.unsupported_texture_mode",
        translated_text: "Modo de textura importado no compatible '{mode}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.unsupported_palette_mode",
        translated_text: "Modo de paleta importado no compatible '{mode}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.unsupported_animation_speed_mode",
        translated_text: "Modo de velocidad de animación importado no compatible '{mode}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.policy_import_failed",
        translated_text: "No se pudo importar la política '{name}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.imported_name_length_invalid",
        translated_text: "El nombre importado debe contener entre 1 y 128 caracteres; se encontraron {length}.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.exec.imported_name_empty_key",
        translated_text: "El nombre importado produjo una clave de comparación vacía.",
    },


    FactoryTranslation {
        locale: "es-US",
        key: "import.validation.export_format_unsupported",
        translated_text: "El formato de exportación de Screenshaver {version} no es compatible con esta instalación.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.validation.export_schema_load_failed",
        translated_text: "No se pudo cargar el esquema de exportación {version}: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.validation.export_schema_version_mismatch",
        translated_text: "La versión del esquema de exportación no coincide con el archivo.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.validation.export_schema_integrity_unsupported",
        translated_text: "El esquema de exportación solicita un comportamiento de integridad no compatible.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.validation.export_schema_manifest_hashing",
        translated_text: "El esquema de exportación debe excluir su manifiesto del hash del paquete.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.validation.schema_metadata_undeclared",
        translated_text: "El archivo de metadatos del esquema '{file}' no está declarado en el archivo.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.validation.dataset_not_utf8",
        translated_text: "'{file}' no es UTF-8: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.validation.dataset_empty",
        translated_text: "'{file}' está vacío.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.validation.dataset_header_mismatch",
        translated_text: "El encabezado de '{file}' no coincide con el esquema de exportación.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.validation.dataset_row_error",
        translated_text: "'{file}' fila {row}: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.validation.dataset_column_count",
        translated_text: "La fila {row} de '{file}' tiene {actual} columnas; se requieren {required}.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.validation.tsv_trailing_escape",
        translated_text: "Secuencia de escape TSV incompleta al final.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.validation.tsv_escape_unsupported",
        translated_text: "Secuencia de escape TSV no compatible '\\{escape}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.validation.schema_dataset_missing_column",
        translated_text: "Al conjunto de datos del esquema '{file}' le falta la columna '{column}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.validation.duplicate_id",
        translated_text: "{label} {id} duplicado.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.validation.not_positive_integer",
        translated_text: "{label} '{value}' no es un entero positivo.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.validation.must_be_positive",
        translated_text: "{label} debe ser mayor que cero.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.validation.policy_missing_shader_id",
        translated_text: "La política hace referencia al shader_export_id {id} que falta.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.validation.membership_unresolved_id",
        translated_text: "La membresía de la lista de reproducción contiene un ID de paquete sin resolver.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.validation.playlist_duplicate_policy",
        translated_text: "La lista de reproducción {playlist} contiene la política {policy} más de una vez.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.validation.playlist_duplicate_position",
        translated_text: "La lista de reproducción {playlist} contiene la posición duplicada {position}.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.validation.shader_declared_twice",
        translated_text: "El shader '{path}' está declarado más de una vez.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.validation.shader_sha_malformed",
        translated_text: "El shader '{path}' tiene un SHA-256 con formato incorrecto.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.validation.declared_shader_missing",
        translated_text: "Falta el shader declarado '{path}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.validation.declared_shader_directory",
        translated_text: "El shader declarado '{path}' es un directorio.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.validation.shader_executable",
        translated_text: "El shader '{path}' está marcado como ejecutable.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.validation.shader_sha_failed",
        translated_text: "El shader '{path}' no superó la verificación SHA-256.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "import.validation.shader_not_utf8",
        translated_text: "El shader '{path}' no es texto UTF-8 válido.",
    },


    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_load_playlists_for_export_selection",
        translated_text: "No se pudieron cargar las listas de reproducción para la selección de exportación: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_load_schema",
        translated_text: "No se pudo cargar el Esquema de Exportación V1 de Screenshaver: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.schema_has_an_empty_format_identifier",
        translated_text: "El Esquema de Exportación V1 de Screenshaver tiene un identificador de formato vacío.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.schema_has_an_invalid_format_version",
        translated_text: "El Esquema de Exportación V1 de Screenshaver tiene una versión de formato no válida.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.schema_requests_an_unsupported_integrity_algorithm_or_canonicalization",
        translated_text: "El Esquema de Exportación V1 de Screenshaver solicita un algoritmo de integridad o una canonicalización no compatibles.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.schema_must_exclude_its_manifest_from_the_package_hash",
        translated_text: "El Esquema de Exportación V1 de Screenshaver debe excluir su manifiesto del hash del paquete.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.schema_dataset_is_not_declared_as_archive_metadata",
        translated_text: "El conjunto de datos '{value1}' del Esquema de Exportación V1 de Screenshaver no está declarado como metadatos del archivo.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.missing_package_local_export_id_for_policy",
        translated_text: "Falta el ID de exportación local del paquete para la política '{value1}'",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.missing_package_local_export_id_for_shader_referenced_by_policy",
        translated_text: "Falta el ID de exportación local del paquete para el shader '{value1}' al que hace referencia la política '{value2}'",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.missing_package_local_export_id_for_playlist",
        translated_text: "Falta el ID de exportación local del paquete para la lista de reproducción '{value1}'",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_load_members_for_playlist_while_exporting",
        translated_text: "No se pudieron cargar los miembros de la lista de reproducción {value1} durante la exportación: {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.missing_package_local_export_id_for_policy_in_playlist",
        translated_text: "Falta el ID de exportación local del paquete para la política {value1} en la lista de reproducción '{value2}'",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_read_shader_at",
        translated_text: "No se pudo leer el shader '{value1}' en '{value2}': {value3}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.missing_package_local_export_id_for_shader",
        translated_text: "Falta el ID de exportación local del paquete para el shader '{value1}'",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_create_in_export_archive",
        translated_text: "No se pudo crear '{value1}' en el archivo de exportación: {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_write_to_export_archive",
        translated_text: "No se pudo escribir '{value1}' en el archivo de exportación: {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.the_export_destination_is_not_valid",
        translated_text: "El destino de exportación no es válido.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.the_export_destination_folder_is_not_valid",
        translated_text: "La carpeta de destino de exportación no es válida.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.export_destination_folder_does_not_exist",
        translated_text: "La carpeta de destino de exportación no existe: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.the_effective_policy_snapshot_is_incomplete_return_to_selection_and_try_again",
        translated_text: "La instantánea de políticas efectivas está incompleta. Vuelva a la selección e inténtelo de nuevo.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_read_shader_while_calculating_package_integrity",
        translated_text: "No se pudo leer el shader '{value1}' al calcular la integridad del paquete: {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_serialize_export_manifest",
        translated_text: "No se pudo serializar el manifiesto de exportación: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_remove_stale_temporary_export",
        translated_text: "No se pudo eliminar la exportación temporal obsoleta '{value1}': {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_create_temporary_export_archive",
        translated_text: "No se pudo crear el archivo temporal de exportación '{value1}': {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_add_database_snapshot_to_backup_archive",
        translated_text: "No se pudo agregar la instantánea de la base de datos al archivo de copia de seguridad: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_write_database_snapshot_to_backup_archive",
        translated_text: "No se pudo escribir la instantánea de la base de datos en el archivo de copia de seguridad: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_add_managed_shader_to_backup_archive",
        translated_text: "No se pudo agregar el shader administrado '{value1}' al archivo de copia de seguridad: {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_write_managed_shader_to_backup_archive",
        translated_text: "No se pudo escribir el shader administrado '{value1}' en el archivo de copia de seguridad: {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_add_shader_to_export_archive",
        translated_text: "No se pudo agregar el shader '{value1}' al archivo de exportación: {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_open_shader",
        translated_text: "No se pudo abrir el shader '{value1}': {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_read_shader",
        translated_text: "No se pudo leer el shader '{value1}': {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_write_shader_to_export_archive",
        translated_text: "No se pudo escribir el shader '{value1}' en el archivo de exportación: {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_finalize_export_archive",
        translated_text: "No se pudo finalizar el archivo de exportación: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_move_completed_export_archive_to",
        translated_text: "No se pudo mover el archivo de exportación completado a '{value1}': {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_enumerate_managed_shader_directory",
        translated_text: "No se pudo enumerar el directorio de shaders administrados '{value1}': {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_read_managed_shader_directory_entry",
        translated_text: "No se pudo leer la entrada del directorio de shaders administrados: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_inspect_managed_shader_entry",
        translated_text: "No se pudo inspeccionar la entrada de shader administrado '{value1}': {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_read_managed_shader_for_full_backup",
        translated_text: "No se pudo leer el shader administrado '{value1}' para la copia de seguridad completa: {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_remove_stale_database_snapshot",
        translated_text: "No se pudo eliminar la instantánea obsoleta de la base de datos '{value1}': {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_open_database_for_backup_snapshot",
        translated_text: "No se pudo abrir la base de datos para la instantánea de copia de seguridad: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_create_consistent_database_snapshot",
        translated_text: "No se pudo crear una instantánea coherente de la base de datos: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_open_database_snapshot_for_verification",
        translated_text: "No se pudo abrir la instantánea de la base de datos para su verificación: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_verify_database_snapshot",
        translated_text: "No se pudo verificar la instantánea de la base de datos: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.database_snapshot_failed_integrity_verification",
        translated_text: "La instantánea de la base de datos no superó la verificación de integridad: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_read_verified_database_snapshot",
        translated_text: "No se pudo leer la instantánea verificada de la base de datos '{value1}': {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_create_backup_directory",
        translated_text: "No se pudo crear el directorio de copia de seguridad '{value1}': {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_prepare_full_backup_selection",
        translated_text: "No se pudo preparar la selección de copia de seguridad completa: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_resolve_full_backup_policies",
        translated_text: "No se pudieron resolver las políticas de copia de seguridad completa: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_determine_backup_filename_timestamp",
        translated_text: "No se pudo determinar la marca de tiempo del nombre de archivo de la copia de seguridad.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_prepare_effective_export_policy_query",
        translated_text: "No se pudo preparar la consulta de políticas efectivas de exportación: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_read_selected_policy_id_while_resolving_export_data",
        translated_text: "No se pudo leer el ID de política seleccionado {value1} al resolver los datos de exportación: {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.policy_has_unsupported_target",
        translated_text: "La política '{value1}' tiene un destino no compatible '{value2}'",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.one_or_more_selected_policies_disappeared_while_export_data_was_being_resolved",
        translated_text: "Una o más políticas seleccionadas desaparecieron mientras se resolvían los datos de exportación",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.policy_has_a_specific_texture_without_a_texture_family",
        translated_text: "La política '{value1}' tiene una textura específica sin una familia de texturas",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.policy_has_a_specific_texture_without_a_primitive_count",
        translated_text: "La política '{value1}' tiene una textura específica sin un recuento de primitivas",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.policy_has_unsupported_texture_mode",
        translated_text: "La política '{value1}' tiene un modo de textura no compatible '{value2}'",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.defaults_specify_a_specific_texture_without_a_texture_family_while_resolving_policy",
        translated_text: "Los valores predeterminados de {value1} especifican una textura concreta sin una familia de texturas al resolver la política '{value2}'",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.defaults_contain_unsupported_texture_mode_while_resolving_policy",
        translated_text: "Los valores predeterminados de {value1} contienen un modo de textura no compatible '{value2}' al resolver la política '{value3}'",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.policy_has_a_specific_palette_without_a_palette_color",
        translated_text: "La política '{value1}' tiene una paleta específica sin un color de paleta",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.policy_has_unsupported_palette_mode",
        translated_text: "La política '{value1}' tiene un modo de paleta no compatible '{value2}'",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.defaults_specify_a_specific_palette_without_a_palette_color_while_resolving_policy",
        translated_text: "Los valores predeterminados de {value1} especifican una paleta concreta sin un color de paleta al resolver la política '{value2}'",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.defaults_contain_unsupported_palette_mode_while_resolving_policy",
        translated_text: "Los valores predeterminados de {value1} contienen un modo de paleta no compatible '{value2}' al resolver la política '{value3}'",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.policy_has_invalid_boolean_value_for",
        translated_text: "La política '{value1}' tiene el valor booleano no válido {value2} para {value3}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.assigned_policy_retained_unresolved_target_texture_inheritance",
        translated_text: "La política asignada '{value1}' conservó una herencia de textura de destino sin resolver",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.assigned_policy_retained_unresolved_target_palette_inheritance",
        translated_text: "La política asignada '{value1}' conservó una herencia de paleta de destino sin resolver",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.assigned_policy_retained_unresolved_target_animation_speed_inheritance",
        translated_text: "La política asignada '{value1}' conservó una herencia de velocidad de animación de destino sin resolver",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.policy_resolved_to_an_invalid_specific_texture",
        translated_text: "La política '{value1}' se resolvió a una textura específica no válida",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.assigned_policy_resolved_to_random_texture_without_an_explicit_primitive_count",
        translated_text: "La política asignada '{value1}' se resolvió a una textura aleatoria sin un recuento explícito de primitivas",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.policy_resolved_to_an_invalid_random_texture_primitive_count",
        translated_text: "La política '{value1}' se resolvió a un recuento de primitivas de textura aleatoria no válido",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.policy_resolved_to_one_or_more_invalid_numeric_export_values",
        translated_text: "La política '{value1}' se resolvió a uno o más valores numéricos de exportación no válidos",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.policy_resolved_to_an_invalid_animation_speed",
        translated_text: "La política '{value1}' se resolvió a una velocidad de animación no válida",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_prepare_export_policy_selection_query",
        translated_text: "No se pudo preparar la consulta de selección de políticas de exportación: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_query_policies_for_export_selection",
        translated_text: "No se pudieron consultar las políticas para la selección de exportación: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.error.unable_to_decode_export_policy_selection_row",
        translated_text: "No se pudo decodificar la fila de selección de políticas de exportación: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "export.review_instruction",
        translated_text: "Revise el enfoque de exportación seleccionado, las políticas, los shaders y las listas de reproducción incluidos, y el destino antes de iniciar la exportación.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.edit_shader_requires_a_shader_file_not_a_directory",
        translated_text: "--edit-shader requiere un archivo de shader, no un directorio: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.bulk_edit_complete_policies_updated",
        translated_text: "Edición masiva completada: {value1} políticas actualizadas.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.bulk_edit_complete_policies_updated_policy_target_was_preserved_for_protect",
        translated_text: "Edición masiva completada: {value1} políticas actualizadas. Se conservó el destino de política para {value2} {value3} predeterminada protegida.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.bulk_edit_contains_no_changed_settings",
        translated_text: "La edición masiva no contiene ajustes modificados.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.bulk_edit_could_not_suspend_the_active_shader_because_its_database_id_could",
        translated_text: "La edición masiva no pudo suspender el shader activo porque no se encontró su ID de base de datos.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.bulk_edit_could_not_suspend_the_active_shader",
        translated_text: "La edición masiva no pudo suspender el shader activo: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.bulk_edit_ended_but_the_previous_shader_could_not_be_reloaded",
        translated_text: "La edición masiva finalizó, pero no se pudo volver a cargar el shader anterior: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.bulk_edit_ended_the_previously_loaded_shader_is_no_longer_available",
        translated_text: "La edición masiva finalizó; el shader cargado anteriormente ya no está disponible.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.bulk_policies_were_saved_but_configuration_reload_failed",
        translated_text: "Las políticas masivas se guardaron, pero no se pudo volver a cargar la configuración.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.bulk_policy_creation_canceled",
        translated_text: "Se canceló la creación masiva de políticas.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.bulk_policy_creation_complete_created_already_existed",
        translated_text: "Creación masiva de políticas completada: {value1} creadas, {value2} ya existían.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.bulk_policy_creation_failed",
        translated_text: "Falló la creación masiva de políticas: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.bulk_policy_save_aborted",
        translated_text: "Se canceló el guardado masivo de políticas: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.configuration_save_failed",
        translated_text: "No se pudo guardar la configuración.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.configuration_saved",
        translated_text: "Configuración guardada.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.gl_shader_files",
        translated_text: "Archivos de shader GL",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.loaded_and_rendering",
        translated_text: "Cargado y renderizando",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.loaded_existing_screensaver_policy_for_this_shader",
        translated_text: "Se cargó la política de salvapantallas existente para este sombreador.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.loaded_existing_unassigned_policy_for_this_shader",
        translated_text: "Se cargó la política sin asignar existente para este sombreador.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.loaded_existing_wallpaper_policy_for_this_shader",
        translated_text: "Se cargó la política de fondo de pantalla existente para este sombreador.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.loaded_existing_policy_for_this_shader",
        translated_text: "Se cargó la política {value1} existente para este sombreador.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.loaded_shader_using_resolved_defaults_select_a_policy_target_to_create_a_po",
        translated_text: "Se cargó el shader usando los valores predeterminados resueltos. Seleccione un destino de política para crear una política.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.loaded_shader_with_its_existing_screensaver_policy",
        translated_text: "Se cargó el shader con su política de salvapantallas existente.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.loaded_shader_with_its_existing_unassigned_policy",
        translated_text: "Se cargó el shader con su política sin asignar existente.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.loaded_shader_with_its_existing_wallpaper_policy",
        translated_text: "Se cargó el shader con su política de fondo de pantalla existente.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.new_unassigned_policy_is_ready_to_save",
        translated_text: "La nueva política sin asignar está lista para guardarse.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.no_screensaver_policy_exists_loaded_screensaver_defaults",
        translated_text: "No existe una política de salvapantallas. Se cargaron los valores predeterminados de salvapantallas.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.no_unassigned_policy_exists_loaded_defaults_for_a_new_unassigned_policy",
        translated_text: "No existe una política sin asignar. Se cargaron los valores predeterminados para una nueva política sin asignar.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.no_wallpaper_policy_exists_loaded_wallpaper_defaults",
        translated_text: "No existe una política de fondo de pantalla. Se cargaron los valores predeterminados de fondo de pantalla.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.no_existing_shader_policy_found_select_a_policy_target_to_create_one",
        translated_text: "No se encontró una política de shader existente. Seleccione un destino de política para crear una.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.no_policies_changed_policy_target_cannot_be_changed_for_protected_default",
        translated_text: "No se modificó ninguna política. El destino de política no puede cambiarse para {value1} {value2} predeterminada protegida.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.no_policy_target_was_selected_for_external_shader",
        translated_text: "No se seleccionó un destino de política para el shader externo {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.no_shader_path_was_supplied_for_editing",
        translated_text: "No se proporcionó una ruta de shader para editar",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.no_usable_shaders_were_selected_for_policy_creation",
        translated_text: "No se seleccionaron shaders utilizables para crear políticas.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.no_policy_exists_loaded_defaults",
        translated_text: "No existe una política {value1}. Se cargaron los valores predeterminados de {value2}.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.not_required",
        translated_text: "No requerido",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.playlist_display_mode_requires_a_playlist_selection",
        translated_text: "El modo de visualización Lista de reproducción requiere seleccionar una lista de reproducción.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.playlist_display_mode_requires_a_positive_interval",
        translated_text: "El modo de visualización Lista de reproducción requiere un intervalo positivo.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.policies_were_created_but_configuration_reload_failed",
        translated_text: "Se crearon las políticas, pero no se pudo volver a cargar la configuración.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.policy_has_unsupported_policy_target",
        translated_text: "La política '{value1}' tiene un policy_target no compatible '{value2}'",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.policy_cannot_be_opened_because_its_shader_is_not_renderable",
        translated_text: "La política no se puede abrir porque su shader no se puede renderizar: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.policy_cloned_as",
        translated_text: "Política clonada como '{value1}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.policy_paths_could_not_be_updated_after_moving_the_shader_rollback_also_fai",
        translated_text: "No se pudieron actualizar las rutas de las políticas después de mover el shader: {value1}. La reversión también falló: {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.policy_renamed_to",
        translated_text: "Política renombrada a '{value1}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.policy_saved_for",
        translated_text: "Política guardada para {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.policy_saved_but_audio_motion_could_not_be_saved",
        translated_text: "La política se guardó, pero no se pudo guardar Movimiento de audio: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.policy_shader_file_is_unavailable",
        translated_text: "El archivo de shader de la política no está disponible: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.policy_was_cloned_but_configuration_reload_failed",
        translated_text: "La política se clonó, pero no se pudo volver a cargar la configuración: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.policy_was_renamed_but_configuration_reload_failed",
        translated_text: "La política se renombró, pero no se pudo volver a cargar la configuración: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.recent_files_were_cleared_for_this_session_but_the_history_file_could_not_b",
        translated_text: "Los archivos recientes se borraron para esta sesión, pero no se pudo actualizar el archivo de historial: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.recent_shader_file_no_longer_exists",
        translated_text: "El archivo de shader reciente ya no existe: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.recent_shader_file_history_cleared",
        translated_text: "Se borró el historial de archivos de shader recientes.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.refreshed_shader_from_disk",
        translated_text: "Shader actualizado desde el disco: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.sdl_initialization_failed",
        translated_text: "Falló la inicialización de SDL: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.sdl_video_initialization_failed",
        translated_text: "Falló la inicialización de video SDL: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.screensaver_target_enforced_by_shader_location_new_screensaver_policy_is_re",
        translated_text: "El destino Salvapantallas se impuso por la ubicación del shader. La nueva política de salvapantallas está lista para guardarse.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.control_center",
        translated_text: "Administrador de efectos GLSL de Screenshaver",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.export_archive",
        translated_text: "Archivo de exportación de Screenshaver",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.shader_has_file_status",
        translated_text: "El shader '{value1}' tiene file_status '{value2}'",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.shader_has_invalid_channel_usage_mask",
        translated_text: "El shader '{value1}' tiene una máscara de uso de canales no válida {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.shader_has_validation_status_expected",
        translated_text: "El shader '{value1}' tiene validation_status '{value2}'; se esperaba 'valid'",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.shader_is_not_registered_in_the_database",
        translated_text: "El shader '{value1}' no está registrado en la base de datos de Screenshaver",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.shader_is_rejected",
        translated_text: "El shader '{value1}' está rechazado: {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.shader_already_exists_in",
        translated_text: "El shader ya existe en {value1}.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.shader_file_is_unavailable",
        translated_text: "El archivo de shader no está disponible: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.shader_file_no_longer_exists",
        translated_text: "El archivo de shader ya no existe: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.shader_filename_is_not_valid_utf_8",
        translated_text: "El nombre del archivo de shader no es UTF-8 válido: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.shader_loaded_but_recent_file_history_could_not_be_saved",
        translated_text: "El shader se cargó, pero no se pudo guardar el historial de archivos recientes: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.shader_loading_canceled",
        translated_text: "Se canceló la carga del shader.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.shader_move_was_rolled_back_because_policy_paths_could_not_be_updated",
        translated_text: "El movimiento del shader se revirtió porque no se pudieron actualizar las rutas de las políticas: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.shader_moved_to",
        translated_text: "Shader movido a {value1}.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.shader_moved_to_policy_target_updated_to",
        translated_text: "Shader movido a {value1}. Destino de política actualizado a {value2}.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.shader_moved_configuration_reload_failed",
        translated_text: "El shader se movió; no se pudo volver a cargar la configuración.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.shader_path_has_no_valid_filename",
        translated_text: "La ruta del shader no tiene un nombre de archivo válido: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.shader_was_not_deleted_because_its_associated_policy_could_not_be_deleted",
        translated_text: "El shader no se eliminó porque no se pudo eliminar su política asociada: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.single_display_mode_requires_a_shader_policy_selection",
        translated_text: "El modo de visualización Único requiere seleccionar una política de shader.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.the_selected_policy_target_is_unavailable_in_the_current_editing_session",
        translated_text: "El destino de política seleccionado no está disponible en la sesión de edición actual.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.the_selected_shader_could_not_be_loaded_for_editing",
        translated_text: "No se pudo cargar el shader seleccionado para editarlo",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.this_shader_cannot_use_a_screensaver_policy_in_the_current_editing_session",
        translated_text: "Este shader no puede usar una política de salvapantallas en la sesión de edición actual.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.this_shader_cannot_use_a_wallpaper_policy_in_the_current_editing_session",
        translated_text: "Este shader no puede usar una política de fondo de pantalla en la sesión de edición actual.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.this_shader_cannot_use_an_unassigned_policy_in_the_current_editing_session",
        translated_text: "Este shader no puede usar una política sin asignar en la sesión de edición actual.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.unable_to_clone_policy",
        translated_text: "No se pudo clonar la política: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.unable_to_create_control_center_state_folder",
        translated_text: "No se pudo crear la carpeta de estado del Administrador de efectos {value1}: {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.unable_to_create_opengl_context",
        translated_text: "No se pudo crear el contexto OpenGL: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.unable_to_create_sdl_event_pump",
        translated_text: "No se pudo crear la bomba de eventos SDL: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.unable_to_create_destination_directory",
        translated_text: "No se pudo crear el directorio de destino {value1} ({value2})",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.unable_to_create_edit_shader_opengl_context",
        translated_text: "No se pudo crear el contexto OpenGL de edición de shader: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.unable_to_create_edit_shader_sdl_event_pump",
        translated_text: "No se pudo crear la bomba de eventos SDL de edición de shader: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.unable_to_create_edit_shader_window",
        translated_text: "No se pudo crear la ventana de edición de shader: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.unable_to_decode_policy_list_database_row",
        translated_text: "No se pudo decodificar la fila de la base de datos de la Lista de políticas: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.unable_to_delete_policy",
        translated_text: "No se pudo eliminar la política: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.unable_to_load_shader",
        translated_text: "No se pudo cargar el shader: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.unable_to_move_shader_from_to",
        translated_text: "No se pudo mover el shader de {value1} a {value2} ({value3})",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.unable_to_open_database_while_reading_shader_metadata_for",
        translated_text: "No se pudo abrir la base de datos al leer los metadatos del shader para '{value1}': {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.unable_to_prepare_policy_list_database_query",
        translated_text: "No se pudo preparar la consulta de base de datos de la Lista de políticas: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.unable_to_prepare_policy_clone",
        translated_text: "No se pudo preparar el clon de la política: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.unable_to_query_policy_list_rows_from_database",
        translated_text: "No se pudieron consultar las filas de la Lista de políticas en la base de datos: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.unable_to_query_shader_id_for",
        translated_text: "No se pudo consultar el ID del shader para '{value1}': {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.unable_to_read_database_metadata_for",
        translated_text: "No se pudieron leer los metadatos de la base de datos para '{value1}': {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.unable_to_refresh_shader",
        translated_text: "No se pudo actualizar el shader: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.unable_to_rename_policy",
        translated_text: "No se pudo renombrar la política: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.unable_to_resolve_shader_id",
        translated_text: "No se pudo resolver shader_id {value1}: {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.unable_to_restore_control_center_fullscreen_state",
        translated_text: "No se pudo restaurar el estado de pantalla completa del Administrador de efectos de Screenshaver: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.unable_to_restore_the_previous_shader_after_bulk_edit",
        translated_text: "No se pudo restaurar el shader anterior después de la edición masiva: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.unable_to_save_bulk_policy_changes",
        translated_text: "No se pudieron guardar los cambios masivos de políticas: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.unable_to_save_policy",
        translated_text: "No se pudo guardar la política: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.unable_to_serialize_control_center_state",
        translated_text: "No se pudo serializar el estado del Administrador de efectos: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.unable_to_write_control_center_state",
        translated_text: "No se pudo escribir el estado del Administrador de efectos {value1}: {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.unsupported_display_mode",
        translated_text: "Modo de visualización no compatible '{value1}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.valid_shader_has_no_channel_usage_metadata",
        translated_text: "El shader válido '{value1}' no tiene metadatos de uso de canales",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.wallpaper_target_enforced_by_shader_location_new_wallpaper_policy_is_ready",
        translated_text: "El destino Fondo de pantalla se impuso por la ubicación del shader. La nueva política de fondo de pantalla está lista para guardarse.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.shader_is_rejected_2",
        translated_text: "el shader está rechazado",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.policy_deleted_for",
        translated_text: "Política {value1} eliminada para {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.policy_was_deleted_but_the_shader_file_could_not_be_deleted",
        translated_text: "Se eliminó la política {value1}, pero no se pudo eliminar el archivo de shader: {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.shader_and_associated_policy_deleted",
        translated_text: "Shader {value1} y política {value2} asociada eliminados: {value3}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "target.unassigned",
        translated_text: "Sin asignar",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.bulk_edit_no_changes_protected_default_one",
        translated_text: "No se modificó ninguna política. El destino de política no puede cambiarse para {value1} política predeterminada protegida.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.bulk_edit_no_changes_protected_default_many",
        translated_text: "No se modificó ninguna política. El destino de política no puede cambiarse para {value1} políticas predeterminadas protegidas.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.bulk_edit_complete_protected_default_one",
        translated_text: "Edición masiva completada: {value1} políticas actualizadas. Se conservó el destino de política para {value2} política predeterminada protegida.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.bulk_edit_complete_protected_default_many",
        translated_text: "Edición masiva completada: {value1} políticas actualizadas. Se conservó el destino de política para {value2} políticas predeterminadas protegidas.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.select_policy_target_before_saving",
        translated_text: "Seleccione un destino de política antes de guardar",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.delete_shader_from_policy_context_menu",
        translated_text: "Eliminar shader está disponible en el menú contextual de la fila de Políticas.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.select_target_for_selected_unassigned_policies",
        translated_text: "Seleccione Salvapantallas o Fondo de pantalla como destino de política para las políticas Sin asignar seleccionadas.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "edit.required",
        translated_text: "Requerido",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "assign_shader_policies.all_screensavers",
        translated_text: "Todos como protectores de pantalla",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "assign_shader_policies.all_wallpapers",
        translated_text: "Todos como fondos de pantalla",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "assign_shader_policies.screensavers_and_wallpapers",
        translated_text: "Protectores de pantalla + fondos de pantalla",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "assign_shader_policies.all_unassigned",
        translated_text: "Todos sin asignar",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "assign_shader_policies.assignment_title",
        translated_text: "Asignar nuevas políticas de shader",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "assign_shader_policies.assignment_message.singular",
        translated_text: "Screenshaver encontró {count} sombreador en la carpeta de sombreadores administrados que aún no tiene una política.\\n\\nElija cómo se debe crear una política para este sombreador.\\n\\nLas políticas sin asignar no se pueden renderizar hasta que su Destino de política se cambie a Protector de pantalla o Fondo de pantalla.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "assign_shader_policies.assignment_message.plural",
        translated_text: "Screenshaver encontró {count} sombreadores en la carpeta de sombreadores administrados que aún no tienen una política.\\n\\nElija cómo se deben crear las políticas para estos sombreadores.\\n\\nLas políticas sin asignar no se pueden renderizar hasta que su Destino de política se cambie a Protector de pantalla o Fondo de pantalla.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "assign_shader_policies.completion_title",
        translated_text: "Políticas de shader creadas",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "assign_shader_policies.completion_message.one_policy_one_shader",
        translated_text: "Screenshaver creó {policy_count} política de shader para {shader_count} shader usando \"{assignment}\".\n\nPuede revisar o cambiar las políticas de shader en cualquier momento ejecutando:\n\nscreenshaver --effects\n\nEsto abre el Administrador de efectos de Screenshaver.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "assign_shader_policies.completion_message.one_policy_many_shaders",
        translated_text: "Screenshaver creó {policy_count} política de shader para {shader_count} shaders usando \"{assignment}\".\n\nPuede revisar o cambiar las políticas de shader en cualquier momento ejecutando:\n\nscreenshaver --effects\n\nEsto abre el Administrador de efectos de Screenshaver.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "assign_shader_policies.completion_message.many_policies_one_shader",
        translated_text: "Screenshaver creó {policy_count} políticas de shader para {shader_count} shader usando \"{assignment}\".\n\nPuede revisar o cambiar las políticas de shader en cualquier momento ejecutando:\n\nscreenshaver --effects\n\nEsto abre el Administrador de efectos de Screenshaver.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "assign_shader_policies.completion_message.many_policies_many_shaders",
        translated_text: "Screenshaver creó {policy_count} políticas de shader para {shader_count} shaders usando \"{assignment}\".\n\nPuede revisar o cambiar las políticas de shader en cualquier momento ejecutando:\n\nscreenshaver --effects\n\nEsto abre el Administrador de efectos de Screenshaver.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "assign_shader_policies.error.prepare_query",
        translated_text: "No se pudo preparar la consulta de shaders sin política: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "assign_shader_policies.error.query_shaders",
        translated_text: "No se pudieron consultar los shaders sin política: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "assign_shader_policies.error.decode_row",
        translated_text: "No se pudo decodificar la fila del shader sin política: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "assign_shader_policies.error.display_dialog",
        translated_text: "No se pudo mostrar el diálogo de asignación de nuevas políticas: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "assign_shader_policies.error.unknown_button",
        translated_text: "El diálogo de asignación de nuevas políticas devolvió el identificador de botón desconocido {button_id}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "assign_shader_policies.error.begin_transaction",
        translated_text: "No se pudo iniciar la transacción de asignación de nuevas políticas: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "assign_shader_policies.error.recheck_policies",
        translated_text: "No se pudieron volver a comprobar las políticas de '{filename}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "assign_shader_policies.error.commit_transaction",
        translated_text: "No se pudo confirmar la transacción de asignación de nuevas políticas: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "assign_shader_policies.error.create_policy",
        translated_text: "No se pudo crear la política {target} para '{filename}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "assign_shader_policies.error.validate_policy_name",
        translated_text: "No se pudo validar el Nombre de política generado '{policy_name}' para el destino {target}: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "assign_shader_policies.error.generate_policy_name",
        translated_text: "No se pudo generar un Nombre de política sugerido disponible para '{filename}' en el destino {target}",
    },



    FactoryTranslation {
        locale: "es-US",
        key: "authentication.error.initialize_pam",
        translated_text: "No se pudo inicializar el servicio PAM '{service}': {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "authentication.error.configure_failure_delay",
        translated_text: "No se pudo configurar el retraso por fallo de autenticación de PAM: {error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "authentication.error.pam_authentication",
        translated_text: "Error de autenticación PAM: {error}",
    },



    FactoryTranslation {
        locale: "es-US",
        key: "compile_shader.kind.vertex",
        translated_text: "Vértice",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "compile_shader.kind.fragment",
        translated_text: "Fragmento",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "common.unknown",
        translated_text: "Desconocido",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "compile_shader.kind.unknown",
        translated_text: "Desconocido",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "compile_shader.error.create_shader_object",
        translated_text: "No se pudo crear el objeto de shader {kind} de OpenGL",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "compile_shader.error.interior_null",
        translated_text: "El código fuente del shader {kind} contenía un byte nulo interno",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "compile_shader.error.create_program_object",
        translated_text: "No se pudo crear el objeto de programa de shader de OpenGL",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "compile_shader.error.link_no_diagnostic",
        translated_text: "Falló el enlazado del programa de shader sin un diagnóstico de OpenGL",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "compile_shader.error.link_failed",
        translated_text: "Falló el enlazado del programa de shader:\n{error}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "compile_shader.error.compile_no_diagnostic",
        translated_text: "Falló la compilación del shader {kind} sin un diagnóstico de OpenGL",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "compile_shader.error.compile_failed",
        translated_text: "Falló la compilación del shader {kind}:\n{error}",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "qbe.query",
        translated_text: "Consultar",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "qbe.clear",
        translated_text: "Limpiar",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "qbe.boolean.true",
        translated_text: "Verdadero",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "qbe.boolean.false",
        translated_text: "Falso",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "qbe.status.ok",
        translated_text: "Correcto",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "qbe.status.rejected",
        translated_text: "Rechazado",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "qbe.status.compile_error",
        translated_text: "Error de compilación",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "qbe.status.missing",
        translated_text: "Falta",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "qbe.status.unreadable",
        translated_text: "Ilegible",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "preview.target_not_found",
        translated_text: "No se encontró el archivo o directorio del shader: {path}",
    },



    FactoryTranslation {
        locale: "es-US",
        key: "tray.tooltip.waiting_for_idle",
        translated_text: "Esperando inactividad...",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "tray.status.enabled",
        translated_text: "Activado",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "tray.status.disabled",
        translated_text: "Desactivado",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "tray.status.starting",
        translated_text: "Iniciando...",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "tray.menu.screensaver_status",
        translated_text: "Protector de pantalla: {status}",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "tray.menu.wallpaper",
        translated_text: "Fondo de pantalla:",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "tray.menu.edit",
        translated_text: "Editar",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "tray.menu.restart",
        translated_text: "Reiniciar",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "tray.menu.stop",
        translated_text: "Detener",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.runtime.disabled_by_config",
        translated_text: "[WALLPAPER] El fondo de pantalla está deshabilitado por screenshaver.toml",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.runtime.starting",
        translated_text: "[WALLPAPER] Iniciando el entorno de ejecución automático del fondo de pantalla",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.runtime.stopped_cleanly",
        translated_text: "[WALLPAPER] El entorno de ejecución del fondo de pantalla se detuvo correctamente",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.runtime.attempt_failed",
        translated_text: "[WALLPAPER] El intento {attempt}/{maximum} del entorno de ejecución falló: {error}",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.runtime.attempt_panicked",
        translated_text: "[WALLPAPER] El intento {attempt}/{maximum} del entorno de ejecución produjo un pánico",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.runtime.disabled_after_failures",
        translated_text: "[WALLPAPER] Fondo de pantalla deshabilitado durante la sesión actual después de errores repetidos",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.runtime.thread_create_failed",
        translated_text: "[WALLPAPER] No se pudo crear el hilo del fondo de pantalla: {error}",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.runtime.supervisor_panicked_shutdown",
        translated_text: "[WALLPAPER] El hilo supervisor del fondo de pantalla produjo un pánico durante el cierre.",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.test.window_title",
        translated_text: "Prueba de renderizado de fondo de pantalla de Screenshaver",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.test.error.sdl_initialization",
        translated_text: "Error al inicializar SDL: {error}",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.test.error.sdl_video_initialization",
        translated_text: "Error al inicializar el video de SDL: {error}",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.test.error.create_window",
        translated_text: "No se pudo crear la ventana de prueba de renderizado del fondo de pantalla: {error}",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.test.error.create_opengl_context",
        translated_text: "No se pudo crear el contexto OpenGL de prueba del fondo de pantalla: {error}",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.test.error.create_event_pump",
        translated_text: "No se pudo crear el sistema de eventos de prueba del fondo de pantalla: {error}",
    },


    FactoryTranslation {
        locale: "es-US",
        key: "xfce.lock.desktop.comment",
        translated_text: "Presentación de shaders de Screenshaver para la pantalla de bloqueo de Xfce",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.notification.title",
        translated_text: "Fondo de pantalla de Screenshaver",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.notification.policy",
        translated_text: "Política: {policy} ({speed})",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.notification.performance_warning",
        translated_text: "Advertencia de rendimiento",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.notification.performance_critical",
        translated_text: "Rendimiento CRÍTICO",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.notification.fps",
        translated_text: "FPS: {fps}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.notification.texture",
        translated_text: "Textura: {texture}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.notification.palette",
        translated_text: "Paleta: {palette}",
    },


    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.cli.version",
        translated_text: "Screenshaver {version}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.cli.configuration_heading",
        translated_text: "Configuración del modo de fondo de pantalla:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.cli.shader_mode",
        translated_text: "    Modo de shader: {mode}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.cli.monitor_mode",
        translated_text: "    Modo de monitor: {mode}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.cli.animation_speed",
        translated_text: "    Velocidad global de animación: {speed}x",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.cli.notifications",
        translated_text: "    Notificaciones: {state}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.cli.directory",
        translated_text: "    Directorio de fondos de pantalla: {path}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.cli.eligible_count",
        translated_text: "Shaders de fondo de pantalla elegibles: {count}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.cli.no_eligible_shaders",
        translated_text: "    No se encontraron shaders presentes con una política de Fondo de pantalla.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.cli.not_started",
        translated_text: "No se inició el renderizado del fondo de pantalla.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.cli.rotation_disabled_single_shader",
        translated_text: "Rotación del fondo de pantalla desactivada: solo hay un shader elegible disponible.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "wallpaper.cli.lyrics_enabled_windowpaper",
        translated_text: "Administrador de letras sincronizadas: habilitado para Windowpaper",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "texture.family.marble",
        translated_text: "Mármol",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "texture.family.clouds",
        translated_text: "Nubes",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "texture.family.cells",
        translated_text: "Celdas",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "texture.family.mesh",
        translated_text: "Malla",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "texture.family.radial",
        translated_text: "Radial",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "texture.family.noise",
        translated_text: "Ruido",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "texture.family.bricks",
        translated_text: "Ladrillos",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "texture.family.hexagons",
        translated_text: "Hexágonos",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "texture.family.facets",
        translated_text: "Facetas",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "texture.family.skulls",
        translated_text: "Calaveras",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "texture.family.scales",
        translated_text: "Escamas",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "texture.family.eyes",
        translated_text: "Ojos",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "overlay.collect_more_shaders",
        translated_text: "Obtén más shaders en https://editor.isf.video/shaders y https://shadertoy.com/browse",
    },

    // Query By Example validation and parse errors.
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.validation.first_item_blank",
        translated_text: "El primer elemento QBE está vacío.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.validation.first_operator_blank",
        translated_text: "El primer operador QBE está vacío.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.validation.first_value_blank",
        translated_text: "El primer valor QBE está vacío.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.validation.first_operator_invalid",
        translated_text: "El primer operador QBE no es válido para el elemento seleccionado.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.validation.second_item_blank",
        translated_text: "El segundo elemento QBE está vacío.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.validation.second_operator_blank",
        translated_text: "El segundo operador QBE está vacío.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.validation.second_value_blank",
        translated_text: "El segundo valor QBE está vacío.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.validation.second_operator_invalid",
        translated_text: "El segundo operador QBE no es válido para el elemento seleccionado.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.error.invalid_boolean",
        translated_text: "El valor booleano QBE '{value}' debe ser true o false.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.error.invalid_integer",
        translated_text: "El valor QBE '{value}' no es un entero válido.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.error.invalid_decimal",
        translated_text: "El valor QBE '{value}' no es un número decimal válido.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.error.invalid_date",
        translated_text: "La fecha QBE '{value}' debe ser una fecha válida con formato MM/DD/YYYY.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.error.invalid_shader_type",
        translated_text: "Tipo de shader desconocido '{value}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.error.invalid_policy_target",
        translated_text: "Destino de política desconocido '{value}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.error.invalid_status",
        translated_text: "Estado de shader desconocido '{value}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.error.invalid_anti_aliasing",
        translated_text: "Valor de antialiasing desconocido '{value}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.error.invalid_dithering",
        translated_text: "Valor de tramado desconocido '{value}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.error.invalid_color_precision",
        translated_text: "Valor de precisión de color desconocido '{value}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.error.invalid_audiovisual_effect",
        translated_text: "Valor de efecto audiovisual desconocido '{value}'.",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "editor.shader_file_cannot_be_accessed",
        translated_text: "No se puede acceder al archivo del shader:\\\n{value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.shader_validation_failed",
        translated_text: "La validación del shader falló.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.shader_cannot_be_rendered_status_reason_see_screenshaver_log_for",
        translated_text: "El shader no se puede renderizar.\\\nEstado: {value1}\\\nMotivo: {value2}\\\nConsulte screenshaver.log para obtener más detalles.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.shader_validation_state_is_unavailable",
        translated_text: "El estado de validación del shader no está disponible.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.unassigned_policy_this_shader_cannot_be_rendered_until_its_policy",
        translated_text: "Política sin asignar — este shader no se puede renderizar hasta que su Destino de política se cambie a Protector de pantalla o Fondo de pantalla.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.shader_is_accessible_and_validated",
        translated_text: "El shader es accesible y está validado:\\\n{value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.unable_to_create_egui_opengl_painter",
        translated_text: "No se pudo crear el pintor OpenGL de egui: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.unable_to_decode_embedded_control_center_branding_image",
        translated_text: "No se pudo decodificar la imagen de marca integrada del Administrador de efectos: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.embedded_control_center_branding_image_has_invalid_dimensions",
        translated_text: "La imagen de marca integrada del Administrador de efectos tiene dimensiones no válidas.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.screenshaver_control_center_esc_or_q_to_exit",
        translated_text: "Administrador de efectos de Screenshaver (ESC o Q para salir)",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.bulk_edit_mode_active_click_cancel_to_return_to_single",
        translated_text: "Modo de edición masiva activo-- haga clic en Cancelar para volver al modo de edición individual.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.select",
        translated_text: "Seleccionar...",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.policy_target",
        translated_text: "Destino de política:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.no_change",
        translated_text: "Sin cambios",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.leave_policy_target_unchanged_for_every_checked_policy",
        translated_text: "Dejar el Destino de política sin cambios para cada política marcada.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.load_or_create_the_policy_used_for_screensaver_rendering",
        translated_text: "Cargar o crear la política usada para renderizar el protector de pantalla.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.this_editing_session_was_opened_for_the_active_wallpaper_only",
        translated_text: "Esta sesión de edición se abrió para el fondo de pantalla activo. Solo se puede editar la política de Fondo de pantalla.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.this_shader_is_unavailable_for_screensaver_use_because_it_does",
        translated_text: "Este shader no está disponible para usarse como Protector de pantalla porque no existe en la carpeta de protectores de pantalla.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.save_or_cancel_the_current_changes_before_switching_policy_targets",
        translated_text: "Guarde o cancele los cambios actuales antes de cambiar los destinos de política.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.load_or_create_the_policy_used_for_wallpaper_rendering",
        translated_text: "Cargar o crear la política usada para renderizar el fondo de pantalla.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.this_editing_session_was_opened_for_the_active_screensaver_only",
        translated_text: "Esta sesión de edición se abrió para el protector de pantalla activo. Solo se puede editar la política de Protector de pantalla.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.this_shader_is_unavailable_for_wallpaper_use_because_it_does",
        translated_text: "Este shader no está disponible para usarse como Fondo de pantalla porque no existe en la carpeta de fondos de pantalla.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.keep_this_policy_and_all_of_its_settings_but_exclude",
        translated_text: "Conservar esta política y toda su configuración, pero excluirla del renderizado de protector de pantalla y fondo de pantalla hasta que se reasigne.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.no_shader_loaded",
        translated_text: "No hay ningún shader cargado",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.policy_name",
        translated_text: "Nombre de política:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.filename",
        translated_text: "Nombre de archivo:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.folder",
        translated_text: "Carpeta:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.type",
        translated_text: "Tipo:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.save_policy",
        translated_text: "Guardar política",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.save_the_current_per_shader_policy",
        translated_text: "Guardar la política actual específica del shader.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.saving_policy",
        translated_text: "Guardando política...",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.discard_changes_made_during_this_editor_session",
        translated_text: "Descartar los cambios realizados durante esta sesión de edición.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.bulk_edit_mode_canceled",
        translated_text: "Modo de edición masiva cancelado",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.changes_canceled",
        translated_text: "Cambios cancelados",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.policy",
        translated_text: "Política: --",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.policy_modified",
        translated_text: "Política: Modificada",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.policy_unchanged",
        translated_text: "Política: Sin cambios",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.config_modified",
        translated_text: "Configuración: Modificada",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.config_unchanged",
        translated_text: "Configuración: Sin cambios",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.loaded_and_rendering",
        translated_text: "cargado y renderizando",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.clear_all_policy_selections",
        translated_text: "Borrar todas las selecciones de políticas",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.policy_name_2",
        translated_text: "Nombre de política",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.policy_type",
        translated_text: "Tipo de política",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.no_shader_policies_are_currently_defined",
        translated_text: "Actualmente no hay políticas de shader definidas.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.include_this_policy_in_bulk_edit_mode",
        translated_text: "Incluir esta política en el modo de edición masiva",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.policy_name_shader_path_shader_added_policy_created_policy_modified",
        translated_text: "Nombre de política: {value1}\\\nShader: {value2}\\\nRuta: {value3}\\\nShader agregado: {value4}\\\nPolítica creada: {value5}\\\nPolítica modificada: {value6}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.edit_policy",
        translated_text: "Editar política...",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.clone_policy",
        translated_text: "Clonar política...",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.rename_policy",
        translated_text: "Cambiar nombre de política...",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.add_to_playlist",
        translated_text: "Agregar a lista de reproducción...",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.refresh_shader",
        translated_text: "Actualizar shader",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.policy_query_cleared_displaying_all_policies",
        translated_text: "Consulta de políticas borrada — se muestran las {value1} políticas.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.policy_query_returned_policies",
        translated_text: "La consulta de políticas devolvió {value1} / {value2} políticas.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.policy_query_failed",
        translated_text: "La consulta de políticas falló: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.usable_shader_selected",
        translated_text: "{value1} shader{value2} utilizable seleccionado.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.texture_enabled_shader_detected",
        translated_text: "Se detectaron {value1} shader{value2} con texturas habilitadas.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.managed_targets_screensaver_wallpaper",
        translated_text: "Destinos administrados: {value1} Protector de pantalla, {value2} Fondo de pantalla.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.external_shaders_requiring_a_target",
        translated_text: "Shaders externos que requieren un destino: {value1}.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.selected_shader_could_not_be_analyzed_and_will_not_be",
        translated_text: "{value1} shader{value2} seleccionado no se pudo analizar y no se incluirá.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.policy_target_for_all_external_shaders",
        translated_text: "Destino de política para todos los shaders externos:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.confirm_bulk_policy_changes",
        translated_text: "Confirmar cambios masivos de políticas",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.changes_will_be_applied_to_policies_click_ok_to_continue",
        translated_text: "Los cambios se aplicarán a {value1} políticas. Haga clic en Aceptar para continuar o en Cancelar para abortar.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.policies_were_selected_will_be_updated_and_will_be_skipped",
        translated_text: "Se seleccionaron {value1} políticas. Se actualizarán {value2} y se omitirán {value3} porque el archivo del shader no está disponible.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.excluded_policy",
        translated_text: "Política excluida:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.excluded_policies",
        translated_text: "Políticas excluidas:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.texture_and_palette_settings_will_apply_to_texture_enabled_shader",
        translated_text: "La configuración de Textura y Paleta se aplicará a {value1} shader{value2} con texturas habilitadas.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.no_selected_policies_are_eligible_for_bulk_edit_because_their",
        translated_text: "Ninguna de las políticas seleccionadas es apta para Edición masiva porque sus archivos de shader no están disponibles.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.unsaved_changes",
        translated_text: "Cambios sin guardar",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.the_screenshaver_control_center_has_unsaved_changes",
        translated_text: "El Administrador de efectos de Screenshaver tiene cambios sin guardar.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.would_you_like_to_save_those_changes_before_exiting",
        translated_text: "¿Desea guardar esos cambios antes de salir?",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.save_and_exit",
        translated_text: "Guardar y salir",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.exit_without_saving",
        translated_text: "Salir sin guardar",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.rename_policy_2",
        translated_text: "Cambiar nombre de política",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.change_the_user_facing_policy_name_the_shader_and_policy",
        translated_text: "Cambiar el Nombre de política visible para el usuario. El shader y la configuración de la política no cambian.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.policy_name_must_contain_between_1_and_128_characters_found",
        translated_text: "El Nombre de política debe contener entre 1 y 128 caracteres; se encontraron {value1}.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.clone_policy_2",
        translated_text: "Clonar política",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.move_shader",
        translated_text: "¿Mover shader?",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.move_this_shader_to",
        translated_text: "Mover este shader a {value1}:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.the_existing_policy_will_be_changed_to_a_policy_all",
        translated_text: "La política {value1} existente se cambiará a una política {value2}. Se conservará toda la configuración de la política.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.the_existing_policy_will_be_retained_and_its_path_will",
        translated_text: "La política {value1} existente se conservará y su ruta se actualizará automáticamente.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.the_shader_file_will_not_be_deleted",
        translated_text: "El archivo del shader no se eliminará.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.permanently_delete_this_shader",
        translated_text: "Eliminar permanentemente este shader {value1}:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.the_associated_policy_will_also_be_deleted",
        translated_text: "También se eliminará la política {value1} asociada.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.any_wallpaper_shader_or_wallpaper_policy_with_the_same_filename",
        translated_text: "No se cambiará ningún shader de Fondo de pantalla ni ninguna política de Fondo de pantalla con el mismo nombre de archivo.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.any_screensaver_shader_or_screensaver_policy_with_the_same_filename",
        translated_text: "No se cambiará ningún shader de Protector de pantalla ni ninguna política de Protector de pantalla con el mismo nombre de archivo.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.the_shader_file_will_not_be_changed",
        translated_text: "El archivo del shader no se modificará.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.unable_to_load_playlists",
        translated_text: "No se pudieron cargar las listas de reproducción: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.unable_to_load_the_playlist_inventory",
        translated_text: "No se pudo cargar el inventario de Listas de reproducción.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.unable_to_load_playlist_policies",
        translated_text: "No se pudieron cargar las políticas de la lista de reproducción: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.playlist_name",
        translated_text: "Nombre de lista de reproducción",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.no_playlists_have_been_created",
        translated_text: "No se han creado listas de reproducción.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.playlist_created_playlist_modified",
        translated_text: "Lista de reproducción creada: {value1}\\\nLista de reproducción modificada: {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.selected_playlist",
        translated_text: "Se seleccionó la lista de reproducción '{value1}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.new_playlist",
        translated_text: "Nueva lista de reproducción",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.edit_playlist_info",
        translated_text: "Editar información de la lista de reproducción",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.selected_playlist_2",
        translated_text: "Lista de reproducción seleccionada",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.this_playlist_contains_no_policies",
        translated_text: "Esta lista de reproducción no contiene políticas.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.policy_target_2",
        translated_text: "Destino de política",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.sorted_playlist_by_compound_criteria",
        translated_text: "Se ordenó la lista de reproducción '{value1}' por criterios compuestos.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.sorted_playlist_by",
        translated_text: "Se ordenó la lista de reproducción '{value1}' por {value2}.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.unable_to_sort_playlist",
        translated_text: "No se pudo ordenar la lista de reproducción: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.click_to_sort_and_persist_playlist_order_shift_click_adds",
        translated_text: "Haga clic para ordenar y conservar el orden de la lista de reproducción. Mayús-clic agrega o cambia una clave de orden secundaria.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.policy_name_shader_path",
        translated_text: "Nombre de política: {value1}\\\nShader: {value2}\\\nRuta: {value3}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.selected_policy_in_playlist",
        translated_text: "Se seleccionó la política '{value1}' en la lista de reproducción '{value2}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.remove_policy",
        translated_text: "Eliminar política",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.removed_policy_from_playlist",
        translated_text: "Se eliminó la política '{value1}' de la lista de reproducción.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.policy_is_no_longer_a_member_of_this_playlist",
        translated_text: "La política ya no pertenece a esta lista de reproducción.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.unable_to_remove_policy_from_playlist",
        translated_text: "No se pudo eliminar la política de la lista de reproducción: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.add_policy",
        translated_text: "Agregar política",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.removed_policy_from_playlist_2",
        translated_text: "Se eliminó la política '{value1}' de la lista de reproducción '{value2}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.policy_was_not_present_in_playlist",
        translated_text: "La política '{value1}' no estaba presente en la lista de reproducción '{value2}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.move_up",
        translated_text: "Mover arriba",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.moved_policy_up",
        translated_text: "Se movió la política '{value1}' hacia arriba.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.unable_to_move_policy",
        translated_text: "No se pudo mover la política: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.move_down",
        translated_text: "Mover abajo",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.moved_policy_down",
        translated_text: "Se movió la política '{value1}' hacia abajo.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.add_to_playlist_2",
        translated_text: "Agregar a lista de reproducción",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.add_policy_to_an_existing_playlist",
        translated_text: "Agregar la política '{value1}' a una lista de reproducción existente.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.this_policy_is_already_a_member_of_every_playlist",
        translated_text: "Esta política ya pertenece a todas las listas de reproducción.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.selected_playlist_3",
        translated_text: "lista de reproducción seleccionada",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.added_policy_to_playlist",
        translated_text: "Se agregó la política '{value1}' a la lista de reproducción '{value2}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.policy_is_already_a_member_of_playlist",
        translated_text: "La política '{value1}' ya pertenece a la lista de reproducción '{value2}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.unable_to_add_policy_to_playlist",
        translated_text: "No se pudo agregar la política a la lista de reproducción: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.no_policies_available",
        translated_text: "No hay políticas disponibles",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.add_policy_to_playlist",
        translated_text: "Agregar política a lista de reproducción",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.all_available_policies_are_already_members_of_this_playlist",
        translated_text: "Todas las políticas disponibles ya pertenecen a esta lista de reproducción.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.selected_policy",
        translated_text: "Política seleccionada",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.added_policy_to_playlist_2",
        translated_text: "Se agregó la política '{value1}' a la lista de reproducción.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.that_policy_is_already_a_member_of_the_playlist",
        translated_text: "Esa política ya pertenece a la lista de reproducción.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.playlist_name_2",
        translated_text: "Nombre de lista de reproducción:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.description_optional",
        translated_text: "Descripción (opcional):",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.created_playlist",
        translated_text: "Se creó la lista de reproducción '{value1}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.edit_the_playlist_name_and_description_playlist_membership_and_policy",
        translated_text: "Editar el nombre y la descripción de la lista de reproducción. La pertenencia y el orden de las políticas no cambian.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.updated_playlist",
        translated_text: "Se actualizó la lista de reproducción '{value1}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.shader_policies_and_shader_files_will_not_be_deleted",
        translated_text: "Las políticas de shader y los archivos de shader no se eliminarán.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.deleted_playlist",
        translated_text: "Se eliminó la lista de reproducción '{value1}'.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.unable_to_delete_playlist",
        translated_text: "No se pudo eliminar la lista de reproducción '{value1}': {value2}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.render_controls",
        translated_text: "Controles de renderizado",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.fps_max",
        translated_text: "FPS (Máx.)",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.fps",
        translated_text: "{value1} FPS",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.click_to_include_fps_in_bulk_edit",
        translated_text: "Haga clic para incluir FPS en Edición masiva",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.click_to_exclude_fps_from_bulk_edit",
        translated_text: "Haga clic para excluir FPS de Edición masiva",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.click_the_numeric_fps_value_to_enable_this_slider_for",
        translated_text: "Haga clic en el valor numérico de FPS para habilitar este control deslizante para Edición masiva.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.set_the_maximum_rendering_frame_rate_hold_shift_for_fine",
        translated_text: "Establezca la velocidad máxima de fotogramas de renderizado. Mantenga Mayús para un ajuste preciso.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.animation_speed",
        translated_text: "Velocidad de animación",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.click_to_include_animation_speed_in_bulk_edit",
        translated_text: "Haga clic para incluir Velocidad de animación en Edición masiva",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.click_to_exclude_animation_speed_from_bulk_edit",
        translated_text: "Haga clic para excluir Velocidad de animación de Edición masiva",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.click_the_numeric_animation_speed_value_to_enable_this_slider",
        translated_text: "Haga clic en el valor numérico de Velocidad de animación para habilitar este control deslizante para Edición masiva.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.adjust_animation_speed_on_a_logarithmic_scale_the_slider_midpoint",
        translated_text: "Ajuste la velocidad de animación en una escala no lineal simétrica. Arrastre a la izquierda para invertirla, al centro en 0x para pausar la animación o a la derecha para avanzar. Mantenga Mayús para un ajuste preciso.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.starting_offset",
        translated_text: "Desplazamiento inicial",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.starting_offset_is_not_available_during_bulk_edit",
        translated_text: "El Desplazamiento inicial no está disponible durante la Edición masiva.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.drag_to_choose_where_the_shader_begins_hold_shift_while",
        translated_text: "Arrastre para elegir dónde comienza el shader. Mantenga Mayús mientras arrastra para un ajuste 10 veces más preciso.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.render_scale",
        translated_text: "Escala de renderizado",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.click_to_include_render_scale_in_bulk_edit",
        translated_text: "Haga clic para incluir Escala de renderizado en Edición masiva",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.click_to_exclude_render_scale_from_bulk_edit",
        translated_text: "Haga clic para excluir Escala de renderizado de Edición masiva",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.click_the_numeric_render_scale_value_to_enable_this_slider",
        translated_text: "Haga clic en el valor numérico de Escala de renderizado para habilitar este control deslizante para Edición masiva.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.change_internal_rendering_resolution_lower_values_improve_performance_higher_values",
        translated_text: "Cambie la resolución interna de renderizado. Los valores menores mejoran el rendimiento; los mayores mejoran la calidad.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.set_the_number_of_graphical_elements_used_to_generate_the",
        translated_text: "Establezca el número de elementos gráficos usados para generar la textura procedural.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.unable_to_generate_texture_thumbnail",
        translated_text: "No se pudo generar la miniatura de textura: {value1}",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.texture_preview_unavailable",
        translated_text: "Vista previa de textura no disponible",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.palette_color",
        translated_text: "Color de paleta:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.custom_color",
        translated_text: "Color personalizado",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.choose_a_curated_palette_color_the_selected_color_is_written",
        translated_text: "Elija un color de paleta seleccionado. El color seleccionado se escribe en el campo hexadecimal.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.enter_a_palette_color_using_six_digit_hexadecimal_notation_rrggbb",
        translated_text: "Introduzca un color de paleta usando notación hexadecimal de seis dígitos (#rrggbb).",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.policy_actions",
        translated_text: "Acciones de política",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.save_the_current_per_shader_policy_after_all_mandatory_information",
        translated_text: "Guardar la política actual específica del shader después de proporcionar toda la información obligatoria.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.permanently_remove_the_shader_file_after_confirmation",
        translated_text: "Eliminar permanentemente el archivo del shader después de la confirmación.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.about_shader_policies",
        translated_text: "Acerca de las políticas de shader",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.a_shader_policy_determines_how_the_selected_shader_is_rendered",
        translated_text: "Una política de shader determina cómo se renderiza el shader seleccionado como protector de pantalla o fondo de pantalla.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.policy_unsaved_changes",
        translated_text: "Política: Cambios sin guardar",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.bulk_create.usable_shader_selected_one",
        translated_text: "Se seleccionó {value1} shader utilizable.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.bulk_create.usable_shaders_selected_many",
        translated_text: "Se seleccionaron {value1} shaders utilizables.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.bulk_create.texture_shader_detected_one",
        translated_text: "Se detectó {value1} shader con texturas habilitadas.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.bulk_create.texture_shaders_detected_many",
        translated_text: "Se detectaron {value1} shaders con texturas habilitadas.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.bulk_create.rejected_shader_one",
        translated_text: "No se pudo analizar {value1} shader seleccionado y no se incluirá.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.bulk_create.rejected_shaders_many",
        translated_text: "No se pudieron analizar {value1} shaders seleccionados y no se incluirán.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.bulk_edit.texture_settings_one",
        translated_text: "La configuración de Textura y Paleta se aplicará a {value1} shader con texturas habilitadas.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.bulk_edit.texture_settings_many",
        translated_text: "La configuración de Textura y Paleta se aplicará a {value1} shaders con texturas habilitadas.",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "qbe.field.policy_name",
        translated_text: "Nombre de política",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.field.playlist_name",
        translated_text: "Nombre de lista de reproducción",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.field.shader_added_date",
        translated_text: "Fecha de adición del shader",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.field.policy_created_date",
        translated_text: "Fecha de creación de política",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.field.policy_modified_date",
        translated_text: "Fecha de modificación de política",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.field.playlist_created_date",
        translated_text: "Fecha de creación de lista",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.field.playlist_modified_date",
        translated_text: "Fecha de modificación de lista",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.field.shader_filename",
        translated_text: "Nombre de archivo del shader",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.field.shader_type",
        translated_text: "Tipo de shader",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.field.policy_target",
        translated_text: "Destino de política",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.field.status",
        translated_text: "Estado",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.field.texture",
        translated_text: "Textura",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.field.palette",
        translated_text: "Paleta",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.field.rendered_fps",
        translated_text: "FPS renderizados",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.field.animation_speed",
        translated_text: "Velocidad de animación",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.field.starting_offset",
        translated_text: "Desplazamiento inicial",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.field.render_scale",
        translated_text: "Escala de renderizado",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.field.anti_aliasing",
        translated_text: "Antialiasing",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.field.dithering",
        translated_text: "Tramado",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.field.color_precision",
        translated_text: "Precisión de color",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.field.audiovisual_effect",
        translated_text: "Efecto audiovisual",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.field.invert_frequency_mapping",
        translated_text: "Invertir asignación de frecuencia",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.operator.is",
        translated_text: "es",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.operator.eq",
        translated_text: "igual",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.operator.ne",
        translated_text: "distinto",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.operator.like",
        translated_text: "como",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.operator.not_like",
        translated_text: "no como",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.operator.lt",
        translated_text: "menor que",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.operator.le",
        translated_text: "menor o igual",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.operator.gt",
        translated_text: "mayor que",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.operator.ge",
        translated_text: "mayor o igual",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.conditional.and",
        translated_text: "Y",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "qbe.conditional.or",
        translated_text: "O",
    },

    FactoryTranslation {
        locale: "es-US",
        key: "editor.tab.policies",
        translated_text: "Políticas",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.tab.playlists",
        translated_text: "Listas de reproducción",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.tab.rendering",
        translated_text: "Renderizado",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.tab.textures",
        translated_text: "Texturas",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.tab.post_processing",
        translated_text: "Posprocesamiento",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.tab.configuration",
        translated_text: "Configuración",
    },




    // Editor-layout localization additions synchronized from the canonical catalog.
    FactoryTranslation {
        locale: "es-US",
        key: "common.add",
        translated_text: "Agregar",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "common.create",
        translated_text: "Crear",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "common.delete",
        translated_text: "Eliminar",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "common.no",
        translated_text: "No",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "common.save",
        translated_text: "Guardar",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "common.yes",
        translated_text: "Sí",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.clone_policy_description",
        translated_text: "Crea una nueva política con el mismo shader, destino y configuración.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.create_playlist_description",
        translated_text: "Cree una lista de reproducción para agrupar políticas de shader.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.delete_playlist",
        translated_text: "Eliminar lista de reproducción",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.delete_policy_menu",
        translated_text: "Eliminar política...",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.delete_shader_menu",
        translated_text: "Eliminar sombreador...",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.delete_this_playlist",
        translated_text: "¿Eliminar esta lista de reproducción?",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.delete_this_policy",
        translated_text: "Eliminar esta política de {value1}:",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.description",
        translated_text: "Descripción",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.policy_label",
        translated_text: "Política",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.primitives",
        translated_text: "Primitivas",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.select_playlist_to_view_policies",
        translated_text: "Seleccione una lista de reproducción para ver sus políticas.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.select_policy_target_before_saving_modified_policy",
        translated_text: "Seleccione un destino de política antes de guardar la política modificada.",
    },
    FactoryTranslation {
        locale: "es-US",
        key: "editor.select_policy_to_add_to_playlist",
        translated_text: "Seleccione una política de shader existente para agregarla a esta lista de reproducción.",
    },
    FactoryTranslation { locale: "es-US", key: "maker.ui.0044513e75c3", translated_text: "Estado del grafo" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.01315e14a32c", translated_text: "Directorio de exportación:" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.02c2e4fb7a3e", translated_text: "Eliminar módulo" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.091f4b8e2db6", translated_text: "No hay proyectos recientes" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.0e9161011702", translated_text: "Actualizar" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.102206f22c80", translated_text: "Notas de comportamiento" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.11ffb803a62a", translated_text: "Vivacidad del color" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.13ff8507f37b", translated_text: "Limpiar grafo" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.1509f561f241", translated_text: "Guardar" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.151b020315d3", translated_text: "Complejidad visual" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.16d64a72d94b", translated_text: "Arrastre de salida a entrada para conectar · también puede hacer clic · arrastre los encabezados para mover nodos" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.19766ed6ccb2", translated_text: "Cancelar" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.1ca4aa68cfa5", translated_text: "Nuevo proyecto    Ctrl+N" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.2016464d41e0", translated_text: "Cancelar descubrimiento" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.213778b10250", translated_text: "Ningún proyecto abierto" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.21c71f11d8a9", translated_text: "Restablecer solo el punto de control del intervalo seleccionado. Se conservan los demás intervalos y miniaturas." },
    FactoryTranslation { locale: "es-US", key: "maker.ui.2379ba387695", translated_text: "Guardar proyecto    Ctrl+S" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.23b5311b4e1b", translated_text: "No se eliminarán los proyectos guardados, shaders exportados ni definiciones de módulos." },
    FactoryTranslation { locale: "es-US", key: "maker.ui.25e660af494e", translated_text: "Desplazar pestañas a la izquierda" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.306b7af8bbad", translated_text: "Guardar proyecto como    Ctrl+Shift+S" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.31c68af456b8", translated_text: "Campos invocables" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.33883f8ea844", translated_text: "Actividad de movimiento" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.3664895579f0", translated_text: "Exportar" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.3973b56e8918", translated_text: "Interés visual" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.3a025ccee39f", translated_text: "Examinar código del módulo" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.3a78695388b3", translated_text: "Inicio" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.3b7ea51793e9", translated_text: "Borrar búsqueda" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.3cd90103da10", translated_text: "Máx. enumeraciones" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.404cc165561c", translated_text: "Cancelar conexión" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.40527b02838b", translated_text: "Exportar código GLSL    Ctrl+Shift+X" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.40a5f2e34ddb", translated_text: "Cambios sin guardar" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.4178c18a6717", translated_text: "Cerrar todos los proyectos    Ctrl+Shift+C" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.4219a35f948c", translated_text: "Optimizar rutas    Ctrl+<" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.421c37653ead", translated_text: "Confirmar reemplazo" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.43dd1df32406", translated_text: "Conexiones (más primero)" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.44853ad561a6", translated_text: "Máx. conexiones" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.464c4ffd019e", translated_text: "Editar" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.4a6602f5cb2b", translated_text: "Rehacer rutas" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.4b54b8f18948", translated_text: "Usos típicos" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.4c682ef8e53f", translated_text: "No hay módulos de terceros instalados" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.4f0b83a3d94d", translated_text: "Abrir proyecto    Ctrl+O" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.50009ce1da4d", translated_text: "Archivo" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.5149b043ada2", translated_text: "Abrir gestor de efectos" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.55490a4bf3a8", translated_text: "Subir" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.565961f0a9b3", translated_text: "Exportar el grafo actual como shader GLSL:" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.5878b56b18ae", translated_text: "Acercar    Ctrl++" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.5c1e697902d8", translated_text: "Ordenar miniaturas" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.5c2959a878b9", translated_text: "¿Restablecer enumeración?" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.5c930994b935", translated_text: "Curado por:" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.5ded6911f332", translated_text: "Exportar archivo GLSL" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.6125986a7ab1", translated_text: "Iniciar descubrimiento" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.66b2710c4c35", translated_text: "Ninguno (nodo terminal)" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.66b2e2df3f0a", translated_text: "Alejar    Ctrl+-" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.68a403d673cc", translated_text: "Cerrar proyecto    Ctrl+C" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.6919d5ac6e19", translated_text: "Buscar módulos..." },
    FactoryTranslation { locale: "es-US", key: "maker.ui.6cc8519b9158", translated_text: "Ir" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.6fbe242c5247", translated_text: "Deshacer rutas" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.7270e832648c", translated_text: "Exportar código GLSL" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.736051260a19", translated_text: "Atribución opcional de la composición." },
    FactoryTranslation { locale: "es-US", key: "maker.ui.75c71fef516f", translated_text: "Abrir editor de parámetros" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.783e4b239d4d", translated_text: "Salir    Ctrl+Q" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.7abc49dfa87b", translated_text: "Entradas" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.7c883d43d338", translated_text: "Eliminar proyecto de Maker" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.7d9eb7acb13e", translated_text: "Cerrar" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.7f6c3da9dbde", translated_text: "Conservar existente" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.84d7179bd149", translated_text: "Descartar perderá los cambios desde el último guardado." },
    FactoryTranslation { locale: "es-US", key: "maker.ui.862996056422", translated_text: "Eliminar proyecto" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.89bc8683aec1", translated_text: "Nombre de archivo:" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.8b30574455fb", translated_text: "Nombre de archivo:" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.8e6e2216382b", translated_text: "Restablecer zoom (100 %)    Ctrl+0" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.901b77e56d66", translated_text: "Copiar GLSL" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.989f61110446", translated_text: "Eliminar proyecto    Ctrl+Shift+D" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.995d94a6cc6a", translated_text: "Deshacer eliminación" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.9f4fb64396bd", translated_text: "Exportar archivo GLSL    Ctrl+X" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.a6b3283eb666", translated_text: "Carpeta:" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.aa523f9f2b6a", translated_text: "Nueva pestaña de proyecto" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.afc6fda500fb", translated_text: "Solo se descartará el punto de control de este intervalo de conexiones." },
    FactoryTranslation { locale: "es-US", key: "maker.ui.b3823bfc1938", translated_text: "Mín. conexiones" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.b550a1a42934", translated_text: "Cerrar editor de parámetros" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.bdfd3e23ab5c", translated_text: "Ajustar zoom    Ctrl+Shift+F" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.c203874718f9", translated_text: "El grafo actual permanecerá abierto." },
    FactoryTranslation { locale: "es-US", key: "maker.ui.c4b3de6d11f9", translated_text: "Entropía espacial" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.c8b0bf3e4f02", translated_text: "Restablecer enumeración" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.c90cd9c39f20", translated_text: "Desplazar pestañas a la derecha" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.d2a7bc1f0427", translated_text: "Formato de exportación:" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.d4e9a8e12111", translated_text: "Iniciar Screenshaver" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.d53c33d74945", translated_text: "La compatibilidad externa depende de las funciones GLSL; aún no se ha verificado en ejecución." },
    FactoryTranslation { locale: "es-US", key: "maker.ui.d677edf2fbd8", translated_text: "Centrar grafo" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.d6c8c9bfb989", translated_text: "Explore una carpeta, seleccione un proyecto .smprj o escriba un nombre de archivo." },
    FactoryTranslation { locale: "es-US", key: "maker.ui.db548f402544", translated_text: "Orden de descubrimiento" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.dc937b598926", translated_text: "Ninguno" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.dcc839a4015c", translated_text: "Ver" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.e51a4a69f2e9", translated_text: "Cerrar miniatura" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.e68b36b17cbd", translated_text: "Parámetros" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.e7ce99764a2d", translated_text: "Salidas" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.e916747290bd", translated_text: "Contraste perceptual" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.ea93d6a262ec", translated_text: "Herramientas" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.ea99302e4c7a", translated_text: "+Agregar todos los módulos al grafo" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.eb1a70e39274", translated_text: "Descartar" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.eb6c0096f34d", translated_text: "Máx. candidatos GLSL" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.ed077f3d8125", translated_text: "Abrir" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.f4dd4abf7ae7", translated_text: "Rehacer eliminación" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.f840e5b2e31e", translated_text: "Agregar módulos faltantes (excepto Universal Test) sin conexiones" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.f991560c865e", translated_text: "Eliminar módulos huérfanos    Ctrl+>" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.fa8f2b6c07fb", translated_text: "Copiar al portapapeles" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.fc8a920f27dc", translated_text: "Abrir proyecto reciente" },
    FactoryTranslation { locale: "es-US", key: "maker.ui.ff59d5ab0f6e", translated_text: "Conexiones" },
    FactoryTranslation { locale: "es-US", key: "maker.category.animation.name", translated_text: "Animación" },
    FactoryTranslation { locale: "es-US", key: "maker.category.animation.description", translated_text: "Osciladores, envolventes, curvas temporales y controladores de animación." },
    FactoryTranslation { locale: "es-US", key: "maker.category.artistic_rendition.name", translated_text: "Representación artística" },
    FactoryTranslation { locale: "es-US", key: "maker.category.artistic_rendition.description", translated_text: "Ilustración procedural, estilización, grabado y otros tratamientos artísticos." },
    FactoryTranslation { locale: "es-US", key: "maker.category.camera.name", translated_text: "Cámara" },
    FactoryTranslation { locale: "es-US", key: "maker.category.camera.description", translated_text: "Trayectorias, orientaciones y modelos de proyección de rayos." },
    FactoryTranslation { locale: "es-US", key: "maker.category.color.name", translated_text: "Color" },
    FactoryTranslation { locale: "es-US", key: "maker.category.color.description", translated_text: "Paletas, degradados, conversiones y ajustes de color." },
    FactoryTranslation { locale: "es-US", key: "maker.category.compositing.name", translated_text: "Composición" },
    FactoryTranslation { locale: "es-US", key: "maker.category.compositing.description", translated_text: "Mezcla, enmascara y combina colores, campos y capas." },
    FactoryTranslation { locale: "es-US", key: "maker.category.coordinates.name", translated_text: "Coordenadas" },
    FactoryTranslation { locale: "es-US", key: "maker.category.coordinates.description", translated_text: "Sistemas de coordenadas, mapeos y transformaciones espaciales." },
    FactoryTranslation { locale: "es-US", key: "maker.category.dynamics.name", translated_text: "Dinámica" },
    FactoryTranslation { locale: "es-US", key: "maker.category.dynamics.description", translated_text: "Movimiento analítico, flujos, caos y deformación espacial." },
    FactoryTranslation { locale: "es-US", key: "maker.category.environment.name", translated_text: "Entorno" },
    FactoryTranslation { locale: "es-US", key: "maker.category.environment.description", translated_text: "Entornos procedurales, cielo y efectos ambientales." },
    FactoryTranslation { locale: "es-US", key: "maker.category.fields.name", translated_text: "Campos" },
    FactoryTranslation { locale: "es-US", key: "maker.category.fields.description", translated_text: "Campos escalares y espaciales para estructuras y sombreado procedurales." },
    FactoryTranslation { locale: "es-US", key: "maker.category.fractals.name", translated_text: "Fractales" },
    FactoryTranslation { locale: "es-US", key: "maker.category.fractals.description", translated_text: "Estructuras matemáticas recursivas e iterativas y patrones autosimilares." },
    FactoryTranslation { locale: "es-US", key: "maker.category.geometry.name", translated_text: "Geometría" },
    FactoryTranslation { locale: "es-US", key: "maker.category.geometry.description", translated_text: "Primitivas, curvas, superficies, campos de distancia y construcciones espaciales." },
    FactoryTranslation { locale: "es-US", key: "maker.category.lighting.name", translated_text: "Iluminación" },
    FactoryTranslation { locale: "es-US", key: "maker.category.lighting.description", translated_text: "Iluminación, sombras y respuestas analíticas de sombreado." },
    FactoryTranslation { locale: "es-US", key: "maker.category.materials.name", translated_text: "Materiales" },
    FactoryTranslation { locale: "es-US", key: "maker.category.materials.description", translated_text: "Reflectancia, dispersión y apariencia de superficies." },
    FactoryTranslation { locale: "es-US", key: "maker.category.math.name", translated_text: "Matemáticas" },
    FactoryTranslation { locale: "es-US", key: "maker.category.math.description", translated_text: "Funciones matemáticas, respuestas numéricas y utilidades escalares." },
    FactoryTranslation { locale: "es-US", key: "maker.category.noise.name", translated_text: "Ruido" },
    FactoryTranslation { locale: "es-US", key: "maker.category.noise.description", translated_text: "Funciones de ruido procedural aleatorio, coherente y multiescala." },
    FactoryTranslation { locale: "es-US", key: "maker.category.optics.name", translated_text: "Óptica" },
    FactoryTranslation { locale: "es-US", key: "maker.category.optics.description", translated_text: "Refracción, difracción, interferencia y otros fenómenos ópticos." },
    FactoryTranslation { locale: "es-US", key: "maker.category.particles.name", translated_text: "Partículas" },
    FactoryTranslation { locale: "es-US", key: "maker.category.particles.description", translated_text: "Distribuciones analíticas de partículas y efectos procedurales similares." },
    FactoryTranslation { locale: "es-US", key: "maker.category.patterns.name", translated_text: "Patrones" },
    FactoryTranslation { locale: "es-US", key: "maker.category.patterns.description", translated_text: "Motivos repetidos, teselados, cuadrículas y estructuras ornamentales." },
    FactoryTranslation { locale: "es-US", key: "maker.category.procedural_textures.name", translated_text: "Texturas procedurales" },
    FactoryTranslation { locale: "es-US", key: "maker.category.procedural_textures.description", translated_text: "Texturas matemáticas autónomas sin imágenes externas." },
    FactoryTranslation { locale: "es-US", key: "maker.category.test.name", translated_text: "Pruebas" },
    FactoryTranslation { locale: "es-US", key: "maker.category.test.description", translated_text: "Módulos de diagnóstico para probar grafos y shaders." },
    FactoryTranslation { locale: "es-US", key: "maker.category.third-party.name", translated_text: "Terceros" },
    FactoryTranslation { locale: "es-US", key: "maker.category.third-party.description", translated_text: "Módulos comunitarios instalados localmente, no proporcionados por Screenshaver." },
    FactoryTranslation { locale: "es-US", key: "maker.category.volumetrics.name", translated_text: "Volumetría" },
    FactoryTranslation { locale: "es-US", key: "maker.category.volumetrics.description", translated_text: "Densidad procedural, niebla, gas y efectos de luz volumétrica." },
    FactoryTranslation { locale: "es-US", key: "maker.category.unresolved.name", translated_text: "Sin resolver" },
    FactoryTranslation { locale: "es-US", key: "maker.category.unresolved.description", translated_text: "Definiciones ausentes o inválidas conservadas en el proyecto." },
    FactoryTranslation { locale: "es-US", key: "maker.category.other.description", translated_text: "Otros módulos procedurales." },
    FactoryTranslation { locale: "es-US", key: "maker.detail.third_party", translated_text: "Este es un módulo de terceros, no proporcionado por Screenshaver" },
    FactoryTranslation { locale: "es-US", key: "maker.detail.official", translated_text: "Biblioteca oficial de Screenshaver" },
    FactoryTranslation { locale: "es-US", key: "maker.detail.copy_report", translated_text: "Copiar informe" },
    FactoryTranslation { locale: "es-US", key: "maker.detail.add_category", translated_text: "Agregar todos los módulos de {0} al grafo" },
    FactoryTranslation { locale: "es-US", key: "maker.detail.category", translated_text: "Categoría: {0}" },
    FactoryTranslation { locale: "es-US", key: "maker.detail.created", translated_text: "Creado por: {0}" },
    FactoryTranslation { locale: "es-US", key: "maker.detail.email", translated_text: "Correo del creador: {0}" },
    FactoryTranslation { locale: "es-US", key: "maker.detail.attributed", translated_text: "Atribuido a: {0}" },
    FactoryTranslation { locale: "es-US", key: "maker.detail.examined", translated_text: "Total de estados examinados: {0}" },
    FactoryTranslation { locale: "es-US", key: "maker.detail.valid", translated_text: "Configuraciones estructuralmente válidas: {0}" },
    FactoryTranslation { locale: "es-US", key: "maker.detail.wires", translated_text: "Conexiones: {0}" },
    FactoryTranslation { locale: "es-US", key: "maker.detail.analysis", translated_text: "Análisis: {0}" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.1", translated_text: "Nueva pestaña de proyecto creada" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.2", translated_text: "Todos los proyectos cerrados" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.3", translated_text: "Ningún proyecto abierto" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.4", translated_text: "Proyecto cerrado" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.5", translated_text: "Miniatura cargada; seleccione otro candidato para reemplazarla o guarde para conservarla" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.6", translated_text: "Grafo vaciado; se conservó Output Color" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.7", translated_text: "Módulos huérfanos restaurados; miniaturas conservadas" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.8", translated_text: "Eliminación de huérfanos reaplicada" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.9", translated_text: "Disposición anterior restaurada" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.10", translated_text: "Disposición de conexiones reaplicada" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.11", translated_text: "Conexión cancelada" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.12", translated_text: "Falta la instantánea de descubrimiento" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.13", translated_text: "El directorio de exportación no puede estar vacío" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.14", translated_text: "Copiando GLSL del proyecto activo al portapapeles" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.15", translated_text: "JSON del módulo copiado al portapapeles" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.16", translated_text: "GLSL del proyecto activo copiado al portapapeles" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.17", translated_text: "Informe de análisis copiado al portapapeles" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.18", translated_text: "Arrastre cancelado (suelte sobre un puerto de entrada)" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.19", translated_text: "Error al guardar: {0}" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.20", translated_text: "Error al abrir: {0}" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.21", translated_text: "Error al eliminar: {0}" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.22", translated_text: "Error al generar GLSL: {0}" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.23", translated_text: "Error al exportar GLSL: {0}" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.24", translated_text: "Conexión rechazada: {0}" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.25", translated_text: "No se puede listar la carpeta: {0}" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.26", translated_text: "No se puede abrir el directorio: {0}" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.27", translated_text: "Error al copiar al portapapeles: {0}" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.28", translated_text: "Error al copiar GLSL: {0}" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.29", translated_text: "Error al copiar JSON del módulo: {0}" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.30", translated_text: "Abriendo proyecto {0}" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.31", translated_text: "Proyecto guardado {0}" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.32", translated_text: "Proyecto eliminado {0}" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.33", translated_text: "Abriendo proyecto reciente {0}" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.34", translated_text: "GLSL exportado a {0}" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.35", translated_text: "Nodos: {0} / Conexiones: {1}" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.36", translated_text: "Módulos: {0}" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.37", translated_text: "Lote de descubrimiento {0}: {1} / {2} estados" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.38", translated_text: "Evaluados: {0} · rechazados: {1} · conservados: {2}" },
    FactoryTranslation { locale: "es-US", key: "maker.dynamic.39", translated_text: "Objetivo GLSL alcanzado: {0} / {1} aptos; miniaturas conservadas: {2}" },
    FactoryTranslation { locale: "es-US", key: "maker.interface4.1", translated_text: "Zoom actual del grafo (100% = escala real)" },
    FactoryTranslation { locale: "es-US", key: "maker.interface4.2", translated_text: "Ancho × alto del espacio del grafo en píxeles lógicos; se amplía al navegar" },
    FactoryTranslation { locale: "es-US", key: "maker.interface4.3", translated_text: "Expandir todo" },
    FactoryTranslation { locale: "es-US", key: "maker.interface4.4", translated_text: "Contraer todo" },
    FactoryTranslation { locale: "es-US", key: "maker.interface4.5", translated_text: "Agregar nodos al grafo:" },
    FactoryTranslation { locale: "es-US", key: "maker.interface4.6", translated_text: "Arrastre una salida a una entrada compatible o haga clic en la salida y luego en la entrada. Cada salida admite varios destinos; cada entrada tiene una fuente." },
    FactoryTranslation { locale: "es-US", key: "maker.interface4.7", translated_text: "Analizando candidato..." },
    FactoryTranslation { locale: "es-US", key: "maker.interface4.8", translated_text: "Analizar" },
    FactoryTranslation { locale: "es-US", key: "maker.interface4.9", translated_text: "Conexiones tipadas válidas; sin ciclos" },
    FactoryTranslation { locale: "es-US", key: "maker.interface4.10", translated_text: "GLSL 330 core generado por el grafo · la vista previa conserva el último programa válido si hay errores" },
    FactoryTranslation { locale: "es-US", key: "maker.interface4.11", translated_text: "⚙ Parámetros ↗" },
    FactoryTranslation { locale: "es-US", key: "maker.interface4.12", translated_text: "Exploración de prueba: rango numérico ampliado (3×), Mayús para ajuste fino." },
    FactoryTranslation { locale: "es-US", key: "maker.interface4.13", translated_text: "Ningún candidato superó los límites de tamaño y riesgo de ejecución; evaluación GPU no disponible para este lote." },
    FactoryTranslation { locale: "es-US", key: "maker.interface4.14", translated_text: "{0}{1}\n{2}{3}{4}\nArrastre la barra de título para mover el módulo" },
    FactoryTranslation { locale: "es-US", key: "maker.interface4.15", translated_text: "¿Restablecer la enumeración para {0}–{1} conexiones?" },
    FactoryTranslation { locale: "es-US", key: "maker.interface4.16", translated_text: "¿Eliminar permanentemente el archivo {0}?" },
    FactoryTranslation { locale: "es-US", key: "maker.interface4.17", translated_text: "¿Guardar cambios en {0}.smprj antes de continuar?" },
    FactoryTranslation { locale: "es-US", key: "maker.interface4.18", translated_text: "Cerrar {0}" },
    FactoryTranslation { locale: "es-US", key: "maker.interface4.19", translated_text: "Módulos: {0}" },
    FactoryTranslation { locale: "es-US", key: "maker.interface4.20", translated_text: "Visibles: {0} · pendientes: {1}" },
    FactoryTranslation { locale: "es-US", key: "maker.interface4.21", translated_text: "Descubrimiento CPU completo: {0} grafos seleccionados (límite de almacenamiento bruto: {1}). No se generó GLSL." },
    FactoryTranslation { locale: "es-US", key: "maker.interface4.22", translated_text: "Lote GPU en cola: {0} grafos; aptos para GLSL {1} / {2}" },
    FactoryTranslation { locale: "es-US", key: "maker.interface4.23", translated_text: "Entrada {0} ({1})\nUna conexión entrante; una fuente nueva reemplaza la anterior." },
    FactoryTranslation { locale: "es-US", key: "maker.interface4.24", translated_text: "Salida {0} ({1})\nSe permiten varios destinos. Haga clic o arrastre a una entrada." },
    FactoryTranslation { locale: "es-US", key: "maker.interface4.25", translated_text: "\nConectado actualmente." },
    FactoryTranslation { locale: "es-US", key: "maker.interface4.26", translated_text: "\nCompatible: conecte aquí." },
    FactoryTranslation { locale: "es-US", key: "maker.interface4.27", translated_text: "\nHaga clic primero en una salida; haga clic en esta entrada sin fuente para desconectar." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.output.color.description", translated_text: "Salida RGB final del fragmento para la vista previa del shader en vivo." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.output.color.uses", translated_text: "Conecte una salida Color3 para mostrar el shader resultante." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.output.color.notes", translated_text: "Solo se permite un nodo terminal; si la salida está desconectada, se muestra un color oscuro de respaldo." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.2nd_order_distance_extractor.description", translated_text: "Diferencia entre la segunda distancia más cercana y la más cercana de cuatro distancias escalares, conservando el orden de distancias de Abstract Plane." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.2nd_order_distance_extractor.uses", translated_text: "Límites de celdas y patrones celulares biselados." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.2nd_order_distance_extractor.notes", translated_text: "Sin dependencia de texturas externas." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.adaptive_procedural_ray_traversal.description", translated_text: "Recorre un campo escalar 3D conectado que depende de la posición, con pasos adaptativos acotados y acumulación de respuesta ponderada por la opacidad." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.adaptive_procedural_ray_traversal.uses", translated_text: "Estructuras volumétricas procedurales, trayectorias luminosas, túneles y campos escalares que no son SDF." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.adaptive_procedural_ray_traversal.notes", translated_text: "Requiere un Field 3D invocable conectado. El campo se vuelve a muestrear en cada posición del rayo. La respuesta es exp(-abs(field)*Response Sharpness); las longitudes de paso positivas varían entre Minimum Step y Maximum Step. La acumulación utiliza opacidad exponencial y transmitancia, no intersecciones con superficies SDF. Como máximo 96 iteraciones. Las direcciones de rayo inválidas o de longitud cero producen una respuesta nula y ningún recorrido." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.angular_modulated_radial_band_field_2d.description", translated_text: "Bandas radiales periódicas desplazadas angularmente; el residuo no es una distancia euclidiana exacta. Las frecuencias angulares se redondean para garantizar la continuidad en la unión." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.angular_modulated_radial_band_field_2d.uses", translated_text: "Campo 2D de bandas radiales moduladas angularmente." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.angular_modulated_radial_band_field_2d.notes", translated_text: "Bandas radiales periódicas desplazadas angularmente; el residuo no es una distancia euclidiana exacta. Las frecuencias angulares se redondean para garantizar la continuidad en la unión." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.animated_metaball_field_2d.description", translated_text: "Densidad implícita gaussiana animada con gradiente espacial analítico." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.animated_metaball_field_2d.uses", translated_text: "Campos procedurales y composición de materiales." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.animated_metaball_field_2d.notes", translated_text: "Las frecuencias de movimiento y pulsación se expresan en ciclos por unidad de tiempo. Las extensiones limitan el desplazamiento del centro. Los extremos del radio se ordenan antes de la pulsación. La forma combina las distancias euclidiana y de Chebyshev; en caso de empate se utiliza el subgradiente medio. La normal trata la densidad como altura, no como una superficie 3D exacta. La densidad no se limita. El tiempo y las coordenadas están acotados." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.animated_spatial_network_field_2d.description", translated_text: "Vértices de una retícula en movimiento determinista y segmentos de conexión finitos con intensidad puntual pulsante." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.animated_spatial_network_field_2d.uses", translated_text: "Redes animadas, constelaciones, mallas geométricas y cuadrículas luminosas." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.animated_spatial_network_field_2d.notes", translated_text: "Los anchos y radios se expresan en unidades de celda; las distancias, en unidades de entrada. El desplazamiento se limita a 0.45 celdas por eje. El resplandor puntual disminuye hasta cero entre 1.5 y 2 celdas para garantizar un soporte finito. El multiplicador de pulsación escala la intensidad puntual. La evaluación del vecindario está acotada; varias salidas conectadas pueden repetir el cálculo." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.anisotropic_radial_glow_field_2d.description", translated_text: "Métrica elíptica rotada; desplazamiento angular en grados. Las respuestas recíproca, exponencial y gaussiana utilizan el exponente como potencia de respuesta. La intensidad normalizada es una atenuación de amplitud unitaria, independiente del multiplicador de intensidad. Un multiplicador negativo se trata como cero; el multiplicador se limita a 32. Las entradas inválidas devuelven cero." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.anisotropic_radial_glow_field_2d.uses", translated_text: "Campo 2D de resplandor radial anisotrópico." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.anisotropic_radial_glow_field_2d.notes", translated_text: "Métrica elíptica rotada; desplazamiento angular en grados. Las respuestas recíproca, exponencial y gaussiana utilizan el exponente como potencia de respuesta. La intensidad normalizada es una atenuación de amplitud unitaria, independiente del multiplicador de intensidad. Un multiplicador negativo se trata como cero; el multiplicador se limita a 32. Las entradas inválidas devuelven cero." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.axial_field_displacement_3d.description", translated_text: "Añade un campo de desplazamiento ponderado espacialmente a un campo escalar base." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.axial_field_displacement_3d.uses", translated_text: "Erosión procedural, turbulencia, superficies implícitas y modulación de densidad." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.axial_field_displacement_3d.notes", translated_text: "Requiere dos entradas Field 3D conectadas. La envolvente está limitada, admite extremos invertidos y utiliza un escalón cuando los extremos coinciden. El modo Smooth utiliza smoothstep cúbico; el exponente solo se aplica en el modo Power. En general, el resultado no es una SDF." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.bilinear_reciprocal_response_field_2d.description", translated_text: "Respuestas bilineales ponderadas con límite inferior positivo del denominador e intensidad limitada." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.bilinear_reciprocal_response_field_2d.uses", translated_text: "Campo 2D de respuesta recíproca bilineal." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.bilinear_reciprocal_response_field_2d.notes", translated_text: "Respuestas bilineales ponderadas con límite inferior positivo del denominador e intensidad limitada. El modo de suma-producto utiliza productos ponderados de componentes como sus dos operandos escalares." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.chebyshev_voronoi_edge_2d.description", translated_text: "Distancias al sitio más cercano y al segundo más cercano según la métrica de Chebyshev, con una máscara suave de límites de celda." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.chebyshev_voronoi_edge_2d.uses", translated_text: "Límites celulares angulares, redes de aspecto cuadrado, patrones de líneas procedurales animados y máscaras escalares." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.chebyshev_voronoi_edge_2d.notes", translated_text: "Implementación independiente de la métrica estándar de Chebyshev y de las estadísticas de distancia al primer y segundo sitio más cercano. Los sitios utilizan un hash determinista de celda; movimiento periódico acotado opcional. No se incluye código de shaders de terceros. La densidad cambia las unidades de coordenadas; las distancias de salida se expresan en unidades de celda escaladas. Los metadatos del sitio describen el sitio ganador de la búsqueda existente de 3x3; la posición y el desplazamiento se expresan en unidades de entrada." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.depth_dependent_tapered_mask_2d.description", translated_text: "Máscara direccional con anchura transversal variable a lo largo del eje longitudinal." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.depth_dependent_tapered_mask_2d.uses", translated_text: "Máscara direccional con anchura transversal variable a lo largo del eje longitudinal." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.depth_dependent_tapered_mask_2d.notes", translated_text: "La orientación cero apunta hacia Y positivo; la modulación angular se expresa en radianes. Boundary Response es el exceso transversal con signo, no una distancia euclidiana. Los modos hacia delante y hacia atrás delimitan estrictamente la región longitudinal; el modo bidireccional utiliza la distancia longitudinal absoluta." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.directional_field_derivative_3d.description", translated_text: "Mide la tasa de variación espacial con signo de un campo escalar conectado a lo largo de una dirección normalizada." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.directional_field_derivative_3d.uses", translated_text: "Iluminación procedural, transiciones de densidad y análisis direccional de campos." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.directional_field_derivative_3d.notes", translated_text: "Requiere una conexión Field 3D invocable. Una dirección nula produce una derivada nula. La distancia de muestreo se expresa en unidades de coordenadas. Las tres muestras se evalúan independientemente del modo." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.directional_quantization_field_3d.description", translated_text: "Los índices de banda permanecen discretos; la suavidad interpola la coordenada cuantizada cerca de los límites. La distancia al límite se mide a lo largo de la dirección normalizada." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.directional_quantization_field_3d.uses", translated_text: "Campo de cuantización direccional 3D" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.directional_quantization_field_3d.notes", translated_text: "Los índices de banda permanecen discretos; la suavidad interpola la coordenada cuantizada cerca de los límites. La distancia al límite se mide a lo largo de la dirección normalizada." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.envelope_modulated_wave_ribbon_2d.description", translated_text: "Una sola cinta finita; frecuencia en ciclos a lo largo de la longitud y fase en radianes. La distancia a la línea central es transversal, no una distancia euclidiana exacta." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.envelope_modulated_wave_ribbon_2d.uses", translated_text: "Cinta ondulada 2D modulada por envolvente" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.envelope_modulated_wave_ribbon_2d.notes", translated_text: "Una sola cinta finita; frecuencia en ciclos a lo largo de la longitud y fase en radianes. La distancia a la línea central es transversal, no una distancia euclidiana exacta." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.euclidean_voronoi_boundary_field_2d.description", translated_text: "Distancia euclidiana al sitio más cercano y distancia real al límite de la celda de Voronoi, con una máscara de límites ajustable." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.euclidean_voronoi_boundary_field_2d.uses", translated_text: "Grietas, celdas de piedra, patrones celulares, límites de teselación, contornos orgánicos irregulares y máscaras procedurales." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.euclidean_voronoi_boundary_field_2d.notes", translated_text: "Implementación independiente de la geometría euclidiana estándar del sitio más cercano y de las mediatrices. Hash determinista de celdas; no contiene código del shader presentado. Las distancias se miden en unidades de celda escaladas. Para distorsionar el dominio, conecte una deformación existente a Position. La distancia al límite se mide hasta las mediatrices vecinas del sitio más cercano. Los sitios animados permanecen dentro de las celdas; la búsqueda animada utiliza vecindades de 5x5 para el sitio más cercano y de 7x7 para los límites. Las posiciones y los desplazamientos de los sitios utilizan unidades de celda escaladas. Una amplitud nula conserva las salidas originales." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.exponential_edge_attenuation_2d.description", translated_text: "Atenuación exponencial normalizada hacia los límites rectangulares." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.exponential_edge_attenuation_2d.uses", translated_text: "Viñetas, desvanecimientos de bordes y máscaras rectangulares." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.exponential_edge_attenuation_2d.notes", translated_text: "Las extensiones son semianchuras. El centro vale uno; el límite y el exterior tienen el valor mínimo." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.fibonacci_spherical_lattice_field_3d.description", translated_text: "Encuentra la dirección de ángulo áureo más cercana mediante la poda por límites de latitud." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.fibonacci_spherical_lattice_field_3d.uses", translated_text: "Texturas de puntos esféricos, máscaras angulares y geometría reticular procedural." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.fibonacci_spherical_lattice_field_3d.notes", translated_text: "Distancia de cuerda que no es una SDF. Field 3D muestrea la distancia al punto más cercano. En el centro se utiliza la dirección Y positiva. El recuento se redondea y se limita a 1–4096." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.four_dimensional_cyclic_trigonometric_field.description", translated_text: "Campo trigonométrico cíclico de cuatro dimensiones." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.four_dimensional_cyclic_trigonometric_field.uses", translated_text: "Campo trigonométrico cíclico de cuatro dimensiones." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.four_dimensional_cyclic_trigonometric_field.notes", translated_text: "Campo implícito; la compensación de frecuencia no garantiza una SDF." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.four_wave_plasma_field.description", translated_text: "Cuatro ondas viajeras direccionales combinadas en un campo de plasma normalizado." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.four_wave_plasma_field.uses", translated_text: "Plasma animado y patrones de interferencia." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.four_wave_plasma_field.notes", translated_text: "Direcciones, frecuencias y fases relativas independientes; no se reutilizan las constantes de onda de Abstraction." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.geodesic_dual_cell_field_3d.description", translated_text: "Partición angular local de tres vértices; no es un Voronoi global exacto. Métrica en radianes, negativa en el interior; la separación es la distancia total entre celdas. El índice local no es un ID global de celda." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.geodesic_dual_cell_field_3d.uses", translated_text: "Composiciones de geometría procedural y animación." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.geodesic_dual_cell_field_3d.notes", translated_text: "Partición angular local de tres vértices; no es un Voronoi global exacto. Métrica en radianes, negativa en el interior; la separación es la distancia total entre celdas. El índice local no es un ID global de celda." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.harmonic_interval_array_field_2d.description", translated_text: "Campo 2D de matriz de intervalos armónicos" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.harmonic_interval_array_field_2d.uses", translated_text: "Composición procedural de coordenadas y campos." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.harmonic_interval_array_field_2d.notes", translated_text: "El residuo es transversal, no euclidiano. Si no hay intervalos activos, devuelve el índice -1 y un residuo cero. La media divide por el recuento configurado." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.harmonic_point_distribution_field_2d.description", translated_text: "Distribución armónica acotada de puntos; la densidad y el resplandor son aditivos, y la intensidad normalizada es el resplandor medio." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.harmonic_point_distribution_field_2d.uses", translated_text: "Campo 2D de distribución armónica de puntos" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.harmonic_point_distribution_field_2d.notes", translated_text: "Distribución armónica acotada de puntos; la densidad y el resplandor son aditivos, y la intensidad normalizada es el resplandor medio. La forma primitiva y el contorno opcionales modifican la respuesta, no la distancia al centro más cercano. La diferencia alternante utiliza la diferencia absoluta; la intensidad normalizada conserva la normalización original por recuento." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.harmonic_radial_curve_accumulation.description", translated_text: "Acumula contornos radiales armónicos con desfases y un gradiente de color cíclico." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.harmonic_radial_curve_accumulation.uses", translated_text: "Rosetas en capas, patrones radiales luminosos y geometría espectral." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.harmonic_radial_curve_accumulation.notes", translated_text: "El recuento se redondea a un entero. RGB es aditivo y puede superar uno; aplique un mapeo tonal posterior. El espaciado de fases y los ciclos de tono son independientes." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.height_profile_boundary_field_2d.description", translated_text: "Campo 2D de frontera de perfil de altura" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.height_profile_boundary_field_2d.uses", translated_text: "Campo 2D de frontera de perfil de altura" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.height_profile_boundary_field_2d.notes", translated_text: "La distancia normal es una aproximación local. El desplazamiento de sombra se expresa en unidades aproximadas de distancia normal." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.hydrogenic_orbital_field_3d.description", translated_text: "Campo orbital hidrogenoide 3D" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.hydrogenic_orbital_field_3d.uses", translated_text: "Campos matemáticos analíticos y composición de color independiente." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.hydrogenic_orbital_field_3d.notes", translated_text: "Forma de orbital hidrogenoide real, con factores radiales y angulares sin normalizar; n 1–6, l<n, |m|<=l. Coordenadas en unidades configurables del radio de Bohr. La densidad es relativa, no una probabilidad normalizada." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.icosahedral_truncated_face_field_3d.description", translated_text: "Construye una región triangular con esquinas truncadas a partir de coordenadas baricéntricas." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.icosahedral_truncated_face_field_3d.uses", translated_text: "Geometría esférica procedural y decoración de superficies." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.icosahedral_truncated_face_field_3d.notes", translated_text: "La suma de las entradas debe ser uno. La métrica es una medida adimensional con signo de la violación de las restricciones, no una distancia exacta. El interior incluye el exterior suavizado; la máscara de esquinas cubre las esquinas eliminadas dentro del triángulo." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.indexed_angular_radial_superposition_field_2d.description", translated_text: "La respuesta normalizada es la media con signo dividida por la suma de los valores absolutos de los pesos de respuesta. Las contribuciones son sumas." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.indexed_angular_radial_superposition_field_2d.uses", translated_text: "Campo 2D de superposición angular-radial indexada" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.indexed_angular_radial_superposition_field_2d.notes", translated_text: "La respuesta normalizada es la media con signo dividida por la suma de los valores absolutos de los pesos de respuesta. Las contribuciones son sumas." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.iterative_plasma_field.description", translated_text: "Campo escalar de plasma obtenido a partir de una secuencia acotada de ondas periódicas rotadas y desfasadas." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.iterative_plasma_field.uses", translated_text: "Plasma animado, remolinos de aspecto dorado y campos de color turbulentos." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.iterative_plasma_field.notes", translated_text: "Campo armónico iterativo acotado con parámetros ajustables." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.traversal.description", translated_text: "Integra un campo de densidad procedural animado a lo largo de un rayo de visión." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.traversal.uses", translated_text: "Estelas volumétricas procedurales, luz en capas y formas abstractas luminosas." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.traversal.notes", translated_text: "Las muestras fijas utilizan intervalos de profundidad uniformes; los pasos adaptativos utilizan intervalos menores donde el campo muestreado es más intenso. Seed Field influye en ambos modos." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.iterative_radial_field.description", translated_text: "Calcula un campo escalar acotado plegando, girando y contrayendo repetidamente un punto 2D." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.iterative_radial_field.uses", translated_text: "Texturas abstractas de uso general y patrones de contornos animados." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.iterative_spiral_field.description", translated_text: "Acumula anillos armónicos acotados sobre coordenadas 2D giradas y escaladas iterativamente." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.iterative_spiral_field.uses", translated_text: "Texturas espirales abstractas, interferencia radial animada y campos iterativos." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.iterative_spiral_field.notes", translated_text: "Acumulación armónica polar acotada e independiente; no reproduce las expresiones de iteración de Aurora_xL. La fuente Aurora_xL atribuye a Old Salt la optimización y conversión para xLights y cita GLSL Sandbox e#58544.0; licencia no establecida." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.iterative_trigonometric_proximity_field_2d.description", translated_text: "Realimentación periódica acotada y acumulación de proximidad; el campo normalizado es la media ponderada antes de aplicar la ganancia." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.iterative_trigonometric_proximity_field_2d.uses", translated_text: "Campo de proximidad trigonométrica iterativa 2D" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.iterative_trigonometric_proximity_field_2d.notes", translated_text: "Realimentación periódica acotada y acumulación de proximidad; el campo normalizado es la media ponderada antes de aplicar la ganancia." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.length_gated_segment_field_2d.description", translated_text: "Campo 2D de segmentos filtrados por longitud" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.length_gated_segment_field_2d.uses", translated_text: "Campo 2D de segmentos filtrados por longitud" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.logarithmic_frequency_sweep_field_2d.description", translated_text: "Trayectoria de frecuencia procedural, sin análisis de audio. La distancia a la curva es el residuo vertical." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.logarithmic_frequency_sweep_field_2d.uses", translated_text: "Campo 2D de barrido logarítmico de frecuencia" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.logarithmic_frequency_sweep_field_2d.notes", translated_text: "Trayectoria de frecuencia procedural, sin análisis de audio. La distancia a la curva es el residuo vertical." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.logarithmic_radial_field_3d.description", translated_text: "Evalúa una potencia radial multiplicada por un crecimiento logarítmico alrededor de un centro configurable." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.logarithmic_radial_field_3d.uses", translated_text: "Distribuciones de densidad no lineales, atenuación espacial y campos volumétricos procedurales." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.logarithmic_radial_field_3d.notes", translated_text: "Campo sin distancia con signo (SDF). Field 3D muestrea la salida Radial Field. Un exponente positivo garantiza un valor definido en el centro." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.morphing.description", translated_text: "Campo escalar animado construido con ruido de valor 3D suave y modulación sinusoidal independiente." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.morphing.uses", translated_text: "Patrones orgánicos animados y efectos guiados por campos." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.morphing.notes", translated_text: "El modo General mezcla ruido y ondas. El modo Layered agrega una segunda octava de ondas. Ambos modos son construcciones procedurales genéricas originales." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.multiscale_harmonic_recurrence_field_3d.description", translated_text: "Recurrencia armónica acotada con normalización por componente." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.multiscale_harmonic_recurrence_field_3d.uses", translated_text: "Campo 3D de recurrencia armónica multiescala" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.multiscale_harmonic_recurrence_field_3d.notes", translated_text: "Recurrencia armónica acotada con normalización por componente." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.multiscale_randomized_filament_field_2d.description", translated_text: "Filamentos curvos animados locales a cada celda. La distancia es una respuesta transversal aproximada, sin calcular la distancia exacta a la curva." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.multiscale_randomized_filament_field_2d.uses", translated_text: "Campo 2D de filamentos aleatorizados multiescala" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.multiscale_randomized_filament_field_2d.notes", translated_text: "Filamentos curvos animados locales a cada celda. La distancia es una respuesta transversal aproximada, sin calcular la distancia exacta a la curva." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.neon_filament_extractor.description", translated_text: "Extrae filamentos delgados y brillantes de un campo escalar." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.neon_filament_extractor.uses", translated_text: "Contornos de neón, brillos de plasma y flujos de luz." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.neon_filament_extractor.notes", translated_text: "Los ajustes de referencia son Sharpness 2 y Concentration 6. La salida sigue siendo escalar para la paleta y la multiplicación." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.nonlinear_harmonic_feedback_field_2d.description", translated_text: "Campo 2D de realimentación armónica no lineal" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.nonlinear_harmonic_feedback_field_2d.uses", translated_text: "Campo 2D de realimentación armónica no lineal" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.nonlinear_harmonic_feedback_field_2d.notes", translated_text: "Respuesta matemática procedural acotada." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.ordered_bayer_sampling_field_2d.description", translated_text: "Campo 2D de muestreo ordenado de Bayer" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.ordered_bayer_sampling_field_2d.uses", translated_text: "Campo 2D de muestreo ordenado de Bayer" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.orthogonal_product_flare_field_2d.description", translated_text: "Destellos perpendiculares basados en productos con atenuación radial. Velocidad de rotación en radianes por segundo." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.orthogonal_product_flare_field_2d.uses", translated_text: "Campo 2D de destellos por producto ortogonal" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.orthogonal_product_flare_field_2d.notes", translated_text: "Destellos perpendiculares basados en productos con atenuación radial. Velocidad de rotación en radianes por segundo." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.parametric_ring_accumulation_2d.description", translated_text: "Acumula contornos circulares suaves a lo largo de trayectorias paramétricas planas animadas." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.parametric_ring_accumulation_2d.uses", translated_text: "Rosetas, distribuciones armónicas de anillos, patrones geométricos y contornos luminosos." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.parametric_ring_accumulation_2d.notes", translated_text: "Implementación independiente de geometría paramétrica general. La entrada Phase Offset se expresa en radianes y los parámetros de fase y rotación en grados. Line Width es el ancho completo. El modo Periodic usa contornos radiales simétricos repetidos. El multiplicador de radio se limita a 0–16. Máximo de 64 anillos. Las salidas normalizada y de unión excluyen la ganancia." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.periodic_cell_envelope_2d.description", translated_text: "Envolvente periódica de celdas 2D" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.periodic_cell_envelope_2d.uses", translated_text: "Envolvente periódica de celdas 2D" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.periodic_cell_envelope_2d.notes", translated_text: "Respuesta matemática procedural acotada." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.periodic_cellular_distance_field_2d.description", translated_text: "Distancias celulares animadas periódicas o no periódicas y atributos del sitio más cercano." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.periodic_cellular_distance_field_2d.uses", translated_text: "Distancias celulares animadas periódicas o no periódicas y atributos del sitio más cercano." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.periodic_cellular_distance_field_2d.notes", translated_text: "Distancias y desplazamiento en unidades de la retícula escalada. Los ejes con repetición se repiten cada período/densidad unidades de coordenadas dentro de la precisión de punto flotante. F2-F1 no da la distancia exacta al borde. Búsqueda fija de 5x5, con empates resueltos por orden de recorrido. La animación mezcla desplazamientos estáticos con semilla y desplazamientos sinusoidales acotados. Una velocidad de cero detiene el movimiento. Las coordenadas fuera de +/-100000 se limitan a ese intervalo. La posición o el tiempo no finitos devuelven cero. El hash no periódico usa identificadores enteros de la retícula. El modo poligonal busca en 13x13. La función de calibre es >= 0.5 veces la distancia euclidiana y hay dos sitios en la celda propia o en las adyacentes a una distancia máxima de sqrt(5), así que los sitios excluidos (distancia >=6) no pueden ganar. Cell ID se ajusta al período donde se activa la repetición. Region usa la dirección del desplazamiento del sitio." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.periodic_scalar_distance_field.description", translated_text: "Bandas escalares con signo repetidas y modulación externa." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.periodic_scalar_distance_field.uses", translated_text: "Bandas escalares con signo repetidas y modulación externa." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.periodic_scalar_distance_field.notes", translated_text: "Phase sitúa el centro de la celda cero. La modulación del ciclo de trabajo es aditiva. El multiplicador de período es positivo y acotado. La distancia está en unidades de coordenadas escalares y no es necesariamente una SDF espacial. Un ciclo de trabajo de cero no genera máscara y uno genera una máscara completa." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.phyllotactic_point_distribution_field.description", translated_text: "Campo de distribución filotáctica de puntos" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.phyllotactic_point_distribution_field.uses", translated_text: "Patrones geométricos procedurales y composición de color independiente." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.phyllotactic_point_distribution_field.notes", translated_text: "Espiral plana de Fermat con incremento angular configurable. Búsqueda exhaustiva acotada en todos los puntos, sin mapeo inverso acelerado de Fibonacci. La distancia al conjunto finito de puntos es exacta dentro de la precisión de punto flotante." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.procedural_radial_ray_field.description", translated_text: "Intensidad animada de rayos radiales generada a partir de armónicos angulares acotados y atenuación con la distancia." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.procedural_radial_ray_field.uses", translated_text: "Llamaradas solares, estallidos de energía estilizados, patrones de luz radial y fondos abstractos." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.procedural_radial_ray_field.notes", translated_text: "Se conserva el modo existente. El modo Regular solo evalúa el rayo más cercano, independientemente del ajuste de acumulación. El modo Randomized se limita a 64 rayos. Width es el semiancho angular en radianes." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.procedural_spectrum_envelope.description", translated_text: "Genera un pseudoespectro animado con realce de frecuencias bajas, un pico móvil en la banda media y modulación de frecuencias altas." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.procedural_spectrum_envelope.uses", translated_text: "Gráficos que parecen reaccionar al audio sin entrada de audio, ecualizadores abstractos y patrones radiales de frecuencia." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.procedural_spectrum_envelope.notes", translated_text: "Modulación sintética, sin espectro de audio. La coordenada de frecuencia se normaliza de cero a uno." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.radial_density_envelope_2d.description", translated_text: "Densidad suave de disco o anillo con envolventes radiales de forma independiente." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.radial_density_envelope_2d.uses", translated_text: "Densidad suave de disco o anillo con envolventes radiales de forma independiente." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.radial_density_envelope_2d.notes", translated_text: "Normalized Density es la diferencia de las envolventes sin escalar, limitada a [0,1], sin normalización al pico. El radio interior se limita al exterior. Un radio interior de cero desactiva la resta. El multiplicador de radio se limita a [0.0001,100] y el de densidad a [0,10]. Las entradas no finitas devuelven cero. No se integra color ni opacidad." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.radial_panel_field_3d.description", translated_text: "Intersección de una capa radial con una estimación del borde angular en radianes. Valor negativo en el interior. El máximo suave redondea la intersección hacia dentro y no produce una SDF exacta. La profundidad es cero en el radio exterior y uno en el interior." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.radial_panel_field_3d.uses", translated_text: "Composiciones de geometría procedural y animación." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.radial_panel_field_3d.notes", translated_text: "Intersección de una capa radial con una estimación del borde angular en radianes. Valor negativo en el interior. El máximo suave redondea la intersección hacia dentro y no produce una SDF exacta. La profundidad es cero en el radio exterior y uno en el interior." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.radial_wave_interference_field_2d.description", translated_text: "Superposición acotada de ondas radiales. La energía es la media de las respuestas al cuadrado de los emisores. El gradiente es la derivada espacial excepto en los centros de los emisores." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.radial_wave_interference_field_2d.uses", translated_text: "Campo 2D de interferencia de ondas radiales" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.radial_wave_interference_field_2d.notes", translated_text: "Superposición acotada de ondas radiales. La energía es la media de las respuestas al cuadrado de los emisores. El gradiente es la derivada espacial excepto en los centros de los emisores." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.radially_modulated_filament_field_3d.description", translated_text: "Residuo local de proximidad a una capa radial, sin garantía de distancia con signo exacta o conservadora. La dirección corresponde a la orientación radial y no a la tangente de la curva." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.radially_modulated_filament_field_3d.uses", translated_text: "Campo 3D de filamentos con modulación radial" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.radially_modulated_filament_field_3d.notes", translated_text: "Residuo local de proximidad a una capa radial, sin garantía de distancia con signo exacta o conservadora. La dirección corresponde a la orientación radial y no a la tangente de la curva." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.repeated_harmonic_line_field_2d.description", translated_text: "Líneas armónicas repetidas en número finito con núcleos gaussianos y resplandor exponencial." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.repeated_harmonic_line_field_2d.uses", translated_text: "Líneas armónicas repetidas en número finito con núcleos gaussianos y resplandor exponencial." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.repeated_harmonic_line_field_2d.notes", translated_text: "La distancia es transversal en la coordenada longitudinal muestreada y no es la distancia euclidiana a la curva. En caso de empate se elige el índice más bajo. El promedio divide por el número total de líneas. El máximo combinado es la mayor suma por línea. El núcleo y el resplandor se truncan a 6 y 24 anchos, respectivamente. El descarte conserva la distancia mínima. El desplazamiento de fase está en radianes." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.repeated_ring_accumulation.description", translated_text: "Acumula contornos circulares proyectados a lo largo de un intervalo de profundidad relativo a la cámara, muestreando dos campos escalares 3D conectados para desplazar la trayectoria de forma independiente en horizontal y vertical." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.repeated_ring_accumulation.uses", translated_text: "Anillos repetidos, corredores abstractos en perspectiva y contornos luminosos en capas de profundidad." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.repeated_ring_accumulation.notes", translated_text: "Path X y Path Y requieren salidas invocables Field 3D conectadas. Se muestrean con vec3(0,0,world_depth) por cada anillo. La posición de cámara y las UV de pantalla son explícitas. Hasta 128 anillos. La salida se acota mediante un mapeo tonal por exposición opcional. El módulo acumula anillos proyectados sin marcha de rayos." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.rotated_harmonic_field_3d.description", translated_text: "Acumula señales armónicas de tres ejes a través de capas de frecuencia rotadas." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.rotated_harmonic_field_3d.uses", translated_text: "Turbulencia estructurada, campos de densidad y texturas espaciales abstractas." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.rotated_harmonic_field_3d.notes", translated_text: "La rotación se realiza alrededor del origen. Un eje nulo desactiva la rotación. La velocidad de animación se expresa en radianes de fase por segundo. Maximum y Minimum comparan capas activas ponderadas por amplitud, excluyendo las de peso cero. La suma normalizada divide por la suma de pesos. La salida normalizada reescala Sum por la suma de pesos y asigna las respuestas con signo a 0–1. La polaridad alternante empieza positiva y se invierte en cada capa. La normalización usa pesos absolutos y el remapeo de valores con signo para todas las respuestas alternantes. La rotación entre capas usa el índice de capa desde cero o la razón positiva de la progresión de frecuencias, independientemente del multiplicador externo, incluso si es cero. Los ángulos se reducen a su período antes de aplicar trigonometría. Se aplica el escalado incluso con un eje de rotación nulo. Las frecuencias y escalas grandes pueden causar aliasing o pérdida de precisión." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.rotating_angular_sweep_field_2d.description", translated_text: "Estela angular direccional y recorte radial." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.rotating_angular_sweep_field_2d.uses", translated_text: "Estela angular direccional y recorte radial." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.rotating_angular_sweep_field_2d.notes", translated_text: "La rotación positiva es antihoraria en el plano XY matemático. La velocidad negativa invierte la dirección de la estela. La velocidad cero usa la dirección positiva. Angular Distance es el ángulo de retraso en radianes. Sweep Phase se mide en vueltas en [0,1). Beam Width es el ancho angular completo." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.scalar_band_envelope.description", translated_text: "Envolvente analítica de la banda seleccionada y clasificación escalar." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.scalar_band_envelope.uses", translated_text: "Campos escalares y máscaras en capas." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.scalar_band_envelope.notes", translated_text: "Selector de banda con índice desde cero. Reject suprime la envolvente y la pertenencia fuera del intervalo, y los metadatos permanecen limitados. Repeat aplica la periodicidad a la entrada, sin prolongar la envolvente seleccionada a través de la unión." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.scalar_ribbon_mask.description", translated_text: "Convierte un campo escalar en una cinta suave alrededor de un centro seleccionado." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.scalar_ribbon_mask.uses", translated_text: "Bandas de contorno, velos de plasma, isolíneas y regiones de umbral suave." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.scalar_ribbon_mask.notes", translated_text: "Width es el radio completo de la banda. Inner Softness controla la fracción interior plana. Los valores se limitan para mantener el orden de los límites de smoothstep." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.sdf_raymarch.description", translated_text: "Aplica marcha de rayos a un campo invocable de distancia con signo, con cámara en perspectiva interna o externa seleccionable, sombreado de superficie y resplandor por proximidad." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.sdf_raymarch.uses", translated_text: "Corredores, cuevas y otras geometrías procedurales de distancia con signo." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.sdf_raymarch.notes", translated_text: "El color, la normal de impacto, la oclusión ambiental y la curvatura con signo se calculan a partir del mismo impacto de la marcha de rayos. AO=1 indica ausencia de oclusión. La curvatura se escala y se limita a [-1,1]. Sin dependencias de texturas. El resplandor se acumula durante la misma marcha, con atenuación por muestra. External Camera usa Ray Origin y Ray Direction conectados. La cámara interna existente sigue siendo la predeterminada. La dirección externa se normaliza y, si su longitud es cero, se usa la cámara interna. Las salidas adicionales proporcionan la posición del impacto principal, la dirección del rayo entrante y la máscara de impacto sin volver a trazar el rayo. Estas salidas valen cero si no hay impacto." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.second_order_cellular_field_3d.description", translated_text: "Calcula las distancias al punto más cercano y al segundo más cercano de una retícula cúbica con perturbación determinista en 3D." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.second_order_cellular_field_3d.uses", translated_text: "Interiores y bordes de celdas, patrones de tipo bisel y detalles de superficies minerales y orgánicas." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.second_order_cellular_field_3d.notes", translated_text: "Búsqueda independiente de vecinos F1/F2 en la retícula, distinta del módulo 3D Cellular Tile Field existente, que mide las aristas de celdas cúbicas. Alternativa procedural inspirada en las matemáticas celulares generales, sin copiar las expresiones celulares de Biomine. El modo Compact selecciona ocho centros de celdas vecinas antes de aplicar la perturbación y es aproximado. Las distancias se expresan en unidades de retícula, y las posiciones y el desplazamiento en unidades del mundo." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.segmented_radial_ring.description", translated_text: "Crea una máscara de segmentos angulares repetidos a lo largo de un anillo desplazado radialmente." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.segmented_radial_ring.uses", translated_text: "Anillos de espectro, halos segmentados, indicadores radiales y visualizadores circulares." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.segmented_radial_ring.notes", translated_text: "Conecta Spectrum Intensity a Displacement para obtener un anillo con aspecto de espectro. Las coordenadas se centran en el origen." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.sinusoidal_ribbon_field.description", translated_text: "Genera una cinta suave alrededor de una línea central sinusoidal animada en 2D." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.sinusoidal_ribbon_field.uses", translated_text: "Cintas de onda animadas, estelas luminosas y máscaras de bandas procedurales." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.sinusoidal_ribbon_field.notes", translated_text: "Implementación original e independiente de una máscara general de distancia a una curva sinusoidal, sin expresiones GLSL copiadas de Aurora_xL." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.soft_interference_field.description", translated_text: "Combina ondas móviles de baja frecuencia en tres direcciones tras una leve deformación no lineal de las coordenadas." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.soft_interference_field.uses", translated_text: "Velos amplios de plasma, gradientes fluidos, máscaras animadas y fondos de movimiento suave." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.soft_interference_field.notes", translated_text: "La salida va aproximadamente de -1 a +1. Frequency escala el dominio espacial y Distortion controla la deformación previa a las ondas." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.soft_line_distance_mask_2d.description", translated_text: "Genera una máscara suave alrededor de una sola recta infinita en un plano de coordenadas 2D." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.soft_line_distance_mask_2d.uses", translated_text: "Arte lineal, franjas aisladas, contornos geométricos y máscaras espaciales." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.soft_line_distance_mask_2d.notes", translated_text: "Orientation es la dirección de la recta en radianes y cero indica la horizontal. Center es un punto de la recta. Half Width define la región totalmente opaca y Edge Softness se extiende hacia fuera desde esa región. No se aplica repetición ni color." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.soft_shape_mask_2d.description", translated_text: "Genera discos, anillos, rombos, rectángulos y pétalos elípticos de bordes suaves a partir de coordenadas 2D." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.soft_shape_mask_2d.uses", translated_text: "Superposición de formas suaves, adornos caleidoscópicos, máscaras geométricas y patrones procedurales." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.soft_shape_mask_2d.notes", translated_text: "Índice de forma: 0 Disk, 1 Ring, 2 Diamond, 3 Box, 4 Petal. Position y Center están en el mismo espacio de coordenadas. Angle se expresa en radianes. Size X/Y controla las proporciones de Box y Petal. Ellipse y Heart usan Radius multiplicado por Size X/Y para escalar los semiejes. Heart es una unión suavizada de lóbulos y un cuerpo ahusado, sin una SDF exacta. Petal ya es elíptico. Ellipse agrega escalado por radio." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.sparse_random_cell_field_2d.description", translated_text: "Asigna a las celdas de una cuadrícula valores de ocupación y brillo independientes y deterministas." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.sparse_random_cell_field_2d.uses", translated_text: "Estrellas, punteado, máscaras celulares dispersas y residuos." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.sparse_random_cell_field_2d.notes", translated_text: "Valores constantes por celda. La semilla se redondea a un entero. Las probabilidades cero y uno dan ocupación vacía y completa, respectivamente. Sin bucle de partículas." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.spherical_voronoi_field_3d.description", translated_text: "Partición angular de una esfera por sitio más cercano mediante un conjunto acotado de sitios de Fibonacci." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.spherical_voronoi_field_3d.uses", translated_text: "Teselación celular y geometría decorativa." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.spherical_voronoi_field_3d.notes", translated_text: "Evaluación acotada y sin estado. La validez indica el dominio admitido, sin indicar una cota de error numérico." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.super_gaussian_attenuation_field_2d.description", translated_text: "Envolvente ajustable de atenuación espacial." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.super_gaussian_attenuation_field_2d.uses", translated_text: "Envolvente ajustable de atenuación espacial." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.super_gaussian_attenuation_field_2d.notes", translated_text: "Width es el radio a 1/e a lo largo de cada eje. Inverse es uno menos la envolvente unitaria, independientemente de la intensidad. La distancia separable es la norma Lp." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.tapered_gaussian_ribbon_field_2d.description", translated_text: "Cinta orientada y ahusada con respuesta transversal gaussiana generalizada." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.tapered_gaussian_ribbon_field_2d.uses", translated_text: "Cinta orientada y ahusada con respuesta transversal gaussiana generalizada." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.tapered_gaussian_ribbon_field_2d.notes", translated_text: "La coordenada longitudinal es una fracción no acotada a lo largo del segmento. La distancia transversal no tiene signo. La suavidad de los extremos se expresa como fracción de la longitud del segmento por fuera de cada extremo. El modo Extended conserva los anchos de los extremos. Un segmento degenerado devuelve cero." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.temporal_frequency_layering_3d.description", translated_text: "Muestrea repetidamente un campo escalar 3D conectado que depende de la posición, con escalado independiente de las frecuencias espacial y temporal." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.temporal_frequency_layering_3d.uses", translated_text: "Ruido fractal animado, campos celulares en capas, turbulencia y movimiento similar al paralaje." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.temporal_frequency_layering_3d.notes", translated_text: "Requiere una fuente escalar conectada que dependa de la posición. Muestrea hasta ocho capas. Cada octava cambia independientemente la posición de muestreo y el desfase temporal. El campo se normaliza por la amplitud no negativa acumulada. Usa una función invocable generada por el compilador, sin copiar el código fuente del shader." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.traveling_segment_pulse_field_2d.description", translated_text: "La longitud y la fase del pulso se expresan como fracciones del segmento. La posición de pulso identifica el centro del pulso más cercano. Hasta dieciséis pulsos. El recorrido único termina fuera del intervalo de fase 0–1." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.traveling_segment_pulse_field_2d.uses", translated_text: "Campo 2D de pulsos que recorren un segmento" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.traveling_segment_pulse_field_2d.notes", translated_text: "La longitud y la fase del pulso se expresan como fracciones del segmento. La posición de pulso identifica el centro del pulso más cercano. Hasta dieciséis pulsos. El recorrido único termina fuera del intervalo de fase 0–1." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.triangular_lattice_cellular_field_2d.description", translated_text: "Campo celular 2D en retícula triangular" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.triangular_lattice_cellular_field_2d.uses", translated_text: "Composición procedural de coordenadas y campos." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.triangular_lattice_cellular_field_2d.notes", translated_text: "El modo de tres vértices es aproximado. Búsqueda extendida de 9x9, con desplazamiento <=0.5 unidades de retícula. Dos vértices del triángulo contenedor están a una distancia máxima de 1.5 unidades. Los vértices excluidos están a al menos 4 unidades de coordenadas a lo largo de un eje de la retícula, lo que implica una separación euclidiana >=3.46 antes del desplazamiento. Las distancias sin normalizar están en unidades del mundo y las normalizadas, en unidades de retícula. Los pesos baricéntricos corresponden al triángulo contenedor sin desplazar." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.trigonometric_interference_field_3d.description", translated_text: "Combina dos vectores armónicos con parámetros independientes en un campo de interferencia determinista y acotado." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.trigonometric_interference_field_3d.uses", translated_text: "Materiales procedurales, desplazamiento de geometría, texturas de interferencia y modulación de densidad." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.trigonometric_interference_field_3d.notes", translated_text: "Sin ruido estocástico. La rotación de Euler aplica X, luego Y y luego Z. Shared usa la misma posición sin rotar para ambos vectores. Independent rota la posición secundaria. Counter-Rotated rota la primaria y aplica la rotación inversa a la secundaria. La modulación de fase está en radianes y afecta al vector secundario. Las velocidades están en radianes por segundo. El multiplicador de frecuencia tiene signo. Los componentes son productos con signo y el campo escalar es su media aritmética." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.variable_radius_disc_chain_field_2d.description", translated_text: "Unión local acotada de 17 discos. El radio se limita a tres intervalos de separación y la altura a dos. Lejos de la cadena, el campo local no da una distancia global exacta." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.variable_radius_disc_chain_field_2d.uses", translated_text: "Campo 2D de cadena de discos de radio variable" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.variable_radius_disc_chain_field_2d.notes", translated_text: "Unión local acotada de 17 discos. El radio se limita a tres intervalos de separación y la altura a dos. Lejos de la cadena, el campo local no da una distancia global exacta." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.vignette_mask.description", translated_text: "Máscara de viñeta polinómica separable con limitación opcional a valores no negativos." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.vignette_mask.uses", translated_text: "Atenuación en los bordes, máscaras y modulación de campos escalares." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.vignette_mask.notes", translated_text: "La entrada requiere coordenadas UV normalizadas en [0,1], a diferencia de las UV centradas de Maker. Sin conexión, el valor predeterminado usa coordenadas de fragmento y resolución. Confirma los nombres de las variables uniformes en el generador de shaders. El polinomio puede ser negativo." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.weighted_power_diagram_field_2d.description", translated_text: "Diagrama de potencia sobre un vecindario finito con sitios ponderados deterministas. Residuo de frontera en coordenadas escaladas." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.weighted_power_diagram_field_2d.uses", translated_text: "Teselación celular y geometría decorativa." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.weighted_power_diagram_field_2d.notes", translated_text: "Evaluación acotada y sin estado. La validez indica el dominio admitido, sin indicar una cota de error numérico." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.asymmetric_cycle_controller.description", translated_text: "Fracciones independientes de subida, meseta, bajada y reposo con transiciones suaves." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.asymmetric_cycle_controller.notes", translated_text: "El tiempo se expresa en segundos salvo indicación contraria. Sin estado persistente." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.asymmetric_cycle_controller.uses", translated_text: "Modulación temporal sin estado." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.beat_phase_envelope.description", translated_text: "Deriva del tempo el progreso del pulso y del compás, así como envolventes exponenciales de ataque." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.beat_phase_envelope.notes", translated_text: "Temporización procedural sin análisis de audio. Los pulsos de tiempo y compás decaen desde el inicio de cada ciclo." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.beat_phase_envelope.uses", translated_text: "Temporización musical, pulsos sincronizados y animación procedural rítmica." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.cell_indexed_temporal_oscillator_2d.description", translated_text: "Oscilación determinista por celda. La fase se mide en ciclos." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.cell_indexed_temporal_oscillator_2d.notes", translated_text: "Oscilación determinista por celda. La fase se mide en ciclos." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.cell_indexed_temporal_oscillator_2d.uses", translated_text: "Oscilador temporal 2D indexado por celda" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.cubic_bezier_timing_curve.description", translated_text: "Invierte la coordenada temporal monótona de una curva cúbica de Bézier mediante una bisección acotada." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.cubic_bezier_timing_curve.notes", translated_text: "El tiempo se expresa en segundos salvo indicación contraria. Sin estado persistente." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.cubic_bezier_timing_curve.uses", translated_text: "Modulación temporal sin estado." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.cyclic_scalar_spline.description", translated_text: "Spline de Hermite cerrada parametrizada por tiempo con interpolación lineal opcional." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.cyclic_scalar_spline.notes", translated_text: "El tiempo por segmento es uniforme y el sobrepaso cúbico es intencional. La derivada se calcula respecto al tiempo de entrada, sin usar el tiempo real de reproducción. Las derivadas lineales pueden tener saltos en los nudos." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.cyclic_scalar_spline.uses", translated_text: "Spline de Hermite cerrada parametrizada por tiempo con interpolación lineal opcional." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.cyclic_three_state_blend.description", translated_text: "Ciclo de tres estados sin estado persistente. La transición ocurre al final de cada estado. Progress es la fracción sin modificar de la transición y los pesos usan la curva de interpolación seleccionada. Los tiempos negativos se ajustan al ciclo." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.cyclic_three_state_blend.notes", translated_text: "Ciclo de tres estados sin estado persistente. La transición ocurre al final de cada estado. Progress es la fracción sin modificar de la transición y los pesos usan la curva de interpolación seleccionada. Los tiempos negativos se ajustan al ciclo." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.cyclic_three_state_blend.uses", translated_text: "Composiciones de geometría procedural y animación." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.damped_spring_animation_response.description", translated_text: "Respuesta analítica subamortiguada al escalón, con sobrepaso y velocidad." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.damped_spring_animation_response.notes", translated_text: "El tiempo se expresa en segundos salvo indicación contraria. Sin estado persistente." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.damped_spring_animation_response.uses", translated_text: "Modulación temporal sin estado." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.easing_curve.description", translated_text: "Remapea un escalar normalizado mediante curvas de interpolación seleccionables." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.easing_curve.notes", translated_text: "La entrada se limita a 0..1. Modos: lineal, smoothstep, smootherstep, entrada cuadrática, salida cuadrática y entrada-salida cuadrática." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.easing_curve.uses", translated_text: "Transiciones suaves de parámetros, aceleración controlada y modelado de movimiento." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.generalized_adsr_envelope.description", translated_text: "Envolvente repetitiva de ataque, decaimiento, sostenimiento y relajación, con duración independiente por etapa." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.generalized_adsr_envelope.notes", translated_text: "El tiempo se expresa en segundos salvo indicación contraria. Sin estado persistente." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.generalized_adsr_envelope.uses", translated_text: "Modulación temporal sin estado." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.generalized_temporal_phase_sequencer.description", translated_text: "Cuatro duraciones de etapa ponderadas de forma independiente, con progreso local e índice." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.generalized_temporal_phase_sequencer.notes", translated_text: "El tiempo se expresa en segundos salvo indicación contraria. Sin estado persistente." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.generalized_temporal_phase_sequencer.uses", translated_text: "Modulación temporal sin estado." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.interpolated_procedural_sequence.description", translated_text: "Interpola estados escalares deterministas en límites temporales equidistantes." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.interpolated_procedural_sequence.notes", translated_text: "State Index es el entero con signo resultante de redondear hacia abajo el cociente del tiempo entre la duración. Transition Progress es la fracción sin modificar del estado, independiente de la curva de interpolación. Los estados aleatorios usan hash de enteros. Los ajustes de fase solo afectan al seno y al coseno. La coordenada del estado se limita a +/- 8388606 para convertir a entero con seguridad y conservar la precisión entre estados adyacentes. Los tiempos extremos se saturan. Invertir los extremos de valores invierte el intervalo de salida." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.interpolated_procedural_sequence.uses", translated_text: "Animación procedural de parámetros, geometría cambiante y variación de materiales." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.looping_time_controller.description", translated_text: "Convierte el tiempo continuo en un ciclo repetitivo estable." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.looping_time_controller.notes", translated_text: "La duración se expresa en segundos y se limita para evitar el cero. Cycle Time se expresa en segundos y Progress va de 0 a 1." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.looping_time_controller.uses", translated_text: "Animación procedural en bucle, sincronización y secuenciación por ciclos." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.modulated_travel_time.description", translated_text: "Integral analítica de una velocidad de avance no negativa modulada sinusoidalmente." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.modulated_travel_time.notes", translated_text: "Integración analítica genérica, sin reproducir el shader de origen. La profundidad de modulación se limita a [0,1] para que el avance sea monótono. Phase se expresa en radianes." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.modulated_travel_time.uses", translated_text: "Avance suave de cámara, movimiento en bucle y animación de velocidad variable." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.multi_harmonic_temporal_oscillator.description", translated_text: "Tres armónicos enteros de una fundamental común, con pesos independientes." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.multi_harmonic_temporal_oscillator.notes", translated_text: "El tiempo se expresa en segundos salvo indicación contraria. Sin estado persistente." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.multi_harmonic_temporal_oscillator.uses", translated_text: "Modulación temporal sin estado." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.particle_lifetime_envelope.description", translated_text: "Atenúa suavemente un efecto entre dos umbrales de vida útil normalizada." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.particle_lifetime_envelope.notes", translated_text: "El progreso suele ir de cero a uno. Los umbrales se limitan y ordenan para evitar un smoothstep degenerado. Fade In-Out multiplica el ataque por la extinción. Los umbrales iguales usan un escalón. Se conserva el Fade Out suave original para el caso no degenerado." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.particle_lifetime_envelope.uses", translated_text: "Desvanecimiento de partículas, opacidad temporizada y atenuación de efectos por etapas." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.periodic_temporal_chirp.description", translated_text: "Modulación suave y periódica de frecuencia con fase integrada analíticamente." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.periodic_temporal_chirp.notes", translated_text: "El tiempo se expresa en segundos salvo indicación contraria. Sin estado persistente." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.periodic_temporal_chirp.uses", translated_text: "Modulación temporal sin estado." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.phased_step_cycle.description", translated_text: "Utilidad Phased Step Cycle de geometría procedural y animación." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.phased_step_cycle.notes", translated_text: "La fase se expresa en ciclos y la extensión de recorrido es la mitad del intervalo. Un desfase de índice positivo retrasa la fase. La amplitud con signo escala ambos desplazamientos." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.phased_step_cycle.uses", translated_text: "Utilidad Phased Step Cycle de geometría procedural y animación." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.ping_pong_oscillator.description", translated_text: "Oscila linealmente entre dos límites, con cambio de sentido suave opcional." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.ping_pong_oscillator.notes", translated_text: "El tiempo de entrada se expresa en segundos. Frequency indica recorridos completos de ida y vuelta por segundo. Smoothness en 0 da una onda triangular y en 1 suaviza los cambios de sentido." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.ping_pong_oscillator.uses", translated_text: "Movimiento de ida y vuelta, modulación de parámetros y cambios de intensidad en bucle." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.quasiperiodic_temporal_controller.description", translated_text: "Superposición de frecuencias inconmensurables en proporción áurea y en proporción de raíz cuadrada de dos." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.quasiperiodic_temporal_controller.notes", translated_text: "El tiempo se expresa en segundos salvo indicación contraria. Sin estado persistente." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.quasiperiodic_temporal_controller.uses", translated_text: "Modulación temporal sin estado." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.spatially_propagating_animation_phase.description", translated_text: "Frente de fase viajero plano con dirección y longitud de onda de propagación ajustables." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.spatially_propagating_animation_phase.notes", translated_text: "El tiempo se expresa en segundos salvo indicación contraria. Sin estado persistente." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.spatially_propagating_animation_phase.uses", translated_text: "Modulación temporal sin estado." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.staggered_emission_phase.description", translated_text: "Crea una fase de emisión desplazada y un índice de ciclo deterministas para una partícula indexada." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.staggered_emission_phase.notes", translated_text: "Evalúa un índice de partícula por nodo del grafo, sin recorrer una colección de partículas. El índice de ciclo puede servir de semilla para otros módulos procedurales." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.staggered_emission_phase.uses", translated_text: "Ráfagas de partículas escalonadas de forma independiente, emisión programada repetible y animación indexada." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.temporal_wave_packet_envelope.description", translated_text: "Paquete oscilatorio localizado por una gaussiana con centro y ancho configurables." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.temporal_wave_packet_envelope.notes", translated_text: "El tiempo se expresa en segundos salvo indicación contraria. Sin estado persistente." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.animation.temporal_wave_packet_envelope.uses", translated_text: "Modulación temporal sin estado." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.camera_dolly_zoom_controller.description", translated_text: "Desplaza la cámara a lo largo del eje hacia el objetivo y compensa opcionalmente el FOV para conservar el encuadre en el plano del objetivo." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.camera_dolly_zoom_controller.notes", translated_text: "Ángulos en grados, UV normalizadas en 0..1 y coordenadas de cámara en el espacio del mundo." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.camera_dolly_zoom_controller.uses", translated_text: "Generación de cámara y rayos sin estado." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.camera_roll_orientation_transformation.description", translated_text: "Construye una base ortonormal de cámara y aplica guiñada, cabeceo y alabeo locales." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.camera_roll_orientation_transformation.notes", translated_text: "Ángulos en grados, UV normalizadas en 0..1 y coordenadas de cámara en el espacio del mundo." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.camera_roll_orientation_transformation.uses", translated_text: "Generación de cámara y rayos sin estado." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.cinematic_camera_sway.description", translated_text: "Traslación en la base local de la cámara y oscilación angular independiente con frecuencias temporales inconmensurables." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.cinematic_camera_sway.notes", translated_text: "Ángulos en grados, UV normalizadas en 0..1 y coordenadas de cámara en el espacio del mundo." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.cinematic_camera_sway.uses", translated_text: "Generación de cámara y rayos sin estado." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.cylindrical_camera_ray_generator.description", translated_text: "Barrido angular horizontal con perspectiva vertical rectilínea. Es la inversa del mapeo cilíndrico de direcciones." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.cylindrical_camera_ray_generator.notes", translated_text: "Ángulos en grados, UV normalizadas en 0..1 y coordenadas de cámara en el espacio del mundo." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.cylindrical_camera_ray_generator.uses", translated_text: "Generación de cámara y rayos sin estado." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.generalized_fisheye_camera_ray_generator.description", translated_text: "Lentes de ojo de pez equidistante, equisólida y estereográfica con máscara de validez de disco unitario." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.generalized_fisheye_camera_ray_generator.notes", translated_text: "Ángulos en grados, UV normalizadas en 0..1 y coordenadas de cámara en el espacio del mundo." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.generalized_fisheye_camera_ray_generator.uses", translated_text: "Generación de cámara y rayos sin estado." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.helical_camera_path.description", translated_text: "Trayectoria helicoidal cilíndrica de cámara con avance axial y altura de mira hacia delante ajustable." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.helical_camera_path.notes", translated_text: "Ángulos en grados, UV normalizadas en 0..1 y coordenadas de cámara en el espacio del mundo." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.helical_camera_path.uses", translated_text: "Generación de cámara y rayos sin estado." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.look_at_camera_direction.description", translated_text: "Dirección de rayo de cámara en el espacio del mundo, calculada a partir del ojo, el objetivo, el vector vertical y las coordenadas de pantalla." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.look_at_camera_direction.notes", translated_text: "Diseño independiente. UV se interpreta en el intervalo 0..1. Usa alternativas deterministas si la relación entre el ojo y el objetivo es degenerada o si el eje vertical se alinea con la dirección de vista. FOV está en grados. La UV predeterminada usa coordenadas normalizadas del framebuffer y coincide con el intervalo documentado de 0..1. Eye Position está disponible para Ray Origin de SDF Ray March." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.look_at_camera_direction.uses", translated_text: "Direcciones de rayos para movimiento procedural de cámara y efectos 3D basados en rayos." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.orthographic_camera_ray_generator.description", translated_text: "Rayos paralelos con orígenes que dependen de la pantalla y dirección constante en el espacio del mundo." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.orthographic_camera_ray_generator.notes", translated_text: "Ángulos en grados, UV normalizadas en 0..1 y coordenadas de cámara en el espacio del mundo." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.orthographic_camera_ray_generator.uses", translated_text: "Generación de cámara y rayos sin estado." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.panoramic_camera_ray_generator.description", translated_text: "Mapeo angular equirectangular de UV normalizadas a rayos esféricos en el espacio del mundo." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.panoramic_camera_ray_generator.notes", translated_text: "Ángulos en grados, UV normalizadas en 0..1 y coordenadas de cámara en el espacio del mundo." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.panoramic_camera_ray_generator.uses", translated_text: "Generación de cámara y rayos sin estado." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.sinusoidal_path.description", translated_text: "Desplazamiento longitudinal de trayectoria formado por dos oscilaciones periódicas." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.sinusoidal_path.notes", translated_text: "Devuelve un desplazamiento vec2. Los controles de período son divisores positivos y ambas oscilaciones usan la coordenada Z suministrada." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.camera.sinusoidal_path.uses", translated_text: "Ejes curvos de túneles y posiciones de cámara." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.color.complex_domain_coloring.description", translated_text: "Coloración del dominio complejo" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.color.complex_domain_coloring.notes", translated_text: "La fase se asigna al tono en vueltas y la magnitud al brillo acotado, con contornos logarítmicos radiales y angulares opcionales. Cero corresponde al negro con fase indefinida. Una frecuencia angular entera da contornos angulares continuos en la unión. Los valores fraccionarios pueden producir una discontinuidad. La salida RGB es una paleta numérica sin uniformidad perceptual." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.color.complex_domain_coloring.uses", translated_text: "Composición de campos matemáticos y color." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.color.luminance_based_color_quantization.description", translated_text: "Cuantiza la luminancia y conserva las proporciones RGB cuando es posible." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.color.luminance_based_color_quantization.notes", translated_text: "RGB lineal salvo indicación en contrario." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.color.luminance_based_color_quantization.uses", translated_text: "Generación y gradación de color sin estado." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.color.ordered_color_dithering.description", translated_text: "Cuantización RGB ordenada y determinista de Bayer 4x4 en las coordenadas de cuadrícula suministradas." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.color.ordered_color_dithering.notes", translated_text: "RGB lineal salvo indicación en contrario." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.color.ordered_color_dithering.uses", translated_text: "Generación y gradación de color sin estado." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.coordinates.ammann_beenker_tiling_field_2d.description", translated_text: "Campo 2D de teselación de Ammann–Beenker" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.coordinates.ammann_beenker_tiling_field_2d.notes", translated_text: "Rombos de la multirretícula dual con búsqueda local acotada de intersecciones. La validez identifica las muestras sin resolver. El tipo de baldosa distingue las familias según su ángulo agudo (cuadrado o rombo para simetría de orden ocho). Los desplazamientos genéricos de la retícula evitan la mayoría de las intersecciones singulares. La precisión finita y las retículas singulares pueden causar ambigüedad. Sin decoraciones que indiquen reglas de acoplamiento." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.coordinates.ammann_beenker_tiling_field_2d.uses", translated_text: "Patrones geométricos procedurales y composición de color independiente." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.coordinates.archimedean_tiling_coordinates_2d.description", translated_text: "Coordenadas 2D de teselación arquimediana" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.coordinates.archimedean_tiling_coordinates_2d.notes", translated_text: "Teselación exacta de cuadrados truncados 4.8.8 o teselación trihexagonal 3.6.3.6. La distancia al borde se mide dentro del polígono convexo seleccionado y las coordenadas locales se centran en la baldosa." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.coordinates.archimedean_tiling_coordinates_2d.uses", translated_text: "Patrones geométricos procedurales y composición de color independiente." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.coordinates.hyperbolic_tessellation_field_2d.description", translated_text: "Campo 2D de teselación hiperbólica" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.coordinates.hyperbolic_tessellation_field_2d.notes", translated_text: "Reflexiones en el disco de Poincaré hasta un triángulo fundamental (2,p,q). El borde se mide como distancia euclidiana a los espejos de la cámara en coordenadas plegadas, sin medir hasta las aristas del polígono en el disco original. No es válido fuera del disco, con órdenes no hiperbólicos o si se agota el límite de reflexiones." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.coordinates.hyperbolic_tessellation_field_2d.uses", translated_text: "Patrones geométricos procedurales y composición de color independiente." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.coordinates.orthographic_fisheye_ray_projection.description", translated_text: "Lente de ojo de pez ortográfica con disco unitario, sin los rayos paralelos de una cámara ortográfica. Ángulo de visión en radianes. Los rayos inválidos devuelven una dirección limitada con máscara de cero." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.coordinates.orthographic_fisheye_ray_projection.notes", translated_text: "Lente de ojo de pez ortográfica con disco unitario, sin los rayos paralelos de una cámara ortográfica. Ángulo de visión en radianes. Los rayos inválidos devuelven una dirección limitada con máscara de cero." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.coordinates.orthographic_fisheye_ray_projection.uses", translated_text: "Proyección ortográfica de rayos de ojo de pez" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.coordinates.penrose_tiling_coordinate_field_2d.description", translated_text: "Campo de coordenadas 2D de teselación de Penrose" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.coordinates.penrose_tiling_coordinate_field_2d.notes", translated_text: "Rombos de la multirretícula dual con búsqueda local acotada de intersecciones. La validez identifica las muestras sin resolver. El tipo de baldosa distingue las familias según su ángulo agudo (cuadrado o rombo para simetría de orden ocho). Los desplazamientos genéricos de la retícula evitan la mayoría de las intersecciones singulares. La precisión finita y las retículas singulares pueden causar ambigüedad. Sin decoraciones que indiquen reglas de acoplamiento." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.coordinates.penrose_tiling_coordinate_field_2d.uses", translated_text: "Patrones geométricos procedurales y composición de color independiente." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.aeolian_ripple_field_2d.description", translated_text: "Perfil asimétrico de ondulaciones eólicas con modulación transversal de crestas y bandas de ondulaciones secundarias." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.aeolian_ripple_field_2d.notes", translated_text: "Aproximación analítica sin estado ni simulación física." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.aeolian_ripple_field_2d.uses", translated_text: "Terreno procedural y morfología geológica." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.analytical_terrain_erosion_field_2d.description", translated_text: "Incisión orientada según la pendiente de un campo de altura proporcionado, mediante un gradiente proporcionado. Aproximación procedural de la erosión." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.analytical_terrain_erosion_field_2d.notes", translated_text: "Aproximación analítica sin estado ni simulación física." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.analytical_terrain_erosion_field_2d.uses", translated_text: "Terreno procedural y morfología geológica." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.animated_layered_particle_field.description", translated_text: "Campo animado de partículas circulares de bordes suaves, distribuidas en capas de profundidad, con densidad, movimiento y tamaño ajustables." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.animated_layered_particle_field.notes", translated_text: "Hash determinista original de celdas enteras y movimiento independiente por capa. La salida es una máscara escalar que puede alimentar cualquier módulo editable de paleta o color. No se reutiliza código de terceros para el hash ni para la repetición." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.animated_layered_particle_field.uses", translated_text: "Partículas flotantes, polvo a la deriva, bokeh, campos de aspecto nevado y burbujas abstractas." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.diamond_crystal_lattice_field_3d.description", translated_text: "Retícula cúbica de diamante: dos subretículas cúbicas centradas en las caras (FCC), desplazadas un cuarto de la celda cúbica." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.diamond_crystal_lattice_field_3d.notes", translated_text: "Evaluación acotada y sin estado, con vecindarios finitos y aproximaciones procedurales." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.diamond_crystal_lattice_field_3d.uses", translated_text: "Geometría procedural, máscaras y coloración." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.ford_circle_packing_field_2d.description", translated_text: "Conjunto periódico finito de círculos de Ford para racionales reducidos p/q." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.ford_circle_packing_field_2d.notes", translated_text: "Evaluación acotada y sin estado. La validez indica el dominio admitido, sin indicar una cota de error numérico." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.ford_circle_packing_field_2d.uses", translated_text: "Patrones modulares y de teoría de números." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.generalized_bravais_lattice_field_3d.description", translated_text: "Retículas periódicas de puntos cúbicas, cúbicas centradas en el cuerpo y cúbicas centradas en las caras, con separación independiente en cada eje." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.generalized_bravais_lattice_field_3d.notes", translated_text: "Evaluación acotada y sin estado, con vecindarios finitos y aproximaciones procedurales." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.generalized_bravais_lattice_field_3d.uses", translated_text: "Geometría procedural, máscaras y coloración." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.generalized_columnar_joint_field_3d.description", translated_text: "Centros de columnas hexagonales perturbados, con curvatura axial y proximidad aproximada a las juntas de Voronoi." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.generalized_columnar_joint_field_3d.notes", translated_text: "Aproximación analítica sin estado ni simulación física." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.generalized_columnar_joint_field_3d.uses", translated_text: "Terreno procedural y morfología geológica." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.geological_strata_field_3d.description", translated_text: "Bandas sedimentarias plegadas con desplazamiento de falla y espesor variable." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.geological_strata_field_3d.notes", translated_text: "Aproximación analítica sin estado ni simulación física." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.geological_strata_field_3d.uses", translated_text: "Terreno procedural y morfología geológica." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.gradient_compensated_contour_field.description", translated_text: "Aproximación de primer orden de la distancia espacial, sin una SDF exacta." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.gradient_compensated_contour_field.notes", translated_text: "Aproximación de primer orden de la distancia espacial, sin una SDF exacta." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.gradient_compensated_contour_field.uses", translated_text: "Campo de contorno compensado por gradiente" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.hexagonal_dendritic_snowflake_field_2d.description", translated_text: "Copo de nieve geométrico con simetría de orden seis y pares de ramas laterales jerárquicas, sin simulación de crecimiento cristalino." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.hexagonal_dendritic_snowflake_field_2d.notes", translated_text: "Evaluación acotada y sin estado, con vecindarios finitos y aproximaciones procedurales." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.hexagonal_dendritic_snowflake_field_2d.uses", translated_text: "Geometría procedural, máscaras y coloración." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.hierarchical_drainage_ridge_field_2d.description", translated_text: "Red jerárquica de valles ramificados a partir de coordenadas plegadas y repetidas, sin cálculo de cuencas hidrográficas." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.hierarchical_drainage_ridge_field_2d.notes", translated_text: "Aproximación analítica sin estado ni simulación física." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.hierarchical_drainage_ridge_field_2d.uses", translated_text: "Terreno procedural y morfología geológica." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.independent_floating_particle_field_2d.description", translated_text: "Conjunto finito y determinista de partículas luminosas que se desplazan de forma independiente con límites periódicos." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.independent_floating_particle_field_2d.notes", translated_text: "Las extensiones son el semiancho y la semialtura en unidades de posición. El movimiento se repite en ambos ejes mediante las imágenes periódicas más cercanas. La frecuencia se expresa en ciclos por unidad de tiempo. Los extremos del intervalo de radios se ordenan. Las intensidades son aditivas y no se limitan. Cada salida conectada puede requerir una evaluación por separado. La intensidad combinada evalúa ambas contribuciones en un solo bucle." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.independent_floating_particle_field_2d.uses", translated_text: "Luces flotantes, brasas, polvo, burbujas y efectos similares a la nieve." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.modular_cell_classification_2d.description", translated_text: "Clasifica las celdas de una cuadrícula rectangular mediante coordenadas enteras ponderadas y aritmética modular positiva." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.modular_cell_classification_2d.notes", translated_text: "Los controles enteros se redondean al entero más cercano, con los empates hacia el infinito positivo. La clase seleccionada se reduce módulo el número de clases. La posición local se centra en cada celda y se expresa en unidades de entrada. El índice de clase es la salida escalar invocable." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.modular_cell_classification_2d.uses", translated_text: "Máscaras espaciales, asignaciones repetidas de materiales y mosaicos." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.modular_fundamental_domain_field_2d.description", translated_text: "Reducción acotada de PSL(2,Z) en el semiplano superior." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.modular_fundamental_domain_field_2d.notes", translated_text: "Evaluación acotada y sin estado. La validez indica el dominio admitido, sin indicar una cota de error numérico." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.modular_fundamental_domain_field_2d.uses", translated_text: "Patrones modulares y de teoría de números." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.modulated_spherical_shell_density_field_3d.description", translated_text: "La modulación de densidad vale uno de forma predeterminada. La densidad combinada tiene un límite superior y las densidades de los componentes no." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.modulated_spherical_shell_density_field_3d.notes", translated_text: "La modulación de densidad vale uno de forma predeterminada. La densidad combinada tiene un límite superior y las densidades de los componentes no." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.modulated_spherical_shell_density_field_3d.uses", translated_text: "Campo 3D de densidad de capa esférica modulada" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.multiscale_gyroid_density_field_3d.description", translated_text: "Densidad periódica multiescala acotada." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.multiscale_gyroid_density_field_3d.notes", translated_text: "Normalized Field asigna la respuesta seleccionada a 0–1. Signed Field es la media ponderada con signo del giroide. Density es la respuesta normalizada con umbral. La rotación se realiza alrededor de un eje diagonal fijo." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.multiscale_gyroid_density_field_3d.uses", translated_text: "Densidad periódica multiescala acotada." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.procedural_lattice_lines.description", translated_text: "Crea núcleos de líneas orientadas y repetidas y un campo separado de resplandor gaussiano." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.procedural_lattice_lines.notes", translated_text: "Ambas salidas son máscaras escalares, sin componentes RGB. Angle se expresa en radianes. Width y Glow Radius se miden en unidades de coordenadas." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.procedural_lattice_lines.uses", translated_text: "Cuadrículas, retículas romboidales, líneas de neón e intersecciones formadas al combinar dos instancias." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.quadratic_residue_pattern_field_2d.description", translated_text: "Residuos cuadráticos discretos y parábola modular sobre una cuadrícula periódica de enteros." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.quadratic_residue_pattern_field_2d.notes", translated_text: "Evaluación acotada y sin estado. La validez indica el dominio admitido, sin indicar una cota de error numérico." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.quadratic_residue_pattern_field_2d.uses", translated_text: "Patrones modulares y de teoría de números." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.quasicrystalline_interference_field_3d.description", translated_text: "Estrella icosaédrica de vectores de onda con proporción áurea. Interferencia cuasiperiódica sin simulación." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.quasicrystalline_interference_field_3d.notes", translated_text: "Evaluación acotada y sin estado, con vecindarios finitos y aproximaciones procedurales." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.quasicrystalline_interference_field_3d.uses", translated_text: "Geometría procedural, máscaras y coloración." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.randomized_bokeh_disc_field.description", translated_text: "Produce una máscara de disco suave aleatorizada y una intensidad de halo independiente por cada celda de la cuadrícula. También ofrece un brillo radial del disco que se ajusta de forma independiente." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.randomized_bokeh_disc_field.notes", translated_text: "Conecta Local Position y Cell Coordinates desde Staggered Grid Coordinates 2D. El radio y la suavidad usan las mismas unidades de coordenadas que la posición local. La variación por celda es determinista y no requiere texturas. Disc Intensity multiplica Disc Mask por un perfil suave de brillo radial mediante el radio elíptico aleatorizado. Rim Width es una fracción de ese radio. Un brillo de 1 tanto en el centro como en el borde reproduce Disc Mask. Las salidas existentes se conservan." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.randomized_bokeh_disc_field.uses", translated_text: "Bokeh procedural, puntos luminosos, máscaras suaves de partículas y motivos circulares irregulares." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.rayleigh_spectral_scattering_response.description", translated_text: "Respuesta espectral de dispersión de Rayleigh" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.rayleigh_spectral_scattering_response.notes", translated_text: "Fase angular de dispersión simple de Rayleigh normalizada sobre el ángulo sólido, con ponderación RGB relativa según wavelength^-4 y sin transporte atmosférico." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.rayleigh_spectral_scattering_response.uses", translated_text: "Patrones ópticos procedurales y composición de color." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.reciprocal_lattice_interference_field_2d.description", translated_text: "Superposición coherente de vectores recíprocos de una retícula directa oblicua." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.reciprocal_lattice_interference_field_2d.notes", translated_text: "Evaluación acotada y sin estado, con vecindarios finitos y aproximaciones procedurales." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.reciprocal_lattice_interference_field_2d.uses", translated_text: "Geometría procedural, máscaras y coloración." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.stellar_ray_accumulation_3d.description", translated_text: "Acumula puntos luminosos y estelas cromáticas en planos de profundidad cíclicos." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.stellar_ray_accumulation_3d.notes", translated_text: "Planos de profundidad XY en coordenadas del mundo. Los rayos paralelos a los planos devuelven cero. La profundidad se mide desde el origen del rayo a lo largo del eje Z con signo. Hay un candidato generado con semilla por celda muestreada. Las estelas son locales a esa celda y pueden recortarse en sus límites. El color es lineal y no se limita. La intensidad es la luminancia del resultado teñido. La máscara es la cobertura máxima antes de aplicar la ganancia. Sin entradas invocables externas." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.stellar_ray_accumulation_3d.uses", translated_text: "Campos estelares procedurales, movimiento en profundidad y estelas de partículas luminosas." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.tapered_trail_field_2d.description", translated_text: "Estela direccional finita y suave con semiancho variable y atenuación longitudinal." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.tapered_trail_field_2d.notes", translated_text: "Direction apunta desde el anclaje hasta el final de la estela. Los anchos son semianchos en unidades de posición. End Softness es una fracción de la longitud, con desvanecimiento hacia el interior desde ambos extremos. Una dirección o longitud inválida devuelve salidas de cero. Fuera de la estela, el progreso y el ancho se limitan a los valores de los extremos." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.tapered_trail_field_2d.uses", translated_text: "Trazos de partículas, estelas de condensación, haces y colas de cometas." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.truchet_tile_distance_field_2d.description", translated_text: "Campo de distancia 2D para baldosas de Truchet" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.truchet_tile_distance_field_2d.notes", translated_text: "Coordenadas de baldosa centradas y normalizadas. Los bordes de distintas resoluciones pueden quedar desconectados." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.truchet_tile_distance_field_2d.uses", translated_text: "Campo de distancia 2D para baldosas de Truchet" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.volume_density_ray_integrator.description", translated_text: "Muestrea un campo escalar de densidad 3D conectado a lo largo de un rayo e integra la absorción y la emisión de color constante." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.volume_density_ray_integrator.notes", translated_text: "Requiere una fuente escalar de densidad conectada que dependa de la posición. La densidad se muestrea en cada paso del rayo. Los valores negativos se limitan a cero. Integración fija por puntos medios (hasta 64 pasos), atenuación exponencial y terminación anticipada. La dirección se normaliza. Una dirección de longitud cero produce una salida transparente. El color es la emisión acumulada premultiplicada, sin simulación completa de dispersión." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.fields.volume_density_ray_integrator.uses", translated_text: "Nubes, niebla, humo, luz volumétrica y medios procedurales." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.geometry.3d_cellular_tile_field.description", translated_text: "Celdas tridimensionales repetidas con respuesta ajustable en sus límites." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.geometry.3d_cellular_tile_field.notes", translated_text: "Usa coordenadas repetidas centradas y la distancia al límite de celda más cercano. La ganancia controla la intensidad de salida." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.geometry.3d_cellular_tile_field.uses", translated_text: "Superficies facetadas abstractas y máscaras celulares." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.geometry.generalized_girih_geometric_field_2d.description", translated_text: "Entrelazado estrellado periódico inspirado en el girih, mediante familias giradas de rectas paralelas que se cruzan, sin reproducir la teselación girih auténtica de cinco baldosas. La distancia se mide hasta la línea central de la banda más cercana." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.geometry.generalized_girih_geometric_field_2d.notes", translated_text: "Entrelazado estrellado periódico inspirado en el girih, mediante familias giradas de rectas paralelas que se cruzan, sin reproducir la teselación girih auténtica de cinco baldosas. La distancia se mide hasta la línea central de la banda más cercana." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.geometry.generalized_girih_geometric_field_2d.uses", translated_text: "Campos geométricos decorativos y composición reutilizable." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.geometry.interlaced_geometric_weave_field_2d.description", translated_text: "Tejido periódico de cintas ortogonales con paridad alternante en los cruces, selección de la cinta superior y un perfil elevado suave. Sin simulación física de tela." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.geometry.interlaced_geometric_weave_field_2d.notes", translated_text: "Tejido periódico de cintas ortogonales con paridad alternante en los cruces, selección de la cinta superior y un perfil elevado suave. Sin simulación física de tela." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.geometry.interlaced_geometric_weave_field_2d.uses", translated_text: "Campos geométricos decorativos y composición reutilizable." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.analytical_subsurface_scattering_response.description", translated_text: "Aproximación artística de iluminación difusa envolvente y contraluz dependiente del espesor." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.analytical_subsurface_scattering_response.notes", translated_text: "Las direcciones apuntan hacia fuera de la superficie. RGB lineal cuando corresponda. Sin estado persistente ni transporte completo de luz." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.analytical_subsurface_scattering_response.uses", translated_text: "Sombreado analítico reutilizable de materiales." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.anisotropic_microfacet_lighting.description", translated_text: "Distribución GGX anisotrópica con enmascaramiento de Smith y término de Fresnel de Schlick." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.anisotropic_microfacet_lighting.notes", translated_text: "Las direcciones apuntan hacia fuera de la superficie. RGB lineal cuando corresponda. Sin estado persistente ni transporte completo de luz." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.anisotropic_microfacet_lighting.uses", translated_text: "Sombreado analítico reutilizable de materiales." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.atmospheric_height_fog.description", translated_text: "Densidad exponencial analítica en función de la altura, integrada a lo largo de un segmento recto, con profundidad óptica acotada." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.atmospheric_height_fog.notes", translated_text: "RGB lineal cuando corresponda. Las direcciones apuntan hacia fuera de la superficie. Sin transporte completo de luz." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.atmospheric_height_fog.uses", translated_text: "Iluminación analítica sin estado y sombreado artístico." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.beer_lambert_transmittance.description", translated_text: "Transmisión exponencial de luz a través de un medio participante homogéneo." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.beer_lambert_transmittance.notes", translated_text: "La densidad, la extinción y la distancia se limitan a valores no negativos. Se limita la profundidad óptica para mantener la estabilidad numérica." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.beer_lambert_transmittance.uses", translated_text: "Atenuación óptica, niebla, absorción y sombreado volumétrico." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.clearcoat_layer_lighting.description", translated_text: "Capa dieléctrica aproximada sobre el sombreado base suministrado, con atenuación de Fresnel y realce GGX." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.clearcoat_layer_lighting.notes", translated_text: "RGB lineal cuando corresponda. Las direcciones apuntan hacia fuera de la superficie. Sin transporte completo de luz." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.clearcoat_layer_lighting.uses", translated_text: "Iluminación analítica sin estado y sombreado artístico." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.conductor_fresnel_rgb_response.description", translated_text: "Reflectancia de Fresnel no polarizada para conductores mediante las constantes ópticas RGB eta y el coeficiente de extinción k." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.conductor_fresnel_rgb_response.notes", translated_text: "RGB lineal cuando corresponda. Las direcciones apuntan hacia fuera de la superficie. Sin transporte completo de luz." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.conductor_fresnel_rgb_response.uses", translated_text: "Iluminación analítica sin estado y sombreado artístico." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.distance_fog.description", translated_text: "Mezcla el color de la escena con el de la niebla según una profundidad lineal entre los límites cercano y lejano." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.distance_fog.notes", translated_text: "Los límites cercano y lejano definen el intervalo lineal de profundidad. La densidad escala el factor de interpolación, limitado a [0,1]." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.distance_fog.uses", translated_text: "Desvanecimiento con la profundidad para escenas renderizadas por marcha de rayos." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.ggx_microfacet_lighting.description", translated_text: "Iluminación GGX de microfacetas" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.ggx_microfacet_lighting.notes", translated_text: "Iluminación directa en RGB lineal, sin atenuación por distancia ni mapeo tonal." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.ggx_microfacet_lighting.uses", translated_text: "Iluminación GGX de microfacetas" },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.henyey_greenstein_scattering.description", translated_text: "Evalúa una o dos funciones de fase de dispersión angular." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.henyey_greenstein_scattering.notes", translated_text: "La dirección incidente es la propagación de la luz hacia la muestra. La dirección saliente apunta desde la muestra hacia el observador. Las direcciones nulas devuelven dispersión y coseno de cero. La normalización física integra a uno antes de escalar la intensidad. La relativa omite 4 pi. La salida HDR es intencional." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.henyey_greenstein_scattering.uses", translated_text: "Niebla, nubes, polvo e iluminación volumétrica direccional." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.oren_nayar_diffuse_lighting.description", translated_text: "Modelo difuso rugoso simplificado habitual de Oren–Nayar, ponderado por el coseno." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.oren_nayar_diffuse_lighting.notes", translated_text: "Las direcciones apuntan hacia fuera de la superficie. RGB lineal cuando corresponda. Sin estado persistente ni transporte completo de luz." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.oren_nayar_diffuse_lighting.uses", translated_text: "Sombreado analítico reutilizable de materiales." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.pearlescent_material_response.description", translated_text: "Coloración nacarada artística con capas en el cuerpo y en ángulos rasantes, sin simulación espectral." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.pearlescent_material_response.notes", translated_text: "Las direcciones apuntan hacia fuera de la superficie. RGB lineal cuando corresponda. Sin estado persistente ni transporte completo de luz." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.pearlescent_material_response.uses", translated_text: "Sombreado analítico reutilizable de materiales." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.procedural_microfacet_glint_field.description", translated_text: "Microfacetas orientadas mediante hash de celda, con respuesta angular de destellos acotada y sin muestreo de texturas." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.procedural_microfacet_glint_field.notes", translated_text: "Las direcciones apuntan hacia fuera de la superficie. RGB lineal cuando corresponda. Sin estado persistente ni transporte completo de luz." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.procedural_microfacet_glint_field.uses", translated_text: "Sombreado analítico reutilizable de materiales." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.retroreflective_material_response.description", translated_text: "Lóbulo empírico de retroreflexión acotado, centrado en la dirección de la luz incidente." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.retroreflective_material_response.notes", translated_text: "Las direcciones apuntan hacia fuera de la superficie. RGB lineal cuando corresponda. Sin estado persistente ni transporte completo de luz." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.retroreflective_material_response.uses", translated_text: "Sombreado analítico reutilizable de materiales." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.rgb_beer_lambert_transmittance.description", translated_text: "Aplica absorción exponencial independiente a los canales RGB." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.rgb_beer_lambert_transmittance.notes", translated_text: "Densidad, distancia y extinción no negativas. La profundidad óptica se limita a 80. El color HDR incidente no se limita." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.rgb_beer_lambert_transmittance.uses", translated_text: "Vidrio coloreado, niebla y atenuación dependiente de la longitud de onda." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.two_tone_gooch_shading.description", translated_text: "Sombreado ilustrativo de tonos cálidos a fríos con realce especular opcional." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.two_tone_gooch_shading.notes", translated_text: "RGB lineal cuando corresponda. Las direcciones apuntan hacia fuera de la superficie. Sin transporte completo de luz." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.two_tone_gooch_shading.uses", translated_text: "Iluminación analítica sin estado y sombreado artístico." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.velvet_fabric_sheen_response.description", translated_text: "Brillo artístico de tela en ángulos rasantes con distribución de semivectores orientados hacia atrás." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.velvet_fabric_sheen_response.notes", translated_text: "RGB lineal cuando corresponda. Las direcciones apuntan hacia fuera de la superficie. Sin transporte completo de luz." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.velvet_fabric_sheen_response.uses", translated_text: "Iluminación analítica sin estado y sombreado artístico." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.ward_anisotropic_specular_response.description", translated_text: "BRDF anisotrópica exponencial de Ward, distinta de la distribución GGX de cola larga." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.ward_anisotropic_specular_response.notes", translated_text: "RGB lineal cuando corresponda. Las direcciones apuntan hacia fuera de la superficie. Sin transporte completo de luz." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.lighting.ward_anisotropic_specular_response.uses", translated_text: "Iluminación analítica sin estado y sombreado artístico." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.noise.triangular_lattice_field.description", translated_text: "Campo de valores continuo y lineal por tramos, interpolado sobre celdas triangulares equiláteras." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.noise.triangular_lattice_field.notes", translated_text: "Implementación independiente de una retícula equilátera. La semilla se convierte en un entero no negativo. Cambiarla modifica los valores de los vértices." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.noise.triangular_lattice_field.uses", translated_text: "Campos de altura de terreno facetado, texturas de pocos polígonos y variación geométrica determinista." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.patterns.hexagonal_grid_pattern.description", translated_text: "Construye máscaras de contorno hexagonal, celda rellena y punto central a partir de una posición local a la celda." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.patterns.hexagonal_grid_pattern.notes", translated_text: "Conecta Local Position desde Hexagonal Grid Coordinates 2D. Usa el mismo Cell Radius en ambos módulos. Outline Width y Edge Softness son distancias en el espacio del mundo. Las salidas son máscaras escalares en [0,1]. Boundary Distance es el margen con signo respecto a los planos de soporte, sin dar la distancia euclidiana exacta fuera de las esquinas. Normalized Radius no está acotado fuera de la celda. El sector cero empieza a 30 grados. El origen devuelve cero." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.patterns.hexagonal_grid_pattern.uses", translated_text: "Contornos de panal, centros de celda luminosos y máscaras decorativas de seis lados." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.test.universal_test.description", translated_text: "Módulo universal de diagnóstico con muestreo ajustable y productores invocables 2D/3D independientes." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.test.universal_test.notes", translated_text: "Los parámetros X/Y/Z y UV X/Y son ajustables. Las entradas invocables 2D/3D son opcionales y usan un campo radial/circular determinista de forma predeterminada. La vista previa prioriza Field 3D, luego Field 2D y finalmente las entradas de diagnóstico originales. Position Reference usa la posición de muestreo configurada en lugar de las coordenadas de pantalla. Las salidas invocables son independientes: 2D evalúa length(p)-1.0 y 3D evalúa length(p)-1.0. Output Color es el conector inferior." },
    FactoryTranslation { locale: "es-US", key: "maker.metadata.screenshaver.test.universal_test.uses", translated_text: "Usa la referencia de posición para probar la estimación de la normal o conecta salidas invocables Field 2D / Field 3D a otras instancias de diagnóstico para muestrear campos de forma determinista." },
];
