# Changelog

Все значимые изменения проекта документируются здесь.
Формат основан на Keep a Changelog, версии — на Semantic Versioning.

## [0.2.0] - 2026-12-18

### Added

- Поля `Host`, `Kernel`, `GPU` и `Display`; GPU и разрешение берутся выборочно
  из `system_profiler SPDisplaysDataType`.
- Подсказка внизу обычного вывода про `--help` и `--demo`.
- Цветное оформление панели в стиле Neofetch: цветные шапка `user@host`,
  логотип, подписи и ряд цветных блоков палитры.

### Changed

- В обычном режиме убраны спиннер `Probing system` и прогресс-бар `Building panel`;
  заголовок `==> Collecting system information` сохранён.

## [0.1.0] - 2026-12-18

### Added

- CLI `wort_fetch`: системные метрики macOS через библиотеку `wort` 0.2.0.
- Флаг `--demo`: палитра, emoji-статусы, `🍺`-сводка, brew-подобные строки
  загрузки, спиннер, прогресс-бар и меню выхода `Exit` / `Run demo again`.
- Флаг `--no-emoji` и переменная `WORT_NO_EMOJI`.
