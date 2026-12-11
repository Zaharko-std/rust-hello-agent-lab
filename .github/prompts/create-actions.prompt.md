---
name: create-actions
description: Налаштовує кросплатформний GitHub Actions workflow за skill github-actions.
agent: Build Engineer
---

# Мета

Створити CI для Rust-проєкту на Windows, Linux і macOS.

# Передумови

- Працюй у корені відкритого Git-репозиторію.
- Переконайся, що є `Cargo.toml`.
- Дотримуйся інструкцій із #file:../skills/github-actions/SKILL.md.

# Дії

1. Переглянь наявні `.github/workflows/` і CI-скрипти; не перезаписуй їх мовчки.
2. Створи або доповни `.github/workflows/ci.yml` із тригерами `push` і `pull_request` для `develop` та `master`.
3. Додай одну matrix job для `windows-latest`, `ubuntu-latest` і `macos-latest`.
4. Налаштуй checkout і стабільний Rust toolchain.
5. Workflow має запускати відповідний CI-скрипт; не розміщуй `cargo build` або `cargo test` безпосередньо в YAML.
6. Створи відсутні CI-скрипти за інструкціями skill. Скрипт має виконувати `cargo build --verbose` і `cargo test --verbose`, зупиняючись на першій помилці. Якщо використовується Bash-скрипт на Windows, явно налаштуй Bash shell.
7. Перевір тригери, матрицю ОС, шляхи до скриптів і відсутність секретів.
8. Покажи створені або змінені файли й перевірки, які вдалося виконати.

# Помилки та повторний запуск

Якщо наявні файли конфліктують, YAML не проходить перевірку або скрипт недоступний для однієї з ОС, зупинися й поясни проблему. Повторний запуск не має дублювати job, тригери чи команди.
