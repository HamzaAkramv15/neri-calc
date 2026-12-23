# Proposed install patch (not applied: ~/yami was off limits)

neri-calc is a module like neri-view. Add the id `calc` next to `view` everywhere. Pin `neri-calc v3.4.0` once the repo is pushed.

## modules.lock
    neri-calc v3.4.0

## installer/components.sh
- line 8: `C_ID=(core files view play shot monitor login games fork look)` -> `C_ID=(core files view calc play shot monitor login games fork look)`
- line 23 comment and the id lists at lines 30/46 (`for id in files view play shot monitor`) -> add `calc`
- label (near line 83):
      calc) t "калькулятор (neri-calc)" "calculator (neri-calc)" "calculadora (neri-calc)" ;;
- description (near line 97):
      calc) t "простой калькулятор и переводчик единиц" "plain calculator and unit converter" "calculadora simples e conversor de unidades" ;;
- line 119: `files | view | play | ...` -> `files | view | calc | play | ...` (no root needed)

## installer/apps.sh
    if on calc; then add "$(t "калькулятор: neri-calc" "calculator: neri-calc" "calculadora: neri-calc")" do_calc
    elif may_drop && app_here neri-calc; then add "$(t "калькулятор: убрать neri-calc (не выбран)" "calculator: remove neri-calc (not chosen)" "calculadora: remover o neri-calc (não escolhido)")" drop_app neri-calc; fi
    ...
    do_calc() { app_desktop neri-calc; }

## install.sh
- header comment line 23: `Modules ...: files view calc play shot ...`; `--apply "files view calc …"`.

## Packaging and scripts
- tools/check-modules.sh line 21: add `neri-calc` to `list=(...)`
- tools/dist.sh: `PROGS=(... neri-calc ...)` (line 48); the loops at 172 and 277; add `make_deb/make_rpm/make_arch neri-calc "<same libs as neri-view>"`; add neri-calc to the neri-shell recommends/depends lists (lines 210, 239, 266)
- packaging/stage.sh line 44, packaging/arch/PKGBUILD (`package_neri-calc-bin`), packaging/fedora/neri.spec: copy the neri-view blocks
- tools/test-keep-apps.sh: add `neri-calc` to the two app lists
- shell/src/upinstall.rs line 59: add `"neri-calc"` to the kept binaries (so `neri update` keeps it)
- config/integrations/neri-calc.json:
      { "api": 1, "id": "neri-calc", "name": "Neri Calculator", "requires": "neri-calc",
        "actions": [ { "title": "калькулятор", "keywords": "calculator calc math convert units", "icon": "grid", "command": ["neri-calc"] } ] }

## Icon (shell/src/recolor_data.rs, APP_ART)
Change `[(&str, [&str; 16]); 3]` to `4` and append the 16 rows of `config/icon-art.txt` (lines without the `#` comment) as `("neri-calc", [...])`. `recolor_art.rs::app_icons` then writes `neri-calc.svg` in the palette.

## CI
The module's own `.github/workflows/check.yml` is already copied from neri-view.
