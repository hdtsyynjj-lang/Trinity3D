# Trinity3D -- a modernized fork of the Quake II engine (GPL, id Software 2001)
#
# Builds, depending on platform:
#   quake2      executable (client + server)
#   game        single-player / deathmatch game library (baseq2/game*.so|dll)
#   ctfgame     Capture-the-Flag game library          (baseq2/ctf/game*.so|dll)
#   ref_soft    software renderer library
#   ref_gl      OpenGL renderer library
#
# The engine is built entirely from the original pure-C sources (C_ONLY):
# the 1990s hand-written assembly files are no longer used, so the code
# builds and runs on contemporary 64-bit Linux and Windows.

cmake_minimum_required(VERSION 3.16)
project(Trinity3D C)

set(CMAKE_C_STANDARD 99)
set(CMAKE_C_STANDARD_REQUIRED ON)
set(CMAKE_C_EXTENSIONS ON) # gnu99: mremap(), strdup()-family, etc.

if(NOT CMAKE_BUILD_TYPE AND NOT CMAKE_CONFIGURATION_TYPES)
    set(CMAKE_BUILD_TYPE Release CACHE STRING "Build type" FORCE)
endif()

option(TRINITY_DEDICATED "Build a dedicated-server-only executable (no video/input/sound drivers)" OFF)
option(TRINITY_BUILD_CTF "Build the Capture-the-Flag game library" ON)
option(TRINITY_NATIVE "Optimize for the build machine (-march=native, GCC/Clang only)" OFF)
option(TRINITY_LTO "Enable link-time optimization" OFF)

if(TRINITY_LTO)
    include(CheckIPOSupported)
    check_ipo_supported(RESULT _lto_ok OUTPUT _lto_out)
    if(_lto_ok)
        set(CMAKE_INTERPROCEDURAL_OPTIMIZATION TRUE)
    else()
        message(WARNING "LTO requested but not available: ${_lto_out}")
    endif()
endif()

set(SRC ${CMAKE_CURRENT_SOURCE_DIR})

# ---------------------------------------------------------------------------
# Platform capability detection
# ---------------------------------------------------------------------------
set(_trinity_client OFF)
set(_trinity_has_x11 OFF)
set(_trinity_has_opengl OFF)

if(WIN32)
    set(_trinity_client ON)
elseif(UNIX AND NOT APPLE)
    find_package(X11 QUIET COMPONENTS Xext)
    if(X11_FOUND)
        set(_trinity_has_x11 ON)
    endif()
    find_package(OpenGL QUIET)
    if(OpenGL_FOUND)
        set(_trinity_has_opengl ON)
    endif()
    if(_trinity_has_x11 AND NOT TRINITY_DEDICATED)
        set(_trinity_client ON)
    elseif(TRINITY_DEDICATED)
        message(STATUS "Trinity3D: dedicated-server build requested")
    else()
        message(WARNING "Trinity3D: X11 development files not found - "
                        "building the dedicated-server executable instead. "
                        "Install libx11-dev/libxext-dev for the full client.")
    endif()
else()
    message(WARNING "Trinity3D: unsupported platform for the game client - "
                    "only the game library will be built")
endif()

# ---------------------------------------------------------------------------
# Common settings
# ---------------------------------------------------------------------------
add_compile_definitions(C_ONLY)

if(UNIX)
    add_compile_definitions(stricmp=strcasecmp)
endif()

if(CMAKE_C_COMPILER_ID MATCHES "GNU|Clang")
    # Correctness first: this code base type-puns through pointers, so
    # strict aliasing must stay off. -ffast-math is deliberately NOT used:
    # the engine relies on NaN bit checks (IS_NAN in q_shared.h).
    add_compile_options(
        -Wall
        -Werror=implicit-function-declaration
        -fno-strict-aliasing
        -fno-math-errno
        $<$<CONFIG:Release>:-fomit-frame-pointer>
    )
    if(TRINITY_NATIVE)
        add_compile_options(-march=native)
    endif()
elseif(MSVC)
    add_compile_options(/W3 /utf-8)
    add_compile_definitions(
        _CRT_SECURE_NO_WARNINGS
        _CRT_NONSTDC_NO_WARNINGS
        NOMINMAX
        stricmp=_stricmp
        strnicmp=_strnicmp
    )
endif()

# ---------------------------------------------------------------------------
# Source lists (mirrors unix/makefile, linux/Makefile.i386 and the VS6
# projects quake2.dsp / ref_gl.dsp / ref_soft.dsp, minus assembly files)
# ---------------------------------------------------------------------------
set(QCOMMON_SOURCES
    qcommon/cmd.c
    qcommon/cmodel.c
    qcommon/common.c
    qcommon/crc.c
    qcommon/cvar.c
    qcommon/files.c
    qcommon/md4.c
    qcommon/net_chan.c
    qcommon/pmove.c
)

set(CLIENT_SOURCES
    client/cl_cin.c
    client/cl_ents.c
    client/cl_fx.c
    client/cl_input.c
    client/cl_inv.c
    client/cl_main.c
    client/cl_newfx.c
    client/cl_parse.c
    client/cl_pred.c
    client/cl_scrn.c
    client/cl_tent.c
    client/cl_view.c
    client/console.c
    client/keys.c
    client/menu.c
    client/qmenu.c
    client/snd_dma.c
    client/snd_mem.c
    client/snd_mix.c
    game/m_flash.c
    game/q_shared.c
)

set(SERVER_SOURCES
    server/sv_ccmds.c
    server/sv_ents.c
    server/sv_game.c
    server/sv_init.c
    server/sv_main.c
    server/sv_send.c
    server/sv_user.c
    server/sv_world.c
)

set(GAME_SOURCES
    game/g_ai.c
    game/g_chase.c
    game/g_cmds.c
    game/g_combat.c
    game/g_func.c
    game/g_items.c
    game/g_main.c
    game/g_misc.c
    game/g_monster.c
    game/g_phys.c
    game/g_save.c
    game/g_spawn.c
    game/g_svcmds.c
    game/g_target.c
    game/g_trigger.c
    game/g_turret.c
    game/m_infantry.c
    # ^ infantry_stand/infantry_die used by SP_turret_driver (see above)
    game/g_utils.c
    game/g_weapon.c
    game/m_actor.c
    game/m_berserk.c
    game/m_boss2.c
    game/m_boss3.c
    game/m_boss31.c
    game/m_boss32.c
    game/m_brain.c
    game/m_chick.c
    game/m_flipper.c
    game/m_float.c
    game/m_flyer.c
    game/m_gladiator.c
    game/m_gunner.c
    game/m_hover.c
    game/m_infantry.c
    game/m_insane.c
    game/m_medic.c
    game/m_move.c
    game/m_mutant.c
    game/m_parasite.c
    game/m_soldier.c
    game/m_supertank.c
    game/m_tank.c
    game/p_client.c
    game/p_hud.c
    game/p_trail.c
    game/p_view.c
    game/p_weapon.c
    game/q_shared.c
    game/m_flash.c
)

set(CTF_SOURCES
    ctf/g_ai.c
    ctf/g_chase.c
    ctf/g_cmds.c
    ctf/g_combat.c
    ctf/g_ctf.c
    ctf/g_func.c
    ctf/g_items.c
    ctf/g_main.c
    ctf/g_misc.c
    ctf/g_monster.c
    ctf/g_phys.c
    ctf/g_save.c
    ctf/g_spawn.c
    ctf/g_svcmds.c
    ctf/g_target.c
    ctf/g_trigger.c
    game/g_turret.c
    game/m_infantry.c
    # ^ infantry_stand/infantry_die used by SP_turret_driver (see above)
    # ^ the GPL release does not ship ctf/g_turret.c (SP_turret_*),
    #   the base-game turret code compiles cleanly against the CTF headers
    ctf/g_utils.c
    ctf/g_weapon.c
    ctf/m_move.c
    ctf/p_client.c
    ctf/p_hud.c
    ctf/p_menu.c
    ctf/p_trail.c
    ctf/p_view.c
    ctf/p_weapon.c
    ctf/q_shared.c
)

set(REF_SOFT_SOURCES
    ref_soft/r_aclip.c
    ref_soft/r_alias.c
    ref_soft/r_bsp.c
    ref_soft/r_draw.c
    ref_soft/r_edge.c
    ref_soft/r_image.c
    ref_soft/r_light.c
    ref_soft/r_main.c
    ref_soft/r_misc.c
    ref_soft/r_model.c
    ref_soft/r_part.c
    ref_soft/r_poly.c
    ref_soft/r_polyse.c
    ref_soft/r_rast.c
    ref_soft/r_scan.c
    ref_soft/r_sprite.c
    ref_soft/r_surf.c
)

set(REF_GL_SOURCES
    ref_gl/gl_draw.c
    ref_gl/gl_image.c
    ref_gl/gl_light.c
    ref_gl/gl_mesh.c
    ref_gl/gl_model.c
    ref_gl/gl_rmain.c
    ref_gl/gl_rmisc.c
    ref_gl/gl_rsurf.c
    ref_gl/gl_warp.c
)

# Resolve relative to the source root
foreach(_list CLIENT_SOURCES SERVER_SOURCES QCOMMON_SOURCES GAME_SOURCES
              CTF_SOURCES REF_SOFT_SOURCES REF_GL_SOURCES)
    set(_resolved)
    foreach(_f ${${_list}})
        list(APPEND _resolved ${SRC}/${_f})
    endforeach()
    set(${_list} ${_resolved})
endforeach()

set(INCLUDE_DIRS
    ${SRC}/client
    ${SRC}/server
    ${SRC}/qcommon
    ${SRC}/game
    ${SRC}/ref_gl
    ${SRC}/ref_soft
)

# ---------------------------------------------------------------------------
# Game library name must match what Sys_GetGameAPI() looks for
# (linux/sys_linux.c / win32/sys_win.c)
# ---------------------------------------------------------------------------
if(WIN32)
    if(CMAKE_SIZEOF_VOID_P EQUAL 8)
        set(GAME_LIB_NAME gamex64)
    else()
        set(GAME_LIB_NAME gamex86)
    endif()
elseif(UNIX)
    string(TOLOWER "${CMAKE_SYSTEM_PROCESSOR}" _arch)
    if(_arch MATCHES "x86_64|amd64")
        set(GAME_LIB_NAME gamex86_64)
    elseif(_arch MATCHES "i[3456]86")
        set(GAME_LIB_NAME gamei386)
    elseif(_arch MATCHES "aarch64|arm64")
        set(GAME_LIB_NAME gameaarch64)
    else()
        set(GAME_LIB_NAME game)
    endif()
else()
    set(GAME_LIB_NAME game)
endif()

# ---------------------------------------------------------------------------
# game library (baseq2)
# ---------------------------------------------------------------------------
add_library(game MODULE ${GAME_SOURCES})
target_include_directories(game PRIVATE ${INCLUDE_DIRS})
set_target_properties(game PROPERTIES
    PREFIX ""
    OUTPUT_NAME ${GAME_LIB_NAME}
)

if(WIN32)
    target_sources(game PRIVATE ${SRC}/game/game.def)
endif()

if(TRINITY_BUILD_CTF)
    add_library(ctfgame MODULE ${CTF_SOURCES})
    target_include_directories(ctfgame PRIVATE
        ${SRC}/ctf ${SRC}/client ${SRC}/server ${SRC}/qcommon)
    set_target_properties(ctfgame PROPERTIES
        PREFIX ""
        OUTPUT_NAME ${GAME_LIB_NAME}
    )
    if(WIN32)
        target_sources(ctfgame PRIVATE ${SRC}/ctf/ctf.def)
    endif()
endif()

# ---------------------------------------------------------------------------
# Executable (quake2 client or dedicated server)
# ---------------------------------------------------------------------------
set(_exe_sources
    ${CLIENT_SOURCES}
    ${SERVER_SOURCES}
    ${QCOMMON_SOURCES}
)

set(_build_exe OFF)
if(WIN32)
    set(_build_exe ON)
    list(APPEND _exe_sources
        ${SRC}/win32/sys_win.c
        ${SRC}/win32/q_shwin.c
        ${SRC}/win32/net_wins.c
        ${SRC}/win32/in_win.c
        ${SRC}/win32/snd_win.c
        ${SRC}/win32/cd_win.c
        ${SRC}/win32/vid_dll.c
        ${SRC}/win32/vid_menu.c
        ${SRC}/win32/conproc.c
        ${SRC}/client/x86.c
        ${SRC}/win32/q2.rc
    )
elseif(UNIX)
    set(_build_exe ON)
    if(_trinity_client)
        list(APPEND _exe_sources
            ${SRC}/linux/sys_linux.c
            ${SRC}/linux/q_shlinux.c
            ${SRC}/linux/net_udp.c
            ${SRC}/linux/glob.c
            ${SRC}/linux/cd_linux.c
            ${SRC}/linux/snd_linux.c
            ${SRC}/linux/vid_so.c
            ${SRC}/linux/vid_menu.c
        )
    else()
        list(APPEND _exe_sources
            ${SRC}/linux/sys_linux.c
            ${SRC}/linux/q_shlinux.c
            ${SRC}/linux/net_udp.c
            ${SRC}/linux/glob.c
            ${SRC}/null/vid_null.c
            ${SRC}/null/in_null.c
            ${SRC}/null/snddma_null.c
            ${SRC}/null/cd_null.c
        )
    endif()
endif()

if(_build_exe)
    add_executable(quake2 ${_exe_sources})
    target_include_directories(quake2 PRIVATE ${INCLUDE_DIRS})
    set_target_properties(quake2 PROPERTIES OUTPUT_NAME quake2)

    if(WIN32)
        # win32/sys_win.c provides WinMain() -> Windows GUI subsystem
        set_target_properties(quake2 PROPERTIES WIN32_EXECUTABLE TRUE)
        target_link_libraries(quake2 PRIVATE ws2_32 winmm dsound)
        list(APPEND _trinity_include_platform ${SRC}/win32)
    elseif(UNIX)
        target_link_libraries(quake2 PRIVATE dl m)
        if(NOT _trinity_client)
            target_compile_definitions(quake2 PRIVATE DEDICATED_ONLY)
        endif()
    endif()
    if(WIN32 OR UNIX)
        target_include_directories(quake2 PRIVATE ${SRC}/win32 ${SRC}/linux)
    endif()

    # Stage a runnable tree next to the executable:
    #   quake2[.exe], ref_soft.*, ref_gl.*, baseq2/{game*,config.cfg,ctf/game*}
    add_custom_command(TARGET quake2 POST_BUILD
        COMMAND ${CMAKE_COMMAND} -E copy_directory
                ${SRC}/baseq2 $<TARGET_FILE_DIR:quake2>/baseq2
        COMMENT "Staging baseq2 next to the executable")
endif()

# ---------------------------------------------------------------------------
# ref_soft library
# ---------------------------------------------------------------------------
if(WIN32 OR _trinity_has_x11)
    add_library(ref_soft MODULE ${REF_SOFT_SOURCES})
    target_include_directories(ref_soft PRIVATE ${INCLUDE_DIRS})
    set_target_properties(ref_soft PROPERTIES PREFIX "" OUTPUT_NAME ref_soft)

    if(WIN32)
        target_sources(ref_soft PRIVATE
            ${SRC}/game/q_shared.c
            ${SRC}/win32/q_shwin.c
            ${SRC}/win32/rw_imp.c
            ${SRC}/win32/rw_dib.c
            ${SRC}/win32/rw_ddraw.c
            ${SRC}/ref_soft/ref_soft.def
        )
        target_include_directories(ref_soft PRIVATE ${SRC}/win32 ${SRC}/linux)
        target_link_libraries(ref_soft PRIVATE ddraw dxguid)
    else()
        target_sources(ref_soft PRIVATE
            ${SRC}/linux/q_shlinux.c
            ${SRC}/linux/glob.c
            ${SRC}/linux/rw_x11.c
            ${SRC}/game/q_shared.c
        )
        target_include_directories(ref_soft PRIVATE ${SRC}/linux)
        target_link_libraries(ref_soft PRIVATE dl m)
        if(TARGET X11::X11)
            target_link_libraries(ref_soft PRIVATE X11::X11)
            if(TARGET X11::Xext)
                target_link_libraries(ref_soft PRIVATE X11::Xext)
            endif()
        elseif(X11_LIBRARIES)
            target_link_libraries(ref_soft PRIVATE ${X11_LIBRARIES})
        else()
            target_link_libraries(ref_soft PRIVATE X11 Xext)
        endif()
    endif()

    if(_build_exe)
        add_custom_command(TARGET ref_soft POST_BUILD
            COMMAND ${CMAKE_COMMAND} -E copy_if_different
                    $<TARGET_FILE:ref_soft>
                    $<TARGET_FILE_DIR:quake2>/ref_soft$<TARGET_FILE_SUFFIX:ref_soft>)
    endif()
endif()

# ---------------------------------------------------------------------------
# ref_gl library
# ---------------------------------------------------------------------------
if(WIN32 OR (_trinity_has_x11 AND _trinity_has_opengl))
    add_library(ref_gl MODULE ${REF_GL_SOURCES})
    target_include_directories(ref_gl PRIVATE ${INCLUDE_DIRS})
    set_target_properties(ref_gl PROPERTIES PREFIX "" OUTPUT_NAME ref_gl)

    if(WIN32)
        target_sources(ref_gl PRIVATE
            ${SRC}/win32/glw_imp.c
            ${SRC}/win32/q_shwin.c
            ${SRC}/win32/qgl_win.c
            ${SRC}/game/q_shared.c
            ${SRC}/ref_gl/ref_gl.def
        )
        target_include_directories(ref_gl PRIVATE ${SRC}/win32)
    else()
        # Trinity3D addition: X11/GLX implementation (linux/glx_imp.c).
        # qgl_linux.c binds the libGL entry points directly, like the
        # original Glide/SVGA build did, so we link libGL here.
        target_sources(ref_gl PRIVATE
            ${SRC}/linux/glx_imp.c
            ${SRC}/linux/qgl_linux.c
            ${SRC}/linux/q_shlinux.c
            ${SRC}/linux/glob.c
            ${SRC}/game/q_shared.c
        )
        target_include_directories(ref_gl PRIVATE ${SRC}/linux)
        if(TARGET OpenGL::GL)
            target_link_libraries(ref_gl PRIVATE OpenGL::GL)
        else()
            target_link_libraries(ref_gl PRIVATE GL)
        endif()
        # gl_image.c calls gluBuild2DMipmaps()/gluScaleImage() directly
        if(TARGET OpenGL::GLU)
            target_link_libraries(ref_gl PRIVATE OpenGL::GLU)
        else()
            target_link_libraries(ref_gl PRIVATE GLU)
        endif()
        target_link_libraries(ref_gl PRIVATE dl m)
        if(TARGET X11::X11)
            target_link_libraries(ref_gl PRIVATE X11::X11)
        elseif(X11_LIBRARIES)
            target_link_libraries(ref_gl PRIVATE ${X11_LIBRARIES})
        else()
            target_link_libraries(ref_gl PRIVATE X11)
        endif()
    endif()

    if(_build_exe)
        add_custom_command(TARGET ref_gl POST_BUILD
            COMMAND ${CMAKE_COMMAND} -E copy_if_different
                    $<TARGET_FILE:ref_gl>
                    $<TARGET_FILE_DIR:quake2>/ref_gl$<TARGET_FILE_SUFFIX:ref_gl>)
    endif()
endif()

# ---------------------------------------------------------------------------
# Stage game libraries into baseq2/ next to the executable
# ---------------------------------------------------------------------------
if(_build_exe)
    add_custom_command(TARGET game POST_BUILD
        COMMAND ${CMAKE_COMMAND} -E copy_if_different
                $<TARGET_FILE:game>
                $<TARGET_FILE_DIR:quake2>/baseq2/$<TARGET_FILE_NAME:game>)
    if(TARGET ctfgame)
        add_custom_command(TARGET ctfgame POST_BUILD
            COMMAND ${CMAKE_COMMAND} -E make_directory
                    $<TARGET_FILE_DIR:quake2>/baseq2/ctf
            COMMAND ${CMAKE_COMMAND} -E copy_if_different
                    $<TARGET_FILE:ctfgame>
                    $<TARGET_FILE_DIR:quake2>/baseq2/ctf/$<TARGET_FILE_NAME:ctfgame>)
    endif()
endif()

# ---------------------------------------------------------------------------
# Summary
# ---------------------------------------------------------------------------
message(STATUS "")
message(STATUS "Trinity3D build configuration:")
message(STATUS "  Build type       : ${CMAKE_BUILD_TYPE}")
message(STATUS "  Client           : ${_trinity_client}")
message(STATUS "  Dedicated server : ${TRINITY_DEDICATED}")
message(STATUS "  Game library     : ${GAME_LIB_NAME}")
message(STATUS "  CTF library      : ${TRINITY_BUILD_CTF}")
message(STATUS "")
