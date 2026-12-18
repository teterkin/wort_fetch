# wort_fetch

Демонстрационное CLI для macOS: собирает системные метрики и показывает их в стиле
Neofetch, используя компоненты библиотеки `wort`.

## Возможности

- Поля: `OS`, `Host`, `Kernel`, `Uptime`, `Shell`, `Chip`, `GPU`, `Display`, `Memory`.
- Две колонки в духе Neofetch: цветной ASCII-логотип Apple, цветная шапка
  `user@host`, цветные подписи и слитный ряд блоков палитры под метриками.
- Спиннер и прогресс-бар убраны из обычного вывода: сразу после этапа
  `==> Collecting system information` печатается панель.
- Подсказка внизу: `Tip: wort_fetch --help — list options, wort_fetch --demo — see wort library capabilities`.
- Автоматическая деградация в plain-text: не-TTY, `NO_COLOR`, `--no-color`.
- Отключение emoji: `--no-emoji` и `WORT_NO_EMOJI` с текстовыми метками.
- Флаги `--no-color`, `--no-emoji`, `--demo`, `--help`, `--version` через `clap`.
- `--demo` показывает все возможности библиотеки `wort` 0.2.0: палитру из 7 цветов,
  emoji-статусы `✔︎ ↑ ⚠ ✘ ⊘`, сводку `🍺`, brew-подобные строки загрузки,
  спиннер, прогресс-бар, `Warning:`, `Error:` и интерактивное меню выхода
  (`Exit` / `Run demo again`).

## Требования

- macOS (на других ОС выводится `Error:` и код возврата 1).
- Rust 1.100.1 (зафиксирован в `rust-toolchain.toml`).
- Доступ к GitHub для загрузки `wort` (git-зависимость с точным `rev`, соседний
  репозиторий не нужен).

## Сборка и установка

```sh
cargo build --release
cargo install --path .
```

## Использование

```sh
wort_fetch
wort_fetch --no-color
wort_fetch --no-emoji
NO_COLOR=1 wort_fetch
WORT_NO_EMOJI=1 wort_fetch
wort_fetch --demo
wort_fetch --demo --no-color
wort_fetch --demo --no-emoji
wort_fetch --help
wort_fetch --version
```

Демо-режим (`--demo`) без цвета (фрагмент, при перенаправлении emoji остаются,
а спиннер и прогресс-бар скрыты):

```text
==> Bold text display
Bold text
==> Palette display
  red
  green
  ...
  default
==> Statuses display
  ✔︎ Success status
  ↑ Upgradable status
  ⚠ Warning status
  ✘ Error status
  ⊘ Unavailable status
==> Downloading bottle manifests
✔︎ Bottle Manifest wort-demo (0.1.0) Verified     16.5KB/ 16.5KB
==> Fetching downloads for: wort-demo
✔︎ Bottle wort-demo (0.1.0) Downloaded  156.0KB/156.0KB
==> Pouring wort-demo--0.1.0.arm64_tahoe.bottle.tar.gz
🍺  /opt/homebrew/Cellar/wort-demo/0.1.0: 13 files, 406.6KB
==> Spinner display
✔︎ Spinner finished
==> Caveats
Warning: This is a warning
Error: This is an error
Done
==> Menu display
> Exit
  Run demo again
```

В TTY каждый компонент отделён заголовком `==> … display` и паузой 2 секунды;
прогресс-бар «Downloading bottle» идёт 5 секунд (5 шагов по 1 с), спиннер
крутится 3 секунды и завершается строкой `✔︎ Spinner finished`.
В pipe задержек нет, строки печатаются сразу. Меню интерактивное: `↑`/`↓`
меняют пункт (выбранный инвертирован), `Enter` выбирает, `Esc`/`q` выходят.
Пункт `Run demo again` повторяет демо, перед повтором печатается `---`.
В pipe меню печатается статично со стрелкой `>`, и демо завершается без ожидания.

Пример реального вывода без цвета (имя пользователя и хоста заменены):

```text
==> Collecting system information
                    'c.           user@Mac
                 ,xNMM.           ------------------------
               .OMMMMo            OS: macOS 26.7.3 Tahoe
               lMM"               Host: Mac17,3
     .;loddo:.  .olloddol;.       Kernel: 25.6.0
   cKMMMMMMMMMMNWMMMMMMMMMM0:     Uptime: 10h 58m
 .KMMMMMMMMMMMMMMMMMMMMMMMWd.     Shell: /bin/zsh
 XMMMMMMMMMMMMMMMMMMMMMMMX.       Chip: Apple M5
;MMMMMMMMMMMMMMMMMMMMMMMM:        GPU: Apple M5 (10 cores)
:MMMMMMMMMMMMMMMMMMMMMMMM:        Display: 2560 x 1440 @ 60.00Hz
.MMMMMMMMMMMMMMMMMMMMMMMMX.       Memory: 17.3 GiB / 24.0 GiB (Unified)
 kMMMMMMMMMMMMMMMMMMMMMMMMWd.
 'XMMMMMMMMMMMMMMMMMMMMMMMMMMk
  'XMMMMMMMMMMMMMMMMMMMMMMMMMMK.
    kMMMMMMMMMMMMMMMMMMMMMMd
     ;KMMMMMMMWXXWMMMMMMMk.
       "cooc*"    "*coo'

Tip: wort_fetch --help — list options, wort_fetch --demo — see wort library capabilities
```

В TTY с цветом шапка `user` magenta и `host` cyan, логотип green, подписи полей
cyan, значения — цвет терминала; под метриками печатается слитный ряд цветных
блоков палитры. Пометка `(Unified)` добавляется к памяти только на Apple Silicon.
Подписи и подсказка остаются читаемыми без цвета.

## Архитектура

- `src/main.rs` — разбор аргументов `clap`, проверка платформы, демо-режим
  `--demo` с меню выхода, сбор метрик через `sysinfo`, `sysctl -n hw.model`
  и выборочный парсер `system_profiler SPDisplaysDataType`, форматирование байт
  и аптайма, отрисовка цветной панели и подсказки через `wort::Output`.
- `tests/cli.rs` — интеграционные тесты запуска бинарника: plain-вывод и поля
  при перенаправлении, подсказка `--help`/`--demo`, `--no-color`, `NO_COLOR`,
  `--no-emoji`, `WORT_NO_EMOJI`, демо и статичное меню в pipe, предупреждение
  без `SHELL`.

Поток выполнения:

1. `Cli::parse()` читает `--no-color`, `--no-emoji` и `--demo`.
2. `Output::detect()` определяет TTY, `NO_COLOR`, `WORT_NO_EMOJI`; флаги
   вызывают `no_color()`/`no_emoji()`.
3. Проверка ОС: вне macOS — `out.error(...)` и выход с кодом 1.
4. При `--demo` выполняется цикл: витрина возможностей `wort`, затем меню
   `Exit` / `Run demo again`; выбор `Run demo again` повторяет демо.
5. Обычный режим: `out.heading("Collecting system information")`, сбор метрик
   без спиннера и прогресс-бара, предупреждение при отсутствии `SHELL`.
6. `render_panel` собирает поля `OS…Memory` и печатает панель; `render_hint`
   добавляет подсказку про `--help` и `--demo`.

## Проверка

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo doc --no-deps
cargo run --quiet | cat -v                    # без ANSI
NO_COLOR=1 cargo run --quiet | cat -v         # без ANSI
cargo run --quiet -- --no-color | cat -v      # без ANSI
cargo run --quiet -- --demo | cat -v          # без ANSI, emoji и меню
cargo run --quiet -- --demo --no-emoji | cat -v # метки вместо emoji
cargo tree --depth 1                          # wort из GitHub с точным rev
```

## Версии и релизы

Текущая версия — `0.2.0` (`VERSION`, `CHANGELOG.md`, тег `v0.2.0`).
Проект следует Semantic Versioning.

## Лицензия

MIT, см. `LICENSE`.
