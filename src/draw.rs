mod data;

use data::get_bytes;

fn main() {
    let scale = 37;
    // отрисовка самого qr

    // 0 — пустая клетка (сюда потом лягут данные змейкой)
    // 1 — чёрный модуль данных (подлежит маскированию)
    // 2 — белый модуль данных (подлежит маскированию)
    // 3 — чёрный служебный узор (поисковые квадраты, полосы — маска не трогает)
    // 4 — белый служебный узор (рамки, разделители — маска не трогает)
    let mut matrix: Vec<Vec<u32>> = Vec::new();
    for _ in 0..scale {
        let mut row: Vec<u32> = Vec::new();
        for _i in 0..scale {
            row.push(0);
        }
        matrix.push(row);
    }
    
    let bytes: Vec<u32> = get_bytes();
    // print!("\nМатрица после вставки квадратов:\n");
    draw_search_patterns(0, 0, &mut matrix);
    draw_search_patterns(0, 30, &mut matrix);
    draw_search_patterns(30, 0, &mut matrix);

    draw_synchronization_strips(6, 6, 29, 6, &mut matrix); // Рисует горизотальную полосу
    draw_synchronization_strips(6, 6, 6, 29, &mut matrix);
    draw_alignment_patterns(28, 28, &mut matrix);
    save_place_for_codes(&mut matrix);
    draw_data(&bytes, &mut matrix);
    draw_mask_code(&mut matrix);
    apply_mask_to_data(&mut matrix);
    // print_matrix_as_digits(&matrix);

    // Выбраная маска - 0, код 011010101011111
    print_qr(&matrix);
    print!("\n");
    print_qr_compact(&matrix);
}

fn draw_data(bytes: &Vec<u32>, matrix: &mut Vec<Vec<u32>>) {
    let mut direction = "up";
    let mut bytes_string = String::new();

    // Приведение вектора байтов в строку
    for byte in bytes {
        bytes_string.push_str(&format!("{byte:08b}"));
    }

    let zeros_count = matrix
        .iter()
        .flatten()
        .filter(|&&x| x == 0)
        .count();
    for i in 0..(zeros_count-bytes_string.len()) {
        bytes_string.push_str("0");
    }

    let mut bytes_vec: Vec<char> = bytes_string.chars().collect();

    let mut indx = 0;
    let mut align_line_shift = 0;
    for double_column in 0..18 {
        if double_column == 15 {
            align_line_shift = 1;
        }
        if direction == "up" {
            for row in 0..=36 {
                for i in 0..2 {
                    if matrix[36-row][36-(double_column*2)-i-align_line_shift] != 0 {
                        continue;
                    } else {
                        matrix[36-row][36-(double_column*2)-i-align_line_shift] = 2 - bytes_vec[indx].to_digit(10).expect("Ожидалась цифра");
                        indx += 1;
                    }
                }
            }
            direction = "down";
        } else {
            for row in 0..=36 {
                for i in 0..2 {
                    if matrix[row][36-(double_column*2)-i-align_line_shift] != 0 {
                        continue;
                    } else {
                        matrix[row][36-(double_column*2)-i-align_line_shift] = 2 - bytes_vec[indx].to_digit(10).expect("Ожидалась цифра");
                        indx += 1;
                    }
                }
            }
            direction = "up";
        }
    }
}

fn apply_mask_to_data(matrix: &mut Vec<Vec<u32>>) {
    //(X+Y) % 2
    let scale = matrix.len();
    for i in 0..scale {
        for j in 0..scale {
            if (i+j)%2 == 0 {
                matrix[i][j] = if matrix[i][j] == 1 {2} else if matrix[i][j] == 2 {1} else {continue};
            }
        }
    }
}

fn draw_search_patterns(x: u32, y: u32, matrix: &mut Vec<Vec<u32>>) {
    let x = x as usize;
    let y = y as usize;

    let white_y_start = if y == 0 { y } else { y - 1};
    let white_y_end   = if y == 0 { y + 8 } else { y + 7};
    let white_x_start = if x == 0 { 0 } else { x - 1};
    let white_x_end   = if x == 0 { x + 8 } else { x + 7 };

    for row in white_y_start..white_y_end {
        for column in white_x_start..white_x_end {
            matrix[row][column] = 4;
        }
    }

    for row in y..(y+7) {
        for column in x..(x+7) {
            if column == x || column == x+6 || row == y || row == y+6 || (column >= x+2 && column < x+5 && row >= y+2 && row < y+5) {
                matrix[row][column] = 3;
            }
        }
    }
}

fn draw_alignment_patterns(x: u32, y: u32, matrix: &mut Vec<Vec<u32>>) {
    let x = x as usize;
    let y = y as usize;
    for row in y..(y+5) {
        for column in x..(x+5) {
            if column == x || column == x+4 || row == y || row == y+4 || (column == x+2 && row == y+2) {
                matrix[row][column] = 3;
            } else {
                matrix[row][column] = 4;
            }
        }
    }
}

fn draw_synchronization_strips(start_x: u32, start_y: u32, finish_x: u32, finish_y: u32, matrix: &mut Vec<Vec<u32>>) {
    let start_x = start_x as usize;
    let start_y = start_y as usize;
    let finish_x = finish_x as usize;
    let finish_y = finish_y as usize;

    if start_x < finish_x {
        for i in start_x+1..finish_x {
            if i % 2 != 0 {
                matrix[start_y][i] = 4;
            } else {
                matrix[start_y][i] = 3;
            }
        }
    } else {
        for i in start_y+1..finish_y {
            if i % 2 != 0 {
                matrix[i][start_x] = 4;
            } else {
                matrix[i][start_x] = 3;
            }
        }
    }
}

fn draw_mask_code(matrix: &mut Vec<Vec<u32>>) {
    let code: Vec<char> = "011010101011111".chars().collect();
    let mut index = 0; 

    // Левый верхний
    for i in 0..9 {
        if i==6 {
            continue;
        } else {
            matrix[8][i] = code[index].to_digit(10).expect("Ожидалась цифра")+2;
            index += 1;
        }
    }

    for i in (0..8).rev() {
        if i == 6 { continue; }
        matrix[i][8] = code[index].to_digit(10).expect("Ожидалась цифра") + 2;
        index += 1;
    }

    // Нижний и правый верхний
    index = 0;
    for i in 0..7 {
        matrix[36-i][8] = code[index].to_digit(10).expect("Ожидалась цифра")+2;
        index += 1;
    }

    for i in 0..8 {
        matrix[8][29 + i] = code[index].to_digit(10).expect("Ожидалась цифра")+2;
        index += 1;
    }
}
fn print_qr_compact(matrix: &Vec<Vec<u32>>) {
    let scale = matrix.len();
    let border_scale = 1;
    let total_steps = scale as f64;

    for _ in 0..border_scale {
        print!("\x1b[38;2;255;255;255m{}\n", "█".repeat(scale+border_scale*2));
    }

    for row in (0..scale).step_by(2) {
        print!("\x1b[38;2;255;255;255m{}", "█".repeat(border_scale));
        for col in 0..scale {
            let top = matrix[row][col];
            let bot = if row+1 < scale { matrix[row+1][col] } else { 4 };
            let symbol = if (top == 3 || top == 1) && (bot == 3 || bot == 1) {'█'} else if (top == 3 || top == 1) {'▀'} else if (bot == 3 || bot == 1) {'▄'} else { ' '};
            let t = (col as f64) / (total_steps);

            let r = (255.0*t).round() as u8;
            let g = 0;
            let b = 255 - r;
            print!("\x1b[38;2;{r};{g};{b};48;2;255;255;255m{}", symbol);
        }
        print!("\x1b[38;2;255;255;255m{}", "█".repeat(border_scale));
        print!("\n");
    }
    for _ in 0..border_scale {
        print!("\x1b[38;2;255;255;255m{}\n", "█".repeat(scale+border_scale*2));
    }
}

fn print_qr(matrix: &Vec<Vec<u32>>) {
    let scale = matrix.len();
    let border_scale = 1;
    let total_steps = (scale * 3) as f64;
    for _ in 0..border_scale {
        print!("\x1b[38;2;255;255;255m{}\n", "███".repeat(scale+border_scale*2));
    }
    for row in 0..scale {

        // создание рамки до
        print!("\x1b[38;2;255;255;255m{}", "███".repeat(border_scale));
        // Сама матрица, без рамок

        for i in 0..scale {
            //let mut pixel = String::new();
            if matrix[row][i] == 3 || matrix[row][i] == 1 {
                for k in 0..3 {
                    let step = (i * 3 + k) as f64;
                    let t = step / (total_steps);

                    let r = (255.0*t).round() as u8;
                    let g = 0;
                    let b = 255 - r;
                    //pixel.push_str("\x1b[38;2;{r};{g};{b}m█");
                    print!("\x1b[38;2;{r};{g};{b}m█");
                }
            } else {
                print!("\x1b[38;2;255;255;255m{}", "███");
                //print!("   ");
            }
        }
        //создание рамки после
        print!("\x1b[38;2;255;255;255m{}", "███".repeat(border_scale));
        print!("\n");
    }
    for _ in 0..border_scale {
        print!("\x1b[38;2;255;255;255m{}\n", "███".repeat(scale+border_scale*2));
    }
}

fn print_matrix_as_digits(matrix: &Vec<Vec<u32>>) {
    for row in matrix {
        for bit in row {
            print!("{bit} ");
        }
        print!("\n");
    }
}

fn save_place_for_codes(matrix: &mut Vec<Vec<u32>>) {
    for i in 0..9 {
       if i == 6 { continue; }
        // Резервирование верхних квадратов
        if i == 8 {
            for j in 0..9 {
                if j == 6 { continue; }
                matrix[i][j] = 4;
                matrix[i][36-j] = 4;
            }
            matrix[36-i][8] = 3;
        } else {
            matrix[i][8] = 4;
        }
        matrix[36-i][8] = 4;
        // Вечно черный квадрат
        matrix[29][8] = 3;
    }
}
