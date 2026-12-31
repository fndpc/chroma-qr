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
    print!("\nМатрица после вставки квадратов:\n");
    draw_search_patterns(0, 0, &mut matrix);
    draw_search_patterns(0, 30, &mut matrix);
    draw_search_patterns(30, 0, &mut matrix);

    draw_synchronization_strips(6, 6, 29, 6, &mut matrix); // Рисует горизотальную полосу
    draw_synchronization_strips(6, 6, 6, 29, &mut matrix);
    draw_alignment_patterns(30, 30, &mut matrix);
    save_place_for_codes(&mut matrix);
    draw_data(&bytes, &mut matrix);
    print_matrix_as_digits(&matrix);
    print_qr(&matrix);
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
                        matrix[36-row][36-(double_column*2)-i-align_line_shift] = bytes_vec[indx].to_digit(10).expect("Ожидалась цифра")+2;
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
                        matrix[row][36-(double_column*2)-i-align_line_shift] = bytes_vec[indx].to_digit(10).expect("Ожидалась цифра")+2;
                        indx += 1;
                    }
                }
            }
            direction = "up";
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

fn print_qr(matrix: &Vec<Vec<u32>>) {
    let scale = matrix.len();
    let total_steps = (scale * 3) as f64;

    print!("\x1b[38;2;255;255;255m{}\n", "███".repeat(scale+2));
    for row in 0..scale {

        // создание рамки до
        print!("\x1b[38;2;255;255;255m███");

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
                print!("\x1b[38;2;255;255;255m███");
            }
        }
        //создание рамки после
        print!("\x1b[38;2;255;255;255m███");
        print!("\n");
    }
    print!("\x1b[38;2;255;255;255m{}\n", "███".repeat(scale+2));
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
        // Резервирование верхних квадратов
        if i == 8 {
            for j in 0..9 {
                matrix[i][j] = 4;
                matrix[i][36-j] = 4;
            }
            matrix[36-i][8] = 3;
        } else {
            matrix[i][8] = 4;
        }
        matrix[36-i][8] = 4;
    }
}
