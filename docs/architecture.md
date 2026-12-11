# Архітектура агента

## Призначення

Агент допомагає створити мінімальний проєкт Hello World на Rust,
налаштувати складання і тестування та підготувати GitHub Actions.

## Skills

1. `project-scaffold` — створення структури проєкту та Hello World.
2. `build-and-test` — налаштування Cargo і тесту.
3. `github-actions` — налаштування CI для Windows, Linux і macOS.

## Commands

- `git-init` — перевірка Git-репозиторію та `.gitignore`.
- `create-project` — створення початкового Rust-проєкту.
- `create-build` — підготовка складання й тесту.
- `create-actions` — створення GitHub Actions workflow.
- `check` — перевірка файлів, складання та тестів.
- `lab1-init` — послідовний запуск команд для всього сценарію.

## Порядок роботи

`lab1-init` запускає `git-init`, `create-project`, `create-build`,
`create-actions`, а потім `check`.

Якщо будь-який крок завершується помилкою, агент зупиняється,
повідомляє, на якому кроці виникла проблема, і не заявляє про успіх.

## Перевірка результату

Агент має перевірити структуру проєкту, виконати `cargo test`
і впевнитися, що workflow містить Windows, Linux і macOS.