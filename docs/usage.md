# Використання

## Запуск кастомного агента в VS Code

1. Відкрийте корінь репозиторію в VS Code.
2. Відкрийте Copilot Chat.
3. Виберіть агента `Build Engineer`.
4. Запустіть prompt `lab1-init`.
5. Агент послідовно виконає `git-init`, `create-project`, `create-build`, `create-actions` і `check`.

Prompt запускає повну підготовку та перевірку проєкту; при помилці виконання наступні кроки не запускаються.

## Локальна перевірка

Виконуйте команди з кореня репозиторію:

```sh
cargo run
cargo build --verbose
cargo test --verbose
```
