# Trinity3D — форк движка Quake II

**Trinity3D** — это современный форк оригинального исходного кода **Quake II**
(id Software, GPL, версия 3.19 от 2001 года). Это не новая игра и не
переписанный с нуля движок: сохранена оригинальная архитектура
(`quake2` + загружаемые библиотеки `game`, `ref_soft`, `ref_gl`, CTF),
а код адаптирован для сборки на современных 64-битных Linux и Windows,
исправлены ошибки компиляции на актуальных компиляторах и закрыт ряд
дефектов безопасности и корректности.

> ⚠️ Игровые данные (pak0.pak и т.д.) в репозиторий **не входят** — они
> принадлежат id Software. Положите файл `pak0.pak` из своей копии
> Quake II в папку `baseq2/` рядом с исполняемым файлом.

## Что собирается

| Цель | Linux | Windows | Назначение |
|------|-------|---------|-----------|
| `quake2` | `quake2` | `quake2.exe` | исполняемый файл: клиент + сервер |
| `game` | `baseq2/gamex86_64.so` | `baseq2/gamex64.dll` | одиночная игра / deathmatch |
| `ctfgame` | `baseq2/ctf/gamex86_64.so` | `baseq2/ctf/gamex64.dll` | Capture the Flag |
| `ref_soft` | `ref_soft.so` | `ref_soft.dll` | программный рендерер |
| `ref_gl` | `ref_gl.so` | `ref_gl.dll` | OpenGL-рендерер |

## Сборка

Требуется CMake ≥ 3.16 и компилятор C99 (GCC/Clang/MSVC).

### Linux

```bash
# Зависимости (Ubuntu/Debian): заголовки X11 и OpenGL
sudo apt-get install libx11-dev libxext-dev libgl1-mesa-dev libglu1-mesa-dev

cmake -S . -B build -DCMAKE_BUILD_TYPE=Release
cmake --build build --parallel
```

Результат — в папке `build/`: исполняемый файл `quake2`, библиотеки
рендереров и готовая папка `baseq2/` с game-библиотеками.

Только dedicated-сервер (без оконного клиента, например для headless-хостинга):

```bash
cmake -S . -B build -DCMAKE_BUILD_TYPE=Release -DTRINITY_DEDICATED=ON
cmake --build build --parallel
./build/quake2 +set dedicated 1
```

Если заголовки X11 не установлены, CMake автоматически соберёт
dedicated-вариант исполняемого файла.

### Windows (Visual Studio 2022)

```powershell
cmake -S . -B build -A x64
cmake --build build --config Release --parallel
```

Результат — в `build\Release\`: `quake2.exe`, `ref_soft.dll`,
`ref_gl.dll`, папка `baseq2\` с `gamex64.dll` (и CTF).

### GitHub Actions

Файл `.github/workflows/build.yml` собирает проект на каждый push и
pull request:

- **Linux x86_64** (ubuntu-24.04): полная сборка с X11/GLX клиентом,
  smoke-тест dedicated-режима, артефакт `Trinity3D-linux-x86_64`.
- **Windows x86_64** (windows-2022, MSVC): сборка всех целей,
  smoke-тест, артефакт `Trinity3D-windows-x86_64`.
- При пуше тега `v*` создаётся GitHub Release с zip-архивами обеих платформ.

## Запуск

```bash
#после копирования baseq2/pak0.pak из вашей копии Quake II:
./quake2
```

## Что исправлено и оптимизировано относительно оригинала 2001 года

### Сборка на современных платформах

- Windows-исполняемый файл собирается как GUI-приложение с точкой
  входа `WinMain` (`win32/sys_win.c`), с линковкой `dsound`/`winmm`;
  рендерерам добавлен `winmm` для `timeGetTime` в `q_shwin.c`.

### Сборка на современных платформах

- Добавлена единая CMake-система сборки для Linux и Windows
  (в оригинале — разрозненные Makefile 1997 года и проекты Visual C++ 6.0).
- Поддержка архитектуры **x86_64**: загрузчик game-библиотеки в
  `linux/sys_linux.c` падал с `#error Unknown arch`, а в `win32/sys_win.c`
  на x64 вообще не определялась переменная `gamename` — теперь
  корректно грузятся `gamex86_64.so` / `gamex64.dll` (и aarch64-вариант для ARM Linux).
- Ручной ассемблер 1990-х (`*.s`, `*.asm`, `x86.c` asm-блоки) заменён
  переносимым C-кодом (`C_ONLY`): собирается на 64-битных системах и
  современных компиляторах без потери функциональности.
- Написан новый Linux **X11/GLX GLimp** (`linux/glx_imp.c`): оригинальный
  Linux OpenGL-путь был намертво привязан к несуществующим ныне
  Glide/SVGA (Mesa 2.6 эпохи). Новый код повторяет структуру
  `win32/glw_imp.c` и ввод из `linux/rw_x11.c` (клавиатура, мышь).
- Исправлены dedicated-сборки: null-видеодрайвер `null/vid_null.c`
  требовал статически прилинкованный рендерер (неразрешимый символ
  `GetRefAPI` у dedicated-сервера), а `null/in_null.c` не создавал
  переменные `in_mouse`/`in_joystick`, которые нужны меню.

### Ошибки компиляции на актуальных компиляторах (GCC 12–14, MSVC 2022)

- Пропущенные `#include`: `<ctype.h>` в `client/keys.c` и
  `linux/q_shlinux.c`, `<arpa/inet.h>` в `linux/net_udp.c`,
  `<stddef.h>` в `server/sv_world.c`, `_GNU_SOURCE` для `mremap()`.
  Неявные объявления функций теперь — ошибка (-Werror), сборка чиста.
- Конфликт `static`/`extern`: определения `jacket_armor_index`,
  `combat_armor_index`, `body_armor_index` (`game/g_items.c`,
  `ctf/g_items.c`) и `is_quad` (`ctf/p_weapon.c`) противоречили
  extern-объявлениям в заголовках — современные компиляторы это ошибка.
- `return;` в функции, возвращающей `qboolean` (`linux/snd_linux.c`).
- В GPL-релизе отсутствует файл `ctf/g_turret.c`, на который ссылаются
  CTF-спавны `SP_turret_*`; CTF-библиотека теперь собирается с
  базовым `game/g_turret.c` (он чисто компилируется с CTF-заголовками).

### Дефекты безопасности и логические ошибки

- **Все 33 вызова `vsprintf` заменены на `vsnprintf`** с ограничением
  по размеру буфера — во всём собираемом коде (ядро, сервер, game,
  рендереры, платформенные слои Linux/Windows). Раньше любая строка
  длиннее буфера (1024/2048 байт) переполняла стек.
- `Com_sprintf()` теперь гарантирует NUL-терминацию строки назначения.
- Удалена мёртвая проверка переполнения в `Sys_Printf` (Linux), которая
  выполнялась *после* потенциального переполнения.
- `NET_CompareBaseAdr()` в `linux/net_udp.c` и `win32/net_wins.c` не
  возвращала значение для неизвестных типов адресов (неопределённое
  поведение) — добавлен завершающий `return false`.
- `NET_SendPacket()`: инициализирован `net_socket` (был возможен
  `sendto()` на мусорном дескрипторе).
- `linux/sys_linux.c`: `fflush(stdout)` перед `_exit()` — иначе при
  запуске с перенаправлением вывода терялся весь консольный вывод.
- Макрос `CPUSTRING` в `qcommon/qcommon.h` не имел ветки для x64 —
  Windows-сборка падала с `undeclared identifier`. Добавлены x64 и ARM.
- Плоская инициализация массивов вместо выхода за границу строки:
  `avelocities[0][i]` в `client/cl_fx.c` и `vecs[0][j]` при загрузке
  texinfo в `ref_gl/gl_model.c` / `ref_soft/r_model.c` — на `-O3`
  компилятор помечал это как UB и мог оптимизировать циклы неверно.
- Дополнены полные наборы исходников библиотек: `game/g_chase.c`
  (ChaseCam) в основную game-библиотеку; для CTF — базовые
  `g_turret.c`, `m_infantry.c`, `m_flash.c` (в GPL-релизе CTF-файлов
  туррели недостаёт, а на неё ссылаются спавны и код пехотинца);
  `game/q_shared.c` в Windows `ref_soft`. Все библиотеки теперь
  проходят проверку на неразрешённые символы (MSVC линкер строг).
- Безопасные сравнения указателей вместо кастов `(int)ptr` в
  сортировках (`client/cl_scrn.c`, offset-макрос в `server/sv_world.c`
  переведён на `ptrdiff_t`) — корректно на 64-битных платформах.

### Оптимизация

- Release-сборка: `-O3`, `-fomit-frame-pointer`, `-fno-math-errno`,
  опционально `-march=native` (`-DTRINITY_NATIVE=ON`) и LTO
  (`-DTRINITY_LTO=ON`).
- Намеренно **не** используется `-ffast-math`: движок проверяет NaN
  по битовой маске (`IS_NAN` в `q_shared.h`), и агрессивные
  оптимизации плавающей точки ломают эти проверки.
- Явно отключено `-fno-strict-aliasing`: код движка повсеместно
  работает с данными через указатели разных типов, и строгий
  алиасинг на современных оптимизаторах приводит к неверному коду.
- Отказ от ассемблерных вставок в пользу C даёт компилятору свободу
  оптимизировать горячие циклы рендереров под текущую архитектуру.

## Лицензия

Исходный код Quake II распространяется по лицензии GNU GPL v2 (см.
`readme.txt` и `gnu.txt`): вы можете свободно использовать, изменять
и распространять форк при условии сохранения GPL. Данные оригинальной
игры остаются собственностью id Software и в этот форк не входят.
