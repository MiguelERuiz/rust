use std::io;

pub fn leer_string(msg: &str) -> String {
    println!("{msg}");
    let mut teclado = String::new();
    io::stdin()
        .read_line(&mut teclado)
        .expect("error en lectura");
    teclado.trim().to_string()
}

pub fn leer_numero_f64_option(msg: &str) -> Option<f64> {
    let teclado = leer_string(msg);
    teclado.trim().replace(',', ".").parse().ok()
}
