# wort_fetch

Демонстрационное CLI для macOS: собирает системные метрики и показывает их в стиле
Neofetch, используя компоненты библиотеки `wort`.

## Возможности

- Чип (Apple Silicon или Intel), версия macOS, память, аптайм и оболочка.
- Две колонки: ASCII-логотип Apple и поля с жирными подписями.
- Этапы `==>` и предупреждения `Warning:` через `wort`.
- Спиннер сбора данных и прогресс-бар построения панели (только в TTY).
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
Пункт `Run demo again` повторяет демо. В pipe меню печатается статично со
стрелкой `>`, и демо завершается без ожидания.

Пример реального вывода без цвета (имя пользователя и хоста заменены):

```text
==> Collecting system information
                    'c.           user@Mac
                 ,xNMM.           -----------------------
               .OMMMMo            Chip: Apple M5
               lMM"               OS: macOS 26.7.3 Tahoe
     .;loddo:.  .olloddol;.       Memory: 17.4 GiB / 24.0 GiB
   cKMMMMMMMMMMNWMMMMMMMMMM0:     Uptime: 8h 49m
 .KMMMMMMMMMMMMMMMMMMMMMMMWd.     Shell: /bin/zsh
 XMMMMMMMMMMMMMMMMMMMMMMMX.
;MMMMMMMMMMMMMMMMMMMMMMMM:
:MMMMMMMMMMMMMMMMMMMMMMMM:
.MMMMMMMMMMMMMMMMMMMMMMMMX.
 kMMMMMMMMMMMMMMMMMMMMMMMMWd.
 'XMMMMMMMMMMMMMMMMMMMMMMMMMMk
  'XMMMMMMMMMMMMMMMMMMMMMMMMMMK.
    kMMMMMMMMMMMMMMMMMMMMMMd
     ;KMMMMMMMWXXWMMMMMMMk.
       "cooc*"    "*coo'
```

В TTY с цветом `==>` синий, заголовок и подписи полей жирные.

## Архитектура

- `src/main.rs` — разбор аргументов `clap`, проверка платформы, демо-режим
  `--demo` с меню выхода, сбор метрик через `sysinfo`, форматирование байт
  и аптайма, отрисовка панели и использование `wort::Output`.
- `tests/cli.rs` — интеграционные тесты запуска бинарника: plain-вывод при
  перенаправлении, `--no-color`, `NO_COLOR`, `--no-emoji`, `WORT_NO_EMOJI`,
  демо и статичное меню в pipe, предупреждение без `SHELL`.

Поток выполнения:

1. `Cli::parse()` читает `--no-color`, `--no-emoji` и `--demo`.
2. `Output::detect()` определяет TTY, `NO_COLOR`, `WORT_NO_EMOJI`; флаги
   вызывают `no_color()`/`no_emoji()`.
3. Проверка ОС: вне macOS — `out.error(...)` и выход с кодом 1.
4. При `--demo` выполняется цикл: витрина возможностей `wort`, затем меню
   `Exit` / `Run demo again`; выбор `Run demo again` повторяет демо.
5. `out.heading(...)` и спиннер вокруг `collect_metrics()`.
6. При отсутствии `SHELL` печатается `out.warning(...)`.
7. Прогресс-бар на 5 шагов и вывод панели с жирными подписями `out.bold(...)`.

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

Текущая версия — `0.1.0` (`VERSION`, `CHANGELOG.md`, тег `v0.1.0`).
Проект следует Semantic Versioning.

## Лицензия

MIT, см. `LICENSE`.
