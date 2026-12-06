use crate::cuenta::Cuenta;
use crate::cuenta::cuenta_trait::validar_cantidad;
use crate::cuenta::error::ErrorCuenta;

pub struct CuentaAhorro {
    saldo: f64,
    interes_anual: f64, // 0.02 = 2 %
    retiradas_mes: u32,
    max_retiradas: u32,
}

impl CuentaAhorro {
    pub fn new(saldo: f64, interes_anual: f64, max_retiradas: u32) -> Self {
        Self {
            saldo,
            interes_anual,
            retiradas_mes: 0,
            max_retiradas,
        }
    }
}

impl Cuenta for CuentaAhorro {
    fn tipo(&self) -> &str {
        "Cuenta de ahorro"
    }

    fn saldo(&self) -> f64 {
        self.saldo
    }

    fn ingresar(&mut self, cantidad: f64) -> Result<(), ErrorCuenta> {
        validar_cantidad(cantidad)?;
        self.saldo += cantidad;
        Ok(())
    }

    fn retirar(&mut self, cantidad: f64) -> Result<(), ErrorCuenta> {
        validar_cantidad(cantidad)?;
        if self.retiradas_mes >= self.max_retiradas {
            return Err(ErrorCuenta::LimiteRetiradas(self.max_retiradas));
        }
        if cantidad > self.saldo {
            return Err(ErrorCuenta::SaldoInsuficiente);
        }
        self.saldo -= cantidad;
        self.retiradas_mes += 1;
        Ok(())
    }

    fn fin_de_mes(&mut self) {
        let interes = self.saldo * self.interes_anual / 12.0;
        self.saldo += interes;
        self.retiradas_mes = 0;
        println!("Intereses abonados: {:.2}€", interes);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ingresar_aumenta_el_saldo() {
        let mut corriente_ahorro = CuentaAhorro::new(100.0, 0.02, 1);
        assert_eq!(corriente_ahorro.ingresar(50.0), Ok(()));
        assert_eq!(corriente_ahorro.saldo(), 150.0);
    }

    #[test]
    fn retirar_mas_que_el_saldo_falla() {
        let mut corriente_ahorro = CuentaAhorro::new(100.0, 0.02, 1);
        let result = corriente_ahorro.retirar(151.0);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), ErrorCuenta::SaldoInsuficiente);
        assert_eq!(corriente_ahorro.saldo(), 100.0);
    }

    #[test]
    fn la_retirada_que_supera_el_limite_falla() {
        let mut corriente_ahorro = CuentaAhorro::new(100.0, 0.02, 2);
        assert_eq!(corriente_ahorro.retirar(20.0), Ok(()));
        assert_eq!(corriente_ahorro.retirar(20.0), Ok(()));
        let result = corriente_ahorro.retirar(20.0);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), ErrorCuenta::LimiteRetiradas(2));
    }

    #[test]
    fn fin_de_mes_abona_intereses_y_reinicia_retiradas() {
        // 12 % anual -> 1 % mensual: 1200 * 0.01 = 12
        let mut cuenta = CuentaAhorro::new(1200.0, 0.12, 1);
        cuenta.retirar(200.0).unwrap(); // saldo 1000, límite alcanzado
        assert_eq!(cuenta.retirar(1.0), Err(ErrorCuenta::LimiteRetiradas(1)));
        cuenta.fin_de_mes();
        // 1000 + 1000 * 0.12 / 12 = 1010
        assert!((cuenta.saldo() - 1010.0).abs() < 1e-9);
        // El contador se reinició: ya se puede retirar otra vez
        assert_eq!(cuenta.retirar(10.0), Ok(()));
    }
}
