use std::fs;

fn main() {
    // часть 1: Время работы системы 
    let content = fs::read_to_string("/proc/uptime")
         .expect("Ошибка: не удалось прочитать /proc/uptime");

     
    let uptime_seconds: f64 = content
         .split_whitespace()
         .next()
         .expect("Файл пустой!")
         .parse()
         .expect("Не удалось преобразовать строку в число");

    let total_seconds = uptime_seconds as u64;
    let days = total_seconds / 86400;
    let hours = (total_seconds % 86400) / 3600;
    let minutes = (total_seconds % 3600) / 60;
    
    // 2: Свободная память
    let meminfo = fs::read_to_string("/proc/meminfo")
        .expect("Ошибка: не удалось прочитать /proc/meminfo");
    
    // Ищем строку "MemeFree" и извлекаем значение (в kB)
    let mem_free_kb: u64 = meminfo
        .lines()
        .find(|line| line.starts_with("MemFree:"))
        .expect("Не найдена строка MemFree в /proc/meminfo")
        .split_whitespace()
        .nth(1) // Второе поле это значение в kB
        .expect("Не удалось извлечь значение MemFree")
        .parse()
        .expect("Не удалось преобразовать MemFree в число");

    // Конвертируем kB в MB (делим на 1024)
    let mem_free_mb = mem_free_kb / 1024;


    //  Выводим результат
    println!("Система работает: {} дн., {} ч., {} мин.", days, hours, minutes);
    println!("Свободно памяти: {} MB ({} kB)", mem_free_mb, mem_free_kb);

}



