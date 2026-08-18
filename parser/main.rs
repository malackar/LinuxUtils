use std::collections::HashMap;
use std::fs;

fn main() {
    // путь к файлу логов
    let log_path = "/var/log/auth.log";

    // Читаем файл

    let content = fs::read_to_string(log_path).expect(
        "Ошибка: не удалось прочитать /var/log/auth.log. Запустите от root или проверьте путь.",
    );

    // HashMap для подсчёта попыток с каждого IP
    let mut failed_attempts: HashMap<String, u32> = HashMap::new();

    //Обрабатываем каждую строку
    for line in content.lines() {
        // ищем строкис "failed password"
        if line.contains("Failed password") {
            // Извлекаем ip адрес (после слова "from")
            if let Some(ip) = extract_ip(line) {
                // увеличиваем счётчик для этого ip
                *failed_attempts.entry(ip).or_insert(0) += 1;
            }
        }
    }

    // Сортируем по колличеству попыток (от большего к меньшему)
    let mut sorted_attempts: Vec<(&String, &u32)> = failed_attempts.iter().collect();
    sorted_attempts.sort_by(|a, b| b.1.cmp(a.1));

    // Выводим топ-5
    println!("Топ-5 IP с наибольшим колличеством неудачных попыток входа:\n");
    for (ip, count) in sorted_attempts.iter().take(5) {
        println!(" IP: {:<15} | Попыток: {}", ip, count);
    }

    println!(
        "\n всего уникальных IP с неудачными попытками: {}",
        failed_attempts.len()
    );
}

// функция для извлечения IP адреса из строки
fn extract_ip(line: &str) -> Option<String> {
    // Ищем подстроку после from
    if let Some(from_pos) = line.find("from ") {
        let after_from = &line[&from_pos + 5..];
        // ip обычно идёт до следующего пробела или "port"
        let ip: String = after_from
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_string();
        // Проверяем, что это похоже на ip
        if ip.contains('.') {
            return Some(ip);
        }
    }
    None
}
