use crate::cuenta::{Cuenta, CuentaAhorro, CuentaCorriente};
use crate::utilidades::leer_string;

pub fn elegir_cuenta() -> Box<dyn Cuenta> {
    loop {
        println!("Tipo de cuenta:");
        println!("1. Corriente (descubierto de 500€)");
        println!("2. Ahorro (2 % anual, 3 retiradas al mes)");
        match leer_string("Elige (1 o 2):").as_str() {
            "1" => return Box::new(CuentaCorriente::new(1000.0, 500.0)),
            "2" => return Box::new(CuentaAhorro::new(1000.0, 0.02, 3)),
            _ => println!("Opción no válida"),
        }
    }
}
