Отлично! Создадим новый проект для парсера логов.

### Шаг 1: Создайте новый проект

В терминале на вашей VM:
```bash
cd ~/project/rust
cargo new log_parser
cd log_parser
```

### Шаг 2: Откройте файл для редактирования

```bash
vim src/main.rs
```

Нажмите `i` и вставьте этот код:

```rust
use std::fs;
use std::collections::HashMap;

fn main() {
    // Путь к файлу логов
    let log_path = "/var/log/auth.log";
    
    // Читаем файл
    let content = fs::read_to_string(log_path)
        .expect("Ошибка: не удалось прочитать /var/log/auth.log. Запустите от root или проверьте путь.");

    // HashMap для подсчета попыток с каждого IP
    let mut failed_attempts: HashMap<String, u32> = HashMap::new();

    // Обрабатываем каждую строку
    for line in content.lines() {
        // Ищем строки с "Failed password"
        if line.contains("Failed password") {
            // Извлекаем IP-адрес (обычно после слова "from")
            if let Some(ip) = extract_ip(line) {
                // Увеличиваем счетчик для этого IP
                *failed_attempts.entry(ip).or_insert(0) += 1;
            }
        }
    }

    // Сортируем по количеству попыток (от большего к меньшему)
    let mut sorted_attempts: Vec<(&String, &u32)> = failed_attempts.iter().collect();
    sorted_attempts.sort_by(|a, b| b.1.cmp(a.1));

    // Выводим топ-5
    println!(" Топ-5 IP с наибольшим количеством неудачных попыток входа:\n");
    for (ip, count) in sorted_attempts.iter().take(5) {
        println!("  IP: {:<15} | Попыток: {}", ip, count);
    }
    
    println!("\n📊 Всего уникальных IP с неудачными попытками: {}", failed_attempts.len());
}

// Функция для извлечения IP-адреса из строки
fn extract_ip(line: &str) -> Option<String> {
    // Ищем подстроку после "from "
    if let Some(from_pos) = line.find("from ") {
        let after_from = &line[from_pos + 5..];
        // IP обычно идет до следующего пробела или "port"
        let ip: String = after_from
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_string();
        
        // Проверяем, что это похоже на IP (содержит точки)
        if ip.contains('.') {
            return Some(ip);
        }
    }
    None
}
```

### Шаг 3: Запустите программу

Сохраните файл (`Esc` → `:wq`) и запустите:
```bash
cargo run
```

### Что делает программа:

1. **Читает `/var/log/auth.log`** — файл с логами аутентификации
2. **Ищет строки с "Failed password"** — неудачные попытки входа
3. **Извлекает IP-адреса** — парсит строку после слова "from"
4. **Считает статистику** — использует HashMap для подсчета попыток с каждого IP
5. **Сортирует и выводит топ-5** — показывает самые подозрительные IP

### Ожидаемый вывод:
```
🔒 Топ-5 IP с наибольшим количеством неудачных попыток входа:

  IP: 192.168.1.100   | Попыток: 45
  IP: 10.0.0.50       | Попыток: 23
  IP: 172.16.0.15     | Попыток: 12
  IP: 203.0.113.5     | Попыток: 8
  IP: 198.51.100.20   | Попыток: 5

📊 Всего уникальных IP с неудачными попытками: 127
```

### Новые концепции Rust, которые вы изучите:

- **HashMap** — хеш-таблица для подсчета (как словарь в Python)
- **`.entry().or_insert()`** — идиоматичный способ работы с HashMap
- **Функции** — вынесли извлечение IP в отдельную функцию
- **Option<String>** — возврат "возможно ничего" (если IP не найден)
- **`.iter().take(5)`** — взять первые 5 элементов

Попробуйте запустить! Если будут ошибки — скидывайте скрин, разберем. 