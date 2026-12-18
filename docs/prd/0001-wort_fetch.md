# PRD: приложение `wort_fetch`

**Goal** — отдельно собираемое CLI-приложение `wort_fetch`, собирающее метрики macOS в стиле Neofetch и визуализирующее их компонентами `wort`.

**Non-goals** — кроссплатформенный сбор метрик; полный клон neofetch; локализация вывода CLI; публикация.

**User story** — Как пользователь macOS, я хочу одной командой увидеть чип, версию ОС, память, аптайм и оболочку, оформленные в эстетике `wort`.

**Acceptance criteria**

1. Каталог, репозиторий, crate и бинарник называются `wort_fetch`; remote `git@github.com:teterkin/wort_fetch.git`; ветка `main`. На время разработки зависимость `wort = { path = "../wort" }`; перед сдачей — git-зависимость с точным `rev` после отдельного разрешения на commit+push `wort`.
2. `clap` разбирает `--no-color`, `--help`, `--version`; цветовой режим передаётся в `wort`; помощь не содержит ANSI.
3. Вывод — две колонки (ASCII-логотип Apple + поля) плюс этапы/спиннер/прогресс-бар из `wort`; метрики: чип, версия macOS, память, аптайм, оболочка; при недоступном `$SHELL` — `Warning:`.
4. Метрики собираются через `sysinfo`; форматирование байт и длительности покрыто unit-тестами на подготовленных значениях; значения на macOS сверяются с `sysctl`, `sw_vers`, `$SHELL`.
5. Вне macOS выводится понятный `Error:` и возвращается ненулевой код; сообщение покрыто unit-тестом.
6. Не-TTY и `--no-color` дают вывод без ANSI (проверка `| cat -v`); приоритет `--no-color` > `NO_COLOR` > TTY.
7. `cargo test`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo doc --no-deps` проходят.
8. Русский README с реальным выводом; точные версии зависимостей; `Cargo.lock`; `rust-version`/`rust-toolchain.toml` = 1.100.1; `VERSION` 0.1.0, `LICENSE` (MIT), `CHANGELOG.md`, `TODO.md`, `AGENTS.md`, `docs/prd/`.

**Open questions** — URL для финальной git-зависимости (`git@github.com:teterkin/wort.git` по умолчанию).

**Sources and assumptions** — PRD библиотеки `wort`; глобальные правила `~/.config/opencode/AGENTS.md`; `rustc`/`cargo` 1.100.1. Репозитории `teterkin/wort` и `teterkin/wort_fetch` публичные, метаданные пустые (проверено `gh repo view`).

**Risks** — `sysinfo` может неточно отдавать имя чипа Apple Silicon (fallback через `sysctl`); прогресс-бар на быстром сборе метрик демонстрационный; не-macOS ветка не исполняется локально; path-зависимость не переносима до финального переключения на git `rev`.
