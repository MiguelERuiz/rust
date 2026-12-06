//use super::cuenta_trait::validar_cantidad; // con super llama a elementos declarados dentro de mod en la misma carpeta
use crate::cuenta::cuenta_trait::validar_cantidad; // equivalente a la línea de arriba

use super::{Cuenta, ErrorCuenta};

pub struct CuentaCorriente {
    saldo: f64,
    descubierto_max: f64,
}

impl CuentaCorriente {
    pub fn new(saldo: f64, descubierto_max: f64) -> Self {
        Self {
            saldo,
            descubierto_max,
        }
    }
}

impl Cuenta for CuentaCorriente {
    fn tipo(&self) -> &str {
        "Cuenta corriente"
    }

    fn saldo(&self) -> f64 {
        self.saldo
    }

    fn disponible(&self) -> f64 {
        self.saldo + self.descubierto_max
    }

    fn ingresar(&mut self, cantidad: f64) -> Result<(), ErrorCuenta> {
        validar_cantidad(cantidad)?;
        self.saldo += cantidad;
        Ok(())
    }

    fn retirar(&mut self, cantidad: f64) -> Result<(), ErrorCuenta> {
        validar_cantidad(cantidad)?;
        if cantidad > self.disponible() {
            return Err(ErrorCuenta::SaldoInsuficiente);
        }
        self.saldo -= cantidad; // puede quedar negativo
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nueva_cuenta_tiene_saldo_y_disponible_correctos() {
        let cuenta_corriente = CuentaCorriente::new(100.0, 50.0);
        assert_eq!(cuenta_corriente.saldo(), 100.0);
        assert_eq!(cuenta_corriente.disponible(), 150.0);
    }

    #[test]
    fn retirar_dentro_del_descubierto_deja_saldo_negativo() {
        let mut cuenta_corriente = CuentaCorriente::new(100.0, 50.0);
        assert_eq!(cuenta_corriente.retirar(120.0), Ok(()));
        assert_eq!(cuenta_corriente.saldo(), -20.0);
    }

    #[test]
    fn retirar_mas_del_disponible_falla_y_no_cambia_el_saldo() {
        let mut cuenta_corriente = CuentaCorriente::new(100.0, 50.0);
        let result = cuenta_corriente.retirar(151.0);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), ErrorCuenta::SaldoInsuficiente);
        assert_eq!(cuenta_corriente.saldo(), 100.0);
    }

    #[test]
    fn ingresar_cero_es_cantidad_no_valida() {
        let mut cuenta_corriente = CuentaCorriente::new(100.0, 50.0);
        let result = cuenta_corriente.ingresar(0.0);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), ErrorCuenta::CantidadNoValida);
    }
}
