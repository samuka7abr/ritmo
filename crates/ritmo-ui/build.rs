// Compila a janela do app (ui/app.slint). Ela importa as telas, os componentes e o tema, e
// reexporta tudo que o Rust usa (`Nav`, `Theme`, os `<Tela>State`). A galeria de componentes
// (ui/gallery.slint) vem junto por reexport, para o exemplo `gallery` continuar funcionando.
// Caminho relativo à raiz do crate. Os .slint importados são monitorados pelo slint-build.
fn main() {
    slint_build::compile("../../ui/app.slint").expect("falha ao compilar a UI Slint");
}
