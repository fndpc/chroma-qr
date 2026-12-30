fn main() {
    let scale = 37;
    let rows = scale; 
    let n = scale;
    let total_steps = (n * 3) as f64;
    // отрисовка самого qr

    print!("\x1b[38;2;255;255;255m{}\n", "███".repeat(n+2));
    let mut matrix: Vec<Vec<u32>> = Vec::new();
    for _ in 0..rows {

        // создание рамки до
        print!("\x1b[38;2;255;255;255m███");

        // Сама матрица, без рамок

        let mut row: Vec<u32> = Vec::new();
        for _i in 0..scale {
            row.push(0);
        }
        matrix.push(row);
        for i in 0..n {
            for k in 0..3 {
                let step = (i * 3 + k) as f64;
                let t = step / (total_steps);

                let r = (255.0*t).round() as u8;
                let g = 0;
                let b = 255 - r;
                print!("\x1b[38;2;{r};{g};{b}m█");
            }
        }
        //создание рамки после
        print!("\x1b[38;2;255;255;255m███");
        print!("\n");
    }
    print!("\x1b[38;2;255;255;255m{}\n", "███".repeat(n+2));

    print!("\nМатрица до вставки квадратов:\n");
    print_matrix(&matrix);
    
    print!("\nМатрица после вставки квадратов:\n");
    draw_search_patterns(0, 0, &mut matrix);
    draw_search_patterns(0, 30, &mut matrix);
    draw_search_patterns(30, 0, &mut matrix);

    draw_synchronization_strips(8, 6, 30, 6, &mut matrix);
    draw_synchronization_strips(6, 7, 6, 30, &mut matrix);
    draw_alignment_patterns(30, 30, &mut matrix);
    print_matrix(&matrix);
}

fn draw_search_patterns(x: u32, y: u32, matrix: &mut Vec<Vec<u32>>) {
    let x = x as usize;
    let y = y as usize;
    for row in y..(y+7) {
        for column in x..(x+7) {
            if column == x || column == x+6 || row == y || row == y+6 || (column >= x+2 && column < x+5 && row >= y+2 && row < y+5) {
                matrix[row][column] = 1;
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
                matrix[row][column] = 1;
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
        for i in start_x..finish_x {
            if i % 2 == 0 {
                matrix[start_y][i] = 0;
            } else {
                matrix[start_y][i] = 1;
            }
        }
    } else {
        for i in start_y..finish_y {
            if i % 2 == 0 {
                matrix[i][start_x] = 0;
            } else {
                matrix[i][start_x] = 1;
            }
        }
    }
}

fn print_matrix(matrix: &Vec<Vec<u32>>) {
    for row in matrix {
        for bit in row {
            print!("{bit} ");
        }
        print!("\n");
    }
}
