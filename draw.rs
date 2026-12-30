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
    draw_search_square(0, 0, &mut matrix);
    draw_search_square(0, 30, &mut matrix);
    draw_search_square(30, 0, &mut matrix);
    print_matrix(&matrix);
}

fn draw_search_square(x: u32, y: u32, matrix: &mut Vec<Vec<u32>>) {
    let x = x as usize;
    let y = y as usize;
    for row in y..(y+7) {
        if row == y || row == y + 6 {
            for column in x..(x+7) {
                matrix[row][column] = 1;
            }
        } else if row == y+2 || row == y+3 || row == y+4 {
            matrix[row][x] = 1;
            matrix[row][x+2] = 1;
            matrix[row][x+3] = 1;
            matrix[row][x+4] = 1;
            matrix[row][x+6] = 1;
        } else {
            matrix[row][x] = 1;
            matrix[row][x+6] =1;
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
