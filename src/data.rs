pub fn get_bytes() -> Vec<u32>{
    // уровень коррекции - Q
    // версия - 5
    // байтов коррекции - 18
    // генерирующий многочлен - 215, 234, 158, 94, 184, 97, 118, 170, 79, 187, 152, 148, 252, 179, 5, 98, 96, 153

    let generating_polynomial = [215, 234, 158, 94, 184, 97, 118, 170, 79, 187, 152, 148, 252, 179, 5, 98, 96, 153];
    let s = String::from("https://github.com/fndpc");

    let mut bit_sequence = String::new();
    let encoding_method_info = "0100";
    let len_of_message = s.as_bytes().len();
    let amount_of_data = format!("{len_of_message:08b}");
    let (table7, table8) = generate_galois_tables();

    //println!("Исходная строка: {}", s);
    //println!("Метод кодирования: {}", encoding_method_info);
    //println!("Длина исходной строки: {}", len_of_message);
    //println!("Количество данных в двоичном виде: {}", amount_of_data);

    // Сообщение
    let bytes = s.as_bytes();

    //for byte in bytes {
    //    print!("{:08b} ", byte);
    //}

    // Добавление служебных полей 
    bit_sequence.push_str(&encoding_method_info);
    bit_sequence.push_str(&amount_of_data);
    for byte in bytes {
        bit_sequence.push_str(&format!("{byte:08b}"))
    }
    //println!("\n{}", bit_sequence);

    //Заполнение
    while bit_sequence.chars().count() % 8 != 0 {
        bit_sequence.push_str("0")
    }
    //println!("\nПосле добавления нулей: {}", bit_sequence);
    //println!("Длина последовательности бит: {}   необходимая длина: 496", bit_sequence.len());
    let bytes_to_append: u32 = (496usize.saturating_sub(bit_sequence.len()) / 8) as u32;
    for i in 0..bytes_to_append {
        if i % 2 == 0 {
            bit_sequence.push_str("11101100");
        } else {
            bit_sequence.push_str("00010001");
        }
    }


    //Определение количество байт в каждом блоке
    //Колчичество блоков - 4
    let bytes_per_block: u32 = (496/8)/4;
    let remainder_of_division: u32 = (496/8)%4;

    // Создание массива распределения байт по блокам
    let mut bytes_arr: Vec<u32> = Vec::new();
    for i in 0..4 {
        if i >= 4-remainder_of_division {
            bytes_arr.push(bytes_per_block + 1);
        } else {
            bytes_arr.push(bytes_per_block);
        }
    }
    //println!("{:?}", bytes_arr);

    let mut data_blocks: Vec<Vec<u32>> = Vec::new();
    let mut ec_blocks: Vec<Vec<u32>> = Vec::new();

    //Создание байтов коррекции
    let mut block_number = 1;
    for &block in &bytes_arr {
        let mut arr: Vec<u32> = Vec::new(); 
        let maximum = block.max(18);
        for i in 0..maximum {
            if i < block {
                let start_index = (i*8) as usize;
                let end_index = ((i+1)*8) as usize;
                let slice: &str = &bit_sequence[start_index..end_index];
                let decimal_number: u32 = u32::from_str_radix(slice, 2).expect("Неверное число");
                arr.push(decimal_number);
            } else {
            arr.push(0);
            }
        }
        let last_index_in_chunk = (block * 8) as usize;
        bit_sequence = bit_sequence[last_index_in_chunk..].to_string();
        //println!("Блок {}, размер: {}, масив байт {:?}", block_number, block, arr);
        data_blocks.push(arr[..block as usize].to_vec()); // Сохраняем блок данных

        // Алгоритм добавления коррекции (Количество байтов коррекции - 18)
        for i in 0..block {
            let A = arr[0];
            arr.remove(0);
            arr.push(0);

            if A == 0 {
               continue; 
            } else {
                let mut B = table8[A as usize];

                for j in 0..18 {
                    let mut C = generating_polynomial[j] + B;
                    if C > 254 {
                        C = C % 255;
                    }
                    let galo_number = table7[C as usize];
                    let result = arr[j] ^ galo_number;
                    arr[j] = result;
                }
            }
        }
        //println!("Блок {block_number} после создание байтов коррекции: {arr:?}\n");
        ec_blocks.push(arr);
        block_number += 1;
    }

    // Объединение блоков данных и блоков байтов коррекции
    let mut final_stream: Vec<u32> = Vec::new();
    let max_len = bytes_arr.iter().copied().max().unwrap_or(0);
    
    for i in 0..max_len as usize {
        for block in &data_blocks {
            if i < block.len() {
                final_stream.push(block[i as usize]);
            }
        }
    }
    
    // Добавление из блоков коррекции
    for i in 0..18 {
        for block in &ec_blocks {
            final_stream.push(block[i as usize]);
        }
    }

    final_stream
    //println!("Финальный поток байтов:\n{final_stream:?}")
}

fn generate_galois_tables() -> ([u32; 256], [u32; 256]) {
    let mut table7 = [0u32; 256]; // Поле Галуа (exp)
    let mut table8 = [0u32; 256]; // Обратное поле Галуа (log)
    let mut val = 1u32;

    for i in 0..255 {
        table7[i] = val;
        table8[val as usize] = i as u32;
        val <<= 1; // умножаем на 2
        if val >= 256 {
            val ^= 285; // XOR с порождающим многочленом 0x11d (285)
        }
    }
    table7[255] = 1; // Последний элемент в таблице 7 по статье равен 1
    
    (table7, table8)
}


