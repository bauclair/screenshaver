cmake_minimum_required(VERSION 3.21)
project(ScreenshaverKdeHost LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_AUTOMOC ON)

# Keep build-tree runtime paths relocatable.  The plugin is packaged beside
# libscreenshaver.so, so its private Screenshaver dependency must resolve via
# $ORIGIN rather than retaining the temporary build directory.
set(CMAKE_BUILD_RPATH_USE_ORIGIN TRUE)

find_package(Qt6 REQUIRED COMPONENTS Core DBus Gui Qml Quick)
option(SCREENSHAVER_USE_KSCREEN "Use KDE KScreen for display discovery" ON)
set(SCREENSHAVER_DISCOVERY_LIBRARIES Qt6::Core Qt6::Gui)
if(SCREENSHAVER_USE_KSCREEN)
    find_package(KF6Screen REQUIRED)
    list(APPEND SCREENSHAVER_DISCOVERY_LIBRARIES KF6::Screen)
endif()

# Loadable by the independent Rust supervisor, not by Plasma QML.
add_library(ScreenshaverKScreen SHARED kscreen_discovery.cpp)
target_link_libraries(ScreenshaverKScreen PRIVATE ${SCREENSHAVER_DISCOVERY_LIBRARIES})
set_target_properties(ScreenshaverKScreen PROPERTIES BUILD_WITH_INSTALL_RPATH TRUE BUILD_RPATH "$ORIGIN" INSTALL_RPATH "$ORIGIN" INSTALL_RPATH_USE_LINK_PATH FALSE)

# Isolated one-shot discovery process; the main Rust application never loads Qt.
add_executable(screenshaver-kscreen-discover kscreen_discovery.cpp)
target_compile_definitions(screenshaver-kscreen-discover PRIVATE SCREENSHAVER_KSCREEN_STANDALONE=1)
target_link_libraries(screenshaver-kscreen-discover PRIVATE ${SCREENSHAVER_DISCOVERY_LIBRARIES})

if(NOT SCREENSHAVER_USE_KSCREEN)
    target_compile_definitions(ScreenshaverKScreen PRIVATE SCREENSHAVER_QT_SCREEN_DISCOVERY=1)
    target_compile_definitions(screenshaver-kscreen-discover PRIVATE SCREENSHAVER_QT_SCREEN_DISCOVERY=1)
endif()


set(
    SCREENSHAVER_RENDERER_LIBRARY
    ""
    CACHE FILEPATH
    "Path to kde-renderer libscreenshaver.so"
)

if(NOT SCREENSHAVER_RENDERER_LIBRARY)
    message(
        FATAL_ERROR
        "SCREENSHAVER_RENDERER_LIBRARY must point to kde-renderer libscreenshaver.so"
    )
endif()

if(NOT EXISTS "${SCREENSHAVER_RENDERER_LIBRARY}")
    message(
        FATAL_ERROR
        "Screenshaver renderer library does not exist: ${SCREENSHAVER_RENDERER_LIBRARY}"
    )
endif()

add_library(
    ScreenshaverNativeGLPlugin
    SHARED
    plugin.cpp
    native_opengl_underlay.cpp
    native_opengl_underlay.h
    native_opengl_renderer.cpp
    native_opengl_renderer.h
    native_wallpaper_presenter.cpp
    native_wallpaper_presenter.h
)

target_link_libraries(
    ScreenshaverNativeGLPlugin
    PRIVATE
        Qt6::Core
        Qt6::DBus
        Qt6::Gui
        Qt6::Qml
        Qt6::Quick
        "${SCREENSHAVER_RENDERER_LIBRARY}"
)

set_target_properties(
    ScreenshaverNativeGLPlugin
    PROPERTIES
        LIBRARY_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/qml/ScreenshaverNativeGL"

        # The production package copies libscreenshaver.so beside this plugin.
        # Use the final relocatable RPATH in the build artifact itself so CMake
        # never records kde-renderer/target/... (or Nix's /build directory).
        BUILD_WITH_INSTALL_RPATH TRUE
        BUILD_RPATH "$ORIGIN"
        INSTALL_RPATH "$ORIGIN"
        INSTALL_RPATH_USE_LINK_PATH FALSE
)

add_custom_command(
    TARGET ScreenshaverNativeGLPlugin
    POST_BUILD
    COMMAND
        ${CMAKE_COMMAND}
        -E copy_if_different
        "${CMAKE_CURRENT_SOURCE_DIR}/qmldir"
        "${CMAKE_BINARY_DIR}/qml/ScreenshaverNativeGL/qmldir"
)
