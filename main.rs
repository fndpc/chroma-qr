fn main() {
    // println!("\x1b[38;5;206mHello world!");
    let scale = 50;
    let rows = scale; 
    let n = scale;
    let total_steps = (n * 3) as f64;
    // отрисовка самого qr

    print!("\x1b[38;2;255;255;255m{}\n", "███".repeat(n+2));
    for _ in 0..rows {

        // создание рамки до
        print!("\x1b[38;2;255;255;255m███");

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
}          
