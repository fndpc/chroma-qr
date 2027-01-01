pub fn print_qr_compact(matrix: &Vec<Vec<u32>>) {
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
            let symbol = if (top == 3 || top == 1) && (bot == 3 || bot == 1) {'█'} else if top == 3 || top == 1 {'▀'} else if bot == 3 || bot == 1 {'▄'} else { ' '};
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

pub fn print_matrix_as_digits(matrix: &Vec<Vec<u32>>) {
    for row in matrix {
        for bit in row {
            print!("{bit} ");
        }
        print!("\n");
    }
}
