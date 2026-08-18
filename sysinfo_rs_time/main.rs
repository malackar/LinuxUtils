use std::fs;

fn main() {
    // 1. Читаем файл /proc/uptime целиком в строку
    let content = fs::read_to_string("/proc/uptime")
        .expect("Ошибка: не удалось прочитать /proc/uptime. Вы точно на Linux?");

    // 2. Разбиваем строку по пробелам и берем первое значение (общее время в секундах)
    // В файле два числа: общее время и время простоя. Нам нужно первое.
    let uptime_seconds: f64 = content
        .split_whitespace()
        .next()
        .expect("Файл пустой!")
        .parse()
        .expect("Не удалось преобразовать строку в число");

    // 3. Переводим в целые секунды (отбрасываем дробную часть)
    let total_seconds = uptime_seconds as u64;

    // 4. Математика времени
    let days = total_seconds / 86400;
    let hours = (total_seconds % 86400) / 3600;
    let minutes = (total_seconds % 3600) / 60;

    // 5. Выводим результат
    println!("🐧 Система работает: {} дн., {} ч., {} мин.", days, hours, minutes);
}