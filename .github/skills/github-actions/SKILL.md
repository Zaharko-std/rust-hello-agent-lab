---
name: github-actions
description: Налаштовує GitHub Actions для збірки та тестування Rust-проєкту на Windows, Linux і macOS.
---

# Призначення

Налаштувати автоматичну перевірку Cargo-проєкту через GitHub Actions:

- запускати CI для `push` і `pull_request` у гілках `develop` та `master`;
- перевіряти проєкт на Windows, Linux і macOS;
- встановлювати стабільний Rust toolchain;
- доручати workflow запуск CI-скрипту, а скрипту — збірку та тестування.

Цей skill налаштовує лише CI-конфігурацію GitHub Actions. Він не створює Rust-код і не змінює налаштування Cargo-проєкту.

# Коли застосовувати

Застосовуйте skill, коли:

- Rust-проєкт уже містить `Cargo.toml`;
- потрібно налаштувати GitHub Actions;
- CI має перевіряти Windows, Linux і macOS;
- інструкцію викликає команда агента `create-actions`.

Не застосовуйте skill для зміни `Cargo.toml`, вихідного коду, Git-конфігурації або тестів.

# Входи

- Корінь репозиторію: поточний каталог робочого простору.
- Наявність Cargo-проєкту.
- Поточний стан каталогів `.github/workflows/` і `.github/scripts/`.
- Наявні workflow-файли та CI-скрипти.
- Погодження користувача, якщо необхідно змінити наявні файли.

# Кроки

1. Перевірте, що в корені репозиторію існує `Cargo.toml`.
2. Перевірте наявність `.github/workflows/ci.yml` і `.github/scripts/ci.sh`.
3. Не перезаписуйте наявний workflow або скрипт без пояснення та погодження користувача.
4. Створіть або оновіть `.github/workflows/ci.yml`. Налаштуйте тригери для гілок `develop` та `master`:

   - `push`;
   - `pull_request`.

5. Додайте матрицю операційних систем:
   - `windows-latest`;
   - `ubuntu-latest`;
   - `macos-latest`.
6. У кожному завданні встановіть стабільний Rust через `dtolnay/rust-toolchain@stable`.
7. Налаштуйте workflow так, щоб після checkout і встановлення Rust він запускав `.github/scripts/ci.sh` через Bash на кожній операційній системі. Workflow не повинен запускати `cargo build` або `cargo test` безпосередньо.
8. Створіть `.github/scripts/ci.sh`. Скрипт має виконувати з кореня репозиторію:

```sh
cargo build --verbose
cargo test --verbose
```

   Використайте Bash і зупиняйте скрипт при першій помилці, щоб невдала збірка або тест завершували CI з помилкою.
9. Переконайтеся, що workflow мінімальний і не містить секретів або ключів.
10. Перевірте workflow, скрипт і їхню взаємодію. Після змін покажіть користувачу список створених або змінених файлів.

# Очікувані файли

Під час налаштування CI очікуються:

```text
.github/
├── scripts/
│   └── ci.sh
└── workflows/
    └── ci.yml
```

Workflow відповідає за тригери, матрицю ОС, checkout, встановлення Rust і виклик скрипту. Скрипт відповідає за `cargo build --verbose` і `cargo test --verbose`.

Не створюйте та не змінюйте Rust-файли, `Cargo.toml`, `.gitignore` чи документацію в межах цього skill.

# Перевірки

Перед завершенням перевірте:

- `.github/workflows/ci.yml` і `.github/scripts/ci.sh` існують;
- тригери `push` і `pull_request` обмежені гілками `develop` та `master`;
- матриця містить Windows, Linux і macOS;
- workflow використовує `dtolnay/rust-toolchain@stable`;
- workflow викликає `.github/scripts/ci.sh` через Bash на кожній ОС;
- workflow не запускає Cargo build або test напряму;
- скрипт виконує `cargo build --verbose` і `cargo test --verbose` та завершується з помилкою при невдалому кроці;
- YAML має коректну структуру та відступи;
- у workflow немає паролів, токенів або приватних ключів;
- наявні workflow і скрипт не перезаписані без погодження.

Повну перевірку виконання workflow GitHub Actions можна визначити лише після надсилання змін до віддаленого репозиторію.

# Типові помилки

- Відсутність каталогу `.github/workflows/` або `.github/scripts/`.
- Неправильні гілки або відсутній один із тригерів.
- Використання лише однієї операційної системи.
- Неправильні відступи або структура YAML.
- Використання нестабільного або невизначеного Rust toolchain.
- Розміщення Cargo-команд безпосередньо у workflow замість CI-скрипту.
- Скрипт не зупиняється після помилки збірки або тестів.
- Додавання секретів або облікових даних у workflow.
- Перезапис наявного workflow або скрипту без пояснення та погодження.
- Заявлення про успіх до перевірки workflow і скрипту.

# Приклад

Приклад виклику:

```text
create-actions
```

Очікувана поведінка:

1. Перевірити наявність Cargo-проєкту, workflow та CI-скрипту.
2. Створити `.github/workflows/ci.yml` і `.github/scripts/ci.sh`, якщо їх ще немає.
3. Створити workflow з такими тригерами, матрицею і викликом скрипту:

```yaml
name: CI

on:
  push:
    branches: [develop, master]
  pull_request:
    branches: [develop, master]

jobs:
  test:
    name: Test on ${{ matrix.os }}
    runs-on: ${{ matrix.os }}
    strategy:
      matrix:
        os:
          - windows-latest
          - ubuntu-latest
          - macos-latest
    steps:
      - uses: actions/checkout@v7.0.1
      - uses: dtolnay/rust-toolchain@stable
      - name: Run CI script
        shell: bash
        run: bash .github/scripts/ci.sh
```

4. Створити CI-скрипт, який виконує збірку і тести:

```sh
#!/usr/bin/env bash
set -euo pipefail

cargo build --verbose
cargo test --verbose
```

5. Перевірити YAML, гілки-тригери, матрицю ОС, встановлення стабільного Rust і виклик скрипту з workflow.
6. Переконатися, що build і test команди є у скрипті та не дублюються у workflow.
7. Повідомити користувачу створені або змінені файли.
8. Зупинитися і описати помилку, якщо одну з перевірок неможливо виконати.
