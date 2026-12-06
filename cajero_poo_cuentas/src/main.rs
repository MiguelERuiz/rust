use cajero_poo_cuentas::ui::{Cajero, elegir_cuenta};
fn main() {
    let mut cajero = Cajero::new(elegir_cuenta());
    cajero.ejecutar();
}
