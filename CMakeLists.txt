cmake_minimum_required(VERSION 3.20)
project(Quake2_Trinity3D C)

set(CMAKE_C_STANDARD 99)

if(MSVC)
    add_compile_definitions(_CRT_SECURE_NO_WARNINGS _WINSOCK_DEPRECATED_NO_WARNINGS WIN32 _WINDOWS C_ONLY)
    add_compile_options(/W1 /MP)
endif()

# Shared / common
set(QCOMMON_SRCS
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

# Server
set(SERVER_SRCS
    server/sv_ccmds.c
    server/sv_ents.c
    server/sv_game.c
    server/sv_init.c
    server/sv_main.c
    server/sv_send.c
    server/sv_user.c
    server/sv_world.c
)

# Client
set(CLIENT_SRCS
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
    client/x86.c
)

# Win32 platform layer
set(WIN32_SRCS
    win32/cd_win.c
    win32/conproc.c
    win32/in_win.c
    win32/net_wins.c
    win32/q_shwin.c
    win32/snd_win.c
    win32/sys_win.c
    win32/vid_dll.c
    win32/vid_menu.c
)

# Main executable: quake2.exe
add_executable(quake2 WIN32
    ${QCOMMON_SRCS}
    ${SERVER_SRCS}
    ${CLIENT_SRCS}
    ${WIN32_SRCS}
    game/q_shared.c
    game/m_flash.c
)
target_include_directories(quake2 PRIVATE ${CMAKE_SOURCE_DIR})
target_link_libraries(quake2 PRIVATE winmm wsock32 ws2_32)

# Game DLL: gamex86_64.dll (or gamex86.dll on 32-bit)
file(GLOB GAME_SRCS "game/*.c")
add_library(game SHARED ${GAME_SRCS} game/game.def)
target_include_directories(game PRIVATE ${CMAKE_SOURCE_DIR}/game)
if(CMAKE_SIZEOF_VOID_P EQUAL 8)
    set_target_properties(game PROPERTIES OUTPUT_NAME "gamex86_64")
else()
    set_target_properties(game PROPERTIES OUTPUT_NAME "gamex86")
endif()

# OpenGL renderer DLL: ref_gl.dll
file(GLOB REF_GL_SRCS "ref_gl/*.c")
add_library(ref_gl SHARED
    ${REF_GL_SRCS}
    win32/glw_imp.c
    win32/qgl_win.c
    win32/q_shwin.c
    game/q_shared.c
    ref_gl/ref_gl.def
)
target_include_directories(ref_gl PRIVATE ${CMAKE_SOURCE_DIR})
target_link_libraries(ref_gl PRIVATE opengl32 gdi32 user32 winmm)
