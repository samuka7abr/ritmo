//! Configurações › Tela inicial: o app abre na aba salva em `home.screen`. Um único `#[test]`:
//! o backend de teste do Slint só inicializa uma vez por processo.

use std::rc::Rc;

use ritmo_app::testing::test_env;
use ritmo_app::usecases::settings::{HOME_SCREENS, update_settings};
use ritmo_ui::{Nav, Tab, Ui};
use slint::ComponentHandle;

#[test]
fn the_app_opens_on_the_saved_home_screen() {
    i_slint_backend_testing::init_no_event_loop();

    let env = test_env();
    let ui = Ui::new(Rc::new(env.app)).expect("janela");
    assert_eq!(ui.window().global::<Nav>().get_tab(), Tab::Dashboard);

    for (saved, tab) in [
        (HOME_SCREENS[1], Tab::Calendar),
        (HOME_SCREENS[2], Tab::Habits),
        (HOME_SCREENS[3], Tab::Analytics),
    ] {
        let env = test_env();
        update_settings(&env.app, |s| s.home_screen = saved.to_string()).expect("grava");
        let ui = Ui::new(Rc::new(env.app)).expect("janela");
        assert_eq!(ui.window().global::<Nav>().get_tab(), tab, "{saved}");
    }
}
