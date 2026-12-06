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

