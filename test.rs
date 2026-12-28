fn main() {
    // уровень коррекции - Q
    // версия - 5
    
    let s = String::from("Hello world");

    let mut bit_sequence = String::new();
    let encoding_method_info = "0100";
    let len_of_message = s.as_bytes().len();
    let amount_of_data = format!("{len_of_message:08b}");

    println!("Исходная строка: {}", s);
    println!("Метод кодирования: {}", encoding_method_info);
    println!("Длина исходной строки: {}", len_of_message);
    println!("Количество данных в двоичном виде: {}", amount_of_data);

    // Сообщение
    let bytes = s.as_bytes();

    for byte in bytes {
        print!("{:08b} ", byte);
    }

    // Создание последовательности бит
    bit_sequence.push_str(&encoding_method_info);
    bit_sequence.push_str(&amount_of_data);
    for byte in bytes {
        bit_sequence.push_str(&format!("{byte:08b}"))
    }

    println!("\n{}", bit_sequence);

    if bit_sequence.chars().count() % 8 != 0 {
        let repeat_times = bit_sequence.chars().count() % 8;
        println!("{}", repeat_times);
        let repeated: String = "0".repeat(repeat_times);
        bit_sequence.push_str(&repeated)
    }
    println!("\nПосле добавления нулей: {}", bit_sequence);
}
