// Что ставит `neri-calc install`: файлы, вшитые в бинарь, и вопросы к человеку (neri_px::install).

use neri_px::install::{Asset, Spec};

pub const SPEC: Spec = Spec {
    name: "neri-calc",
    version: env!("CARGO_PKG_VERSION"),
    about: ["калькулятор и переводчик единиц", "calculator and unit converter", "calculadora e conversor de unidades"], // i18n-ok
    deps: "wayland, libxkbcommon",
    assets: &[Asset { path: "applications/neri-calc.desktop", body: include_str!("../config/neri-calc.desktop") }],
    choices: &[],
};
