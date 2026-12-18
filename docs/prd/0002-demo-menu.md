# PRD: расширенное демо и меню выхода (`wort_fetch`)

**Goal** — перевести `wort_fetch` на `wort` 0.2.0 из GitHub, добавить `--no-emoji` и расширить `--demo` brew-подобным сценарием с меню выхода.

**Non-goals** — изменение обычного вывода метрик (кроме нового флага), локализация CLI.

**User story** — Как пользователь, я хочу за один запуск `--demo` увидеть все возможности `wort` и выйти из демо через меню.

**Решения**

- Зависимость `wort = { git = "https://github.com/teterkin/wort.git", rev = "<новый коммит>" }`.
- Флаг `--no-emoji` (приоритет выше `WORT_NO_EMOJI`) и `--no-color` независимо.
- `--demo`: этап, жирный текст, витрина цветов, статусы с emoji (`✔︎`, `↑`, `⚠`, `✘`, `⊘`), `🍺`-сводка, brew-подобные строки загрузки с прогресс-баром, спиннер, `Warning:`, `Error:`, `Caveats`.
- В конце — меню `Exit` / `Run demo again`: в TTY интерактивное (↑/↓/Enter/Esc/q), выбор `Run demo again` повторяет демо; в не-TTY печатается статично и демо завершается без ожидания.

**Acceptance criteria**

1. `Cargo.toml`/`Cargo.lock` указывают на git-зависимость `wort` с точным новым `rev`, без `path`.
2. `clap` разбирает `--no-emoji`, `--no-color`, `--demo`, `--help`, `--version`; помощь без ANSI.
3. `--demo` печатает все перечисленные возможности; piped-вывод без ANSI, содержит emoji по умолчанию и меню `>` `Exit`/`Run demo again`, завершается без зависания.
4. `--demo --no-emoji` не содержит emoji, но содержит текстовые метки; `--no-color` убирает ANSI.
5. В TTY демо заканчивается интерактивным меню; `Run demo again` повторяет вывод, `Exit`/Enter/Esc/q завершают с кодом 0.
6. `cargo test`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo doc --no-deps` проходят.
7. README, AGENTS.md, TODO.md обновлены; `wort_fetch` не коммитится до отдельной отмашки.

**Open questions** — нет (подтверждено).

**Sources and assumptions** — PRD `wort` 0.2.0, текущий `wort_fetch/src/main.rs` и `tests/cli.rs`.

**Risks** — интерактивное меню не тестируется автоматически (проверка в TTY вручную); повтор демо удлиняет время; в не-TTY нельзя блокироваться.
