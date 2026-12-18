# PRD: нарядная панель `wort_fetch` в духе Neofetch

**Goal** — убрать спиннер и прогресс-бар из обычного вывода, оформить панель
как Neofetch и добавить поля `Host`, `Kernel`, `GPU`, `Display`.

**Non-goals** — полный клон Neofetch, все данные `system_profiler`, изменение
`--demo`, изменение библиотеки `wort`, локализация CLI.

**Решения**

- Заголовок `==> Collecting system information` остаётся; спиннер
  `Probing system` и прогресс-бар `Building panel` из обычного режима удалены.
- Шапка `user@host`: `user` magenta, `@` без цвета, `host` cyan; разделитель
  из дефисов по длине шапки.
- Подписи полей cyan, значения — цвет терминала по умолчанию; логотип green;
  слитный ряд цветных блоков `██` (без пробелов) из 7 цветов `wort` внизу
  столбца метрик только в цветном режиме.
- Поля в порядке Neofetch: `OS, Host, Kernel, Uptime, Shell, Chip, GPU, Display, Memory`.
  На Apple Silicon память помечается `(Unified)`, на Intel — без пометки.
- Источники: `Host` — `sysctl -n hw.model` (fallback hostname), `Kernel` —
  `sysinfo::System::kernel_version`, `GPU`/`Display` — выборочный парсер
  `system_profiler SPDisplaysDataType` (`Chipset Model`, `Total Number of Cores`,
  `UI Looks like`, fallback `Resolution`), иначе `Unknown`.
- Внизу обычного вывода — подсказка `Tip: wort_fetch --help — list options,
  wort_fetch --demo — see wort library capabilities`; в `--demo` не выводится.
- `--demo` не изменяется; `--help` перечисляет все флаги.

**Acceptance criteria**

1. В обычном TTY-запуске нет `Probing system` и `Building panel`; заголовок этапа есть.
2. Панель содержит поля `OS, Host, Kernel, Uptime, Shell, Chip, GPU, Display, Memory`
   в этом порядке; GPU и Display разобраны из образца `system_profiler`.
3. Парсер покрыт unit-тестами, при пустом вводе — `Unknown`.
4. В цвете шапка, подписи, логотип и палитра окрашены; в `--no-color`/`NO_COLOR`/pipe
   ANSI нет, палитра-блоки не печатаются.
5. Подсказка с `--help`/`--demo` есть в обычном выводе, без ANSI в plain, и
   отсутствует в `--demo`.
6. `--demo` и его тесты не сломаны; `--help` без ANSI и перечисляет флаги.
7. README, AGENTS.md, CHANGELOG.md обновлены; версия 0.2.0.
8. `cargo test`, `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`,
   `cargo doc --no-deps` проходят; commit/push/тег `v0.2.0`/релиз — после аппрува.

**Open questions** — нет (подтверждено).

**Sources and assumptions** — `wort_fetch/src/main.rs`, README, вывод
`system_profiler SPDisplaysDataType`, `sysctl -n hw.model` (`Mac17,3`),
`sysctl -n kern.osrelease` (`25.6.0`), `sysinfo 0.40.5`.

**Risks** — `system_profiler` медленный/отсутствующий (fallback `Unknown`);
разные форматы на Intel/Apple Silicon; цвета проверяются вручную в PTY.
