//use super::ErrorCuenta;
use crate::cuenta::ErrorCuenta;

pub trait Cuenta {
    // Obligatorios
    fn tipo(&self) -> &str;
    fn saldo(&self) -> f64;
    fn ingresar(&mut self, cantidad: f64) -> Result<(), ErrorCuenta>;
    fn retirar(&mut self, cantidad: f64) -> Result<(), ErrorCuenta>;

    // Con implementación por defecto
    fn disponible(&self) -> f64 {
        self.saldo()
    }

    fn fin_de_mes(&mut self) {}
}

pub(super) fn validar_cantidad(cantidad: f64) -> Result<(), ErrorCuenta> {
    if cantidad > 0.0 {
        Ok(())
    } else {
        Err(ErrorCuenta::CantidadNoValida)
    }
}
