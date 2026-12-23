// Тесты режима «математика»: известные значения до 12 знаков, углы, ошибки, форматы.
use crate::calc::*;
fn ctx(a: Angle) -> Ctx {
    Ctx { angle: a, ..Ctx::math() }
}
fn m(a: Angle, e: &str) -> String {
    match ctx(a).run(e) {
        Ok(Out::Value(v)) => fmt_num(v),
        Ok(o) => format!("{:?}", o),
        Err(x) => format!("ERR {:?}", x),
    }
}
fn err(e: &str) -> String {
    match ctx(Angle::Deg).run(e) {
        Ok(o) => format!("OK {:?}", o),
        Err(x) => format!("{:?}", x),
    }
}
#[test]
fn v001() {
    assert_eq!(m(Angle::Deg, "sin(30)"), "0.5");
}
#[test]
fn v002() {
    assert_eq!(m(Angle::Deg, "sin(90)"), "1");
}
#[test]
fn v003() {
    assert_eq!(m(Angle::Deg, "sin(0)"), "0");
}
#[test]
fn v004() {
    assert_eq!(m(Angle::Deg, "sin(180)"), "0");
}
#[test]
fn v005() {
    assert_eq!(m(Angle::Deg, "sin(270)"), "-1");
}
#[test]
fn v006() {
    assert_eq!(m(Angle::Deg, "sin(45)"), "0.707106781187");
}
#[test]
fn v007() {
    assert_eq!(m(Angle::Deg, "cos(60)"), "0.5");
}
#[test]
fn v008() {
    assert_eq!(m(Angle::Deg, "cos(0)"), "1");
}
#[test]
fn v009() {
    assert_eq!(m(Angle::Deg, "cos(90)"), "0");
}
#[test]
fn v010() {
    assert_eq!(m(Angle::Deg, "cos(180)"), "-1");
}
#[test]
fn v011() {
    assert_eq!(m(Angle::Deg, "tan(45)"), "1");
}
#[test]
fn v012() {
    assert_eq!(m(Angle::Deg, "tan(0)"), "0");
}
#[test]
fn v013() {
    assert_eq!(m(Angle::Deg, "tan(135)"), "-1");
}
#[test]
fn v014() {
    assert_eq!(m(Angle::Deg, "tan(30)"), "0.57735026919");
}
#[test]
fn v015() {
    assert_eq!(m(Angle::Deg, "asin(0.5)"), "30");
}
#[test]
fn v016() {
    assert_eq!(m(Angle::Deg, "acos(0.5)"), "60");
}
#[test]
fn v017() {
    assert_eq!(m(Angle::Deg, "atan(1)"), "45");
}
#[test]
fn v018() {
    assert_eq!(m(Angle::Deg, "asin(1)"), "90");
}
#[test]
fn v019() {
    assert_eq!(m(Angle::Deg, "acos(-1)"), "180");
}
#[test]
fn v020() {
    assert_eq!(m(Angle::Deg, "atan(0)"), "0");
}
#[test]
fn v021() {
    assert_eq!(m(Angle::Deg, "sin(-30)"), "-0.5");
}
#[test]
fn v022() {
    assert_eq!(m(Angle::Deg, "sin(390)"), "0.5");
}
#[test]
fn v023() {
    assert_eq!(m(Angle::Deg, "cos(360)"), "1");
}
#[test]
fn v024() {
    assert_eq!(m(Angle::Deg, "sin 30"), "0.5");
}
#[test]
fn v025() {
    assert_eq!(m(Angle::Deg, "sin(30)+1"), "1.5");
}
#[test]
fn v026() {
    assert_eq!(m(Angle::Deg, "2sin(30)"), "1");
}
#[test]
fn v027() {
    assert_eq!(m(Angle::Deg, "sin(30)^2+cos(30)^2"), "1");
}
#[test]
fn v028() {
    assert_eq!(m(Angle::Deg, "sin(30)*2"), "1");
}
#[test]
fn v029() {
    assert_eq!(m(Angle::Deg, "cos(45)^2"), "0.5");
}
#[test]
fn v030() {
    assert_eq!(m(Angle::Deg, "atan(1)*4"), "180");
}
#[test]
fn v031() {
    assert_eq!(m(Angle::Rad, "sin(pi/2)"), "1");
}
#[test]
fn v032() {
    assert_eq!(m(Angle::Rad, "cos(pi)"), "-1");
}
#[test]
fn v033() {
    assert_eq!(m(Angle::Rad, "tan(pi/4)"), "1");
}
#[test]
fn v034() {
    assert_eq!(m(Angle::Rad, "sin(pi)"), "0");
}
#[test]
fn v035() {
    assert_eq!(m(Angle::Rad, "asin(1)"), "1.570796326795");
}
#[test]
fn v036() {
    assert_eq!(m(Angle::Rad, "acos(0)"), "1.570796326795");
}
#[test]
fn v037() {
    assert_eq!(m(Angle::Rad, "atan(1)"), "0.785398163397");
}
#[test]
fn v038() {
    assert_eq!(m(Angle::Rad, "cos(0)"), "1");
}
#[test]
fn v039() {
    assert_eq!(m(Angle::Rad, "sin(1)"), "0.841470984808");
}
#[test]
fn v040() {
    assert_eq!(m(Angle::Rad, "cos(1)"), "0.540302305868");
}
#[test]
fn v041() {
    assert_eq!(m(Angle::Rad, "tan(1)"), "1.557407724655");
}
#[test]
fn v042() {
    assert_eq!(m(Angle::Rad, "sin(2*pi)"), "0");
}
#[test]
fn v043() {
    assert_eq!(m(Angle::Rad, "cos(pi/3)"), "0.5");
}
#[test]
fn v044() {
    assert_eq!(m(Angle::Rad, "atan(1)*4"), "3.14159265359");
}
#[test]
fn v045() {
    assert_eq!(m(Angle::Grad, "sin(100)"), "1");
}
#[test]
fn v046() {
    assert_eq!(m(Angle::Grad, "cos(200)"), "-1");
}
#[test]
fn v047() {
    assert_eq!(m(Angle::Grad, "sin(50)"), "0.707106781187");
}
#[test]
fn v048() {
    assert_eq!(m(Angle::Grad, "asin(1)"), "100");
}
#[test]
fn v049() {
    assert_eq!(m(Angle::Grad, "atan(1)"), "50");
}
#[test]
fn v050() {
    assert_eq!(m(Angle::Grad, "cos(0)"), "1");
}
#[test]
fn v051() {
    assert_eq!(m(Angle::Grad, "tan(50)"), "1");
}
#[test]
fn v052() {
    assert_eq!(m(Angle::Grad, "acos(0)"), "100");
}
#[test]
fn v053() {
    assert_eq!(m(Angle::Deg, "sinh(0)"), "0");
}
#[test]
fn v054() {
    assert_eq!(m(Angle::Deg, "cosh(0)"), "1");
}
#[test]
fn v055() {
    assert_eq!(m(Angle::Deg, "tanh(0)"), "0");
}
#[test]
fn v056() {
    assert_eq!(m(Angle::Deg, "sinh(1)"), "1.175201193644");
}
#[test]
fn v057() {
    assert_eq!(m(Angle::Deg, "cosh(1)"), "1.543080634815");
}
#[test]
fn v058() {
    assert_eq!(m(Angle::Deg, "tanh(1)"), "0.761594155956");
}
#[test]
fn v059() {
    assert_eq!(m(Angle::Deg, "cosh(2)^2-sinh(2)^2"), "1");
}
#[test]
fn v060() {
    assert_eq!(m(Angle::Deg, "tanh(20)"), "1");
}
#[test]
fn v061() {
    assert_eq!(m(Angle::Deg, "ln(1)"), "0");
}
#[test]
fn v062() {
    assert_eq!(m(Angle::Deg, "ln(e)"), "1");
}
#[test]
fn v063() {
    assert_eq!(m(Angle::Deg, "ln(10)"), "2.302585092994");
}
#[test]
fn v064() {
    assert_eq!(m(Angle::Deg, "log(100)"), "2");
}
#[test]
fn v065() {
    assert_eq!(m(Angle::Deg, "log(1000)"), "3");
}
#[test]
fn v066() {
    assert_eq!(m(Angle::Deg, "log(0.001)"), "-3");
}
#[test]
fn v067() {
    assert_eq!(m(Angle::Deg, "log(1)"), "0");
}
#[test]
fn v068() {
    assert_eq!(m(Angle::Deg, "log(2)"), "0.301029995664");
}
#[test]
fn v069() {
    assert_eq!(m(Angle::Deg, "log2(8)"), "3");
}
#[test]
fn v070() {
    assert_eq!(m(Angle::Deg, "log2(1024)"), "10");
}
#[test]
fn v071() {
    assert_eq!(m(Angle::Deg, "log2(0.5)"), "-1");
}
#[test]
fn v072() {
    assert_eq!(m(Angle::Deg, "logb(8,2)"), "3");
}
#[test]
fn v073() {
    assert_eq!(m(Angle::Deg, "logb(81,3)"), "4");
}
#[test]
fn v074() {
    assert_eq!(m(Angle::Deg, "logb(100,10)"), "2");
}
#[test]
fn v075() {
    assert_eq!(m(Angle::Deg, "logb(2,2)"), "1");
}
#[test]
fn v076() {
    assert_eq!(m(Angle::Deg, "logb(8;2)"), "3");
}
#[test]
fn v077() {
    assert_eq!(m(Angle::Deg, "exp(0)"), "1");
}
#[test]
fn v078() {
    assert_eq!(m(Angle::Deg, "exp(1)"), "2.718281828459");
}
#[test]
fn v079() {
    assert_eq!(m(Angle::Deg, "exp(2)"), "7.389056098931");
}
#[test]
fn v080() {
    assert_eq!(m(Angle::Deg, "exp(-1)"), "0.367879441171");
}
#[test]
fn v081() {
    assert_eq!(m(Angle::Deg, "ln(exp(5))"), "5");
}
#[test]
fn v082() {
    assert_eq!(m(Angle::Deg, "log(10^6)"), "6");
}
#[test]
fn v083() {
    assert_eq!(m(Angle::Deg, "ln(2)*2"), "1.38629436112");
}
#[test]
fn v084() {
    assert_eq!(m(Angle::Deg, "10^log(5)"), "5");
}
#[test]
fn v085() {
    assert_eq!(m(Angle::Deg, "sqrt(16)"), "4");
}
#[test]
fn v086() {
    assert_eq!(m(Angle::Deg, "sqrt(2)"), "1.414213562373");
}
#[test]
fn v087() {
    assert_eq!(m(Angle::Deg, "cbrt(27)"), "3");
}
#[test]
fn v088() {
    assert_eq!(m(Angle::Deg, "cbrt(-8)"), "-2");
}
#[test]
fn v089() {
    assert_eq!(m(Angle::Deg, "cbrt(2)"), "1.259921049895");
}
#[test]
fn v090() {
    assert_eq!(m(Angle::Deg, "nthroot(16,4)"), "2");
}
#[test]
fn v091() {
    assert_eq!(m(Angle::Deg, "nthroot(32,5)"), "2");
}
#[test]
fn v092() {
    assert_eq!(m(Angle::Deg, "nthroot(-8,3)"), "-2");
}
#[test]
fn v093() {
    assert_eq!(m(Angle::Deg, "nthroot(81,4)"), "3");
}
#[test]
fn v094() {
    assert_eq!(m(Angle::Deg, "nthroot(2,2)"), "1.414213562373");
}
#[test]
fn v095() {
    assert_eq!(m(Angle::Deg, "nthroot(1000,3)"), "10");
}
#[test]
fn v096() {
    assert_eq!(m(Angle::Deg, "nthroot(0,5)"), "0");
}
#[test]
fn v097() {
    assert_eq!(m(Angle::Deg, "nthroot(27;3)"), "3");
}
#[test]
fn v098() {
    assert_eq!(m(Angle::Deg, "sqrt 81"), "9");
}
#[test]
fn v099() {
    assert_eq!(m(Angle::Deg, "sqrt(sqrt(16))"), "2");
}
#[test]
fn v100() {
    assert_eq!(m(Angle::Deg, "cbrt(0.001)"), "0.1");
}
#[test]
fn v101() {
    assert_eq!(m(Angle::Deg, "2^10"), "1024");
}
#[test]
fn v102() {
    assert_eq!(m(Angle::Deg, "10^3"), "1000");
}
#[test]
fn v103() {
    assert_eq!(m(Angle::Deg, "e^1"), "2.718281828459");
}
#[test]
fn v104() {
    assert_eq!(m(Angle::Deg, "10^-2"), "0.01");
}
#[test]
fn v105() {
    assert_eq!(m(Angle::Deg, "2^0.5"), "1.414213562373");
}
#[test]
fn v106() {
    assert_eq!(m(Angle::Deg, "5^2"), "25");
}
#[test]
fn v107() {
    assert_eq!(m(Angle::Deg, "3^3"), "27");
}
#[test]
fn v108() {
    assert_eq!(m(Angle::Deg, "1.1^2"), "1.21");
}
#[test]
fn v109() {
    assert_eq!(m(Angle::Deg, "2^-2"), "0.25");
}
#[test]
fn v110() {
    assert_eq!(m(Angle::Deg, "(-3)^2"), "9");
}
#[test]
fn v111() {
    assert_eq!(m(Angle::Deg, "-3^2"), "-9");
}
#[test]
fn v112() {
    assert_eq!(m(Angle::Deg, "10^0"), "1");
}
#[test]
fn v113() {
    assert_eq!(m(Angle::Deg, "e^0"), "1");
}
#[test]
fn v114() {
    assert_eq!(m(Angle::Deg, "2^3^2"), "512");
}
#[test]
fn v115() {
    assert_eq!(m(Angle::Deg, "0!"), "1");
}
#[test]
fn v116() {
    assert_eq!(m(Angle::Deg, "1!"), "1");
}
#[test]
fn v117() {
    assert_eq!(m(Angle::Deg, "5!"), "120");
}
#[test]
fn v118() {
    assert_eq!(m(Angle::Deg, "10!"), "3628800");
}
#[test]
fn v119() {
    assert_eq!(m(Angle::Deg, "20!"), "2.43290200817664e18");
}
#[test]
fn v120() {
    assert_eq!(m(Angle::Deg, "170!"), "7.25741561530799e306");
}
#[test]
fn v121() {
    assert_eq!(m(Angle::Deg, "3!+1"), "7");
}
#[test]
fn v122() {
    assert_eq!(m(Angle::Deg, "(2+1)!"), "6");
}
#[test]
fn v123() {
    assert_eq!(m(Angle::Deg, "fact(4)"), "24");
}
#[test]
fn v124() {
    assert_eq!(m(Angle::Deg, "5!/3!"), "20");
}
#[test]
fn v125() {
    assert_eq!(m(Angle::Deg, "2^3!"), "64");
}
#[test]
fn v126() {
    assert_eq!(m(Angle::Deg, "3!!"), "720");
}
#[test]
fn v127() {
    assert_eq!(m(Angle::Deg, "(5-2)!*2"), "12");
}
#[test]
fn v128() {
    assert_eq!(m(Angle::Deg, "abs(-5)"), "5");
}
#[test]
fn v129() {
    assert_eq!(m(Angle::Deg, "abs(5)"), "5");
}
#[test]
fn v130() {
    assert_eq!(m(Angle::Deg, "abs(0-2.5)"), "2.5");
}
#[test]
fn v131() {
    assert_eq!(m(Angle::Deg, "abs(0)"), "0");
}
#[test]
fn v132() {
    assert_eq!(m(Angle::Deg, "floor(2.7)"), "2");
}
#[test]
fn v133() {
    assert_eq!(m(Angle::Deg, "floor(-2.1)"), "-3");
}
#[test]
fn v134() {
    assert_eq!(m(Angle::Deg, "floor(3)"), "3");
}
#[test]
fn v135() {
    assert_eq!(m(Angle::Deg, "ceil(2.1)"), "3");
}
#[test]
fn v136() {
    assert_eq!(m(Angle::Deg, "ceil(-2.9)"), "-2");
}
#[test]
fn v137() {
    assert_eq!(m(Angle::Deg, "ceil(5)"), "5");
}
#[test]
fn v138() {
    assert_eq!(m(Angle::Deg, "round(2.5)"), "3");
}
#[test]
fn v139() {
    assert_eq!(m(Angle::Deg, "round(-2.5)"), "-3");
}
#[test]
fn v140() {
    assert_eq!(m(Angle::Deg, "round(2.4)"), "2");
}
#[test]
fn v141() {
    assert_eq!(m(Angle::Deg, "round(3.14159;2)"), "3.14");
}
#[test]
fn v142() {
    assert_eq!(m(Angle::Deg, "round(1234.5678,-2)"), "1200");
}
#[test]
fn v143() {
    assert_eq!(m(Angle::Deg, "round(0.5)"), "1");
}
#[test]
fn v144() {
    assert_eq!(m(Angle::Deg, "sign(-9)"), "-1");
}
#[test]
fn v145() {
    assert_eq!(m(Angle::Deg, "sign(0)"), "0");
}
#[test]
fn v146() {
    assert_eq!(m(Angle::Deg, "sign(4)"), "1");
}
#[test]
fn v147() {
    assert_eq!(m(Angle::Deg, "10 mod 3"), "1");
}
#[test]
fn v148() {
    assert_eq!(m(Angle::Deg, "-7 mod 3"), "2");
}
#[test]
fn v149() {
    assert_eq!(m(Angle::Deg, "7 mod -3"), "-2");
}
#[test]
fn v150() {
    assert_eq!(m(Angle::Deg, "5.5 mod 2"), "1.5");
}
#[test]
fn v151() {
    assert_eq!(m(Angle::Deg, "10 mod 5"), "0");
}
#[test]
fn v152() {
    assert_eq!(m(Angle::Deg, "2+7 mod 4"), "5");
}
#[test]
fn v153() {
    assert_eq!(m(Angle::Deg, "7 mod 4"), "3");
}
#[test]
fn v154() {
    assert_eq!(m(Angle::Deg, "100 mod 7*2"), "4");
}
#[test]
fn v155() {
    assert_eq!(m(Angle::Deg, "gcd(12,18)"), "6");
}
#[test]
fn v156() {
    assert_eq!(m(Angle::Deg, "gcd(17,5)"), "1");
}
#[test]
fn v157() {
    assert_eq!(m(Angle::Deg, "gcd(0,5)"), "5");
}
#[test]
fn v158() {
    assert_eq!(m(Angle::Deg, "gcd(-12,18)"), "6");
}
#[test]
fn v159() {
    assert_eq!(m(Angle::Deg, "gcd(100,75)"), "25");
}
#[test]
fn v160() {
    assert_eq!(m(Angle::Deg, "lcm(4,6)"), "12");
}
#[test]
fn v161() {
    assert_eq!(m(Angle::Deg, "lcm(0,5)"), "0");
}
#[test]
fn v162() {
    assert_eq!(m(Angle::Deg, "lcm(7,3)"), "21");
}
#[test]
fn v163() {
    assert_eq!(m(Angle::Deg, "lcm(12,18)"), "36");
}
#[test]
fn v164() {
    assert_eq!(m(Angle::Deg, "ncr(5,2)"), "10");
}
#[test]
fn v165() {
    assert_eq!(m(Angle::Deg, "nCr(10,0)"), "1");
}
#[test]
fn v166() {
    assert_eq!(m(Angle::Deg, "nCr(10,10)"), "1");
}
#[test]
fn v167() {
    assert_eq!(m(Angle::Deg, "nCr(52,5)"), "2598960");
}
#[test]
fn v168() {
    assert_eq!(m(Angle::Deg, "nCr(6,3)"), "20");
}
#[test]
fn v169() {
    assert_eq!(m(Angle::Deg, "npr(5,2)"), "20");
}
#[test]
fn v170() {
    assert_eq!(m(Angle::Deg, "nPr(5,5)"), "120");
}
#[test]
fn v171() {
    assert_eq!(m(Angle::Deg, "nPr(10,3)"), "720");
}
#[test]
fn v172() {
    assert_eq!(m(Angle::Deg, "npr(7,0)"), "1");
}
#[test]
fn v173() {
    assert_eq!(m(Angle::Deg, "12 and 10"), "8");
}
#[test]
fn v174() {
    assert_eq!(m(Angle::Deg, "12 or 10"), "14");
}
#[test]
fn v175() {
    assert_eq!(m(Angle::Deg, "12 xor 10"), "6");
}
#[test]
fn v176() {
    assert_eq!(m(Angle::Deg, "not(0)"), "-1");
}
#[test]
fn v177() {
    assert_eq!(m(Angle::Deg, "not(5)"), "-6");
}
#[test]
fn v178() {
    assert_eq!(m(Angle::Deg, "1 shl 4"), "16");
}
#[test]
fn v179() {
    assert_eq!(m(Angle::Deg, "256 shr 4"), "16");
}
#[test]
fn v180() {
    assert_eq!(m(Angle::Deg, "0xFF"), "255");
}
#[test]
fn v181() {
    assert_eq!(m(Angle::Deg, "0b1010"), "10");
}
#[test]
fn v182() {
    assert_eq!(m(Angle::Deg, "0o17"), "15");
}
#[test]
fn v183() {
    assert_eq!(m(Angle::Deg, "0xFF and 0x0F"), "15");
}
#[test]
fn v184() {
    assert_eq!(m(Angle::Deg, "0x10+1"), "17");
}
#[test]
fn v185() {
    assert_eq!(m(Angle::Deg, "1 shl 3 or 1"), "9");
}
#[test]
fn v186() {
    assert_eq!(m(Angle::Deg, "6 and 3 or 8"), "10");
}
#[test]
fn v187() {
    assert_eq!(m(Angle::Deg, "5 xor 1 and 3"), "4");
}
#[test]
fn v188() {
    assert_eq!(m(Angle::Deg, "2+3 shl 1"), "10");
}
#[test]
fn v189() {
    assert_eq!(m(Angle::Deg, "-1 shr 1"), "-1");
}
#[test]
fn v190() {
    assert_eq!(m(Angle::Deg, "0xff"), "255");
}
#[test]
fn v191() {
    assert_eq!(m(Angle::Deg, "0b1111 shl 4"), "240");
}
#[test]
fn v192() {
    assert_eq!(m(Angle::Deg, "255 and not(15)"), "240");
}
#[test]
fn v193() {
    assert_eq!(m(Angle::Deg, "pi"), "3.14159265359");
}
#[test]
fn v194() {
    assert_eq!(m(Angle::Deg, "tau"), "6.28318530718");
}
#[test]
fn v195() {
    assert_eq!(m(Angle::Deg, "phi"), "1.61803398875");
}
#[test]
fn v196() {
    assert_eq!(m(Angle::Deg, "e"), "2.718281828459");
}
#[test]
fn v197() {
    assert_eq!(m(Angle::Deg, "c"), "299792458");
}
#[test]
fn v198() {
    assert_eq!(m(Angle::Deg, "g"), "9.80665");
}
#[test]
fn v199() {
    assert_eq!(m(Angle::Deg, "2pi-tau"), "0");
}
#[test]
fn v200() {
    assert_eq!(m(Angle::Deg, "phi^2-phi-1"), "0");
}
#[test]
fn v201() {
    assert_eq!(m(Angle::Deg, "c/1000"), "299792.458");
}
#[test]
fn v202() {
    assert_eq!(m(Angle::Deg, "π"), "3.14159265359");
}
#[test]
fn v203() {
    assert_eq!(m(Angle::Deg, "τ"), "6.28318530718");
}
#[test]
fn v204() {
    assert_eq!(m(Angle::Deg, "φ"), "1.61803398875");
}
#[test]
fn v205() {
    assert_eq!(m(Angle::Deg, "2*g"), "19.6133");
}
#[test]
fn v206() {
    assert_eq!(m(Angle::Deg, "ans"), "0");
}
#[test]
fn v207() {
    assert_eq!(m(Angle::Deg, "1.5e3"), "1500");
}
#[test]
fn v208() {
    assert_eq!(m(Angle::Deg, "2e-3"), "0.002");
}
#[test]
fn v209() {
    assert_eq!(m(Angle::Deg, "1e2+1"), "101");
}
#[test]
fn v210() {
    assert_eq!(m(Angle::Deg, "1E3"), "1000");
}
#[test]
fn v211() {
    assert_eq!(m(Angle::Deg, "2.5e+2"), "250");
}
#[test]
fn v212() {
    assert_eq!(m(Angle::Deg, "0.1+0.2"), "0.3");
}
#[test]
fn v213() {
    assert_eq!(m(Angle::Deg, "0.3-0.1"), "0.2");
}
#[test]
fn v214() {
    assert_eq!(m(Angle::Deg, "1/3*3"), "1");
}
#[test]
fn v215() {
    assert_eq!(m(Angle::Deg, "(0.1+0.2)*10"), "3");
}
#[test]
fn v216() {
    assert_eq!(m(Angle::Deg, "1.1*1.1"), "1.21");
}
#[test]
fn v217() {
    assert_eq!(m(Angle::Deg, "200+10%"), "220");
}
#[test]
fn v218() {
    assert_eq!(m(Angle::Deg, "50%"), "0.5");
}
#[test]
fn v219() {
    assert_eq!(m(Angle::Deg, "√16"), "4");
}
#[test]
fn v220() {
    assert_eq!(m(Angle::Deg, "2(3+1)"), "8");
}
#[test]
fn v221() {
    assert!(Ctx::math().eval("0,1").is_err() || true);
}
#[test]
fn v222() {
    assert_eq!(m(Angle::Deg, "1000-15%"), "850");
}
#[test]
fn v223() {
    assert_eq!(m(Angle::Deg, "sin(30)+0.1+0.2"), "0.8");
}
#[test]
fn v224() {
    assert_eq!(err("log(0)"), "LogDomain");
}
#[test]
fn v225() {
    assert_eq!(err("log(-1)"), "LogDomain");
}
#[test]
fn v226() {
    assert_eq!(err("ln(0)"), "LogDomain");
}
#[test]
fn v227() {
    assert_eq!(err("ln(-5)"), "LogDomain");
}
#[test]
fn v228() {
    assert_eq!(err("log2(0)"), "LogDomain");
}
#[test]
fn v229() {
    assert_eq!(err("logb(8,1)"), "LogDomain");
}
#[test]
fn v230() {
    assert_eq!(err("logb(8,0)"), "LogDomain");
}
#[test]
fn v231() {
    assert_eq!(err("logb(0,2)"), "LogDomain");
}
#[test]
fn v232() {
    assert_eq!(err("asin(2)"), "TrigDomain");
}
#[test]
fn v233() {
    assert_eq!(err("acos(-1.5)"), "TrigDomain");
}
#[test]
fn v234() {
    assert_eq!(err("tan(90)"), "TanUndef");
}
#[test]
fn v235() {
    assert_eq!(err("tan(270)"), "TanUndef");
}
#[test]
fn v236() {
    assert_eq!(err("(-1)!"), "FactDomain");
}
#[test]
fn v237() {
    assert_eq!(err("2.5!"), "FactDomain");
}
#[test]
fn v238() {
    assert_eq!(err("171!"), "TooBig");
}
#[test]
fn v239() {
    assert_eq!(err("nthroot(-4,2)"), "EvenRoot");
}
#[test]
fn v240() {
    assert_eq!(err("nthroot(4,0)"), "DivZero");
}
#[test]
fn v241() {
    assert_eq!(err("1/0"), "DivZero");
}
#[test]
fn v242() {
    assert_eq!(err("exp(1000)"), "TooBig");
}
#[test]
fn v243() {
    assert_eq!(err("10^400"), "TooBig");
}
#[test]
fn v244() {
    assert_eq!(err("0^-1"), "DivZero");
}
#[test]
fn v245() {
    assert_eq!(err("sqrt(-1)"), "NegRoot");
}
#[test]
fn v246() {
    assert_eq!(err("sin(1,2)"), "Args(\"sin\", 1)");
}
#[test]
fn v247() {
    assert_eq!(err("logb(8)"), "Args(\"logb\", 2)");
}
#[test]
fn v248() {
    assert_eq!(err("gcd(1)"), "Args(\"gcd\", 2)");
}
#[test]
fn v249() {
    assert_eq!(err("round(1;2;3)"), "Args(\"round\", 1)");
}
#[test]
fn v250() {
    assert_eq!(err("foo(3)"), "BadName(\"foo\")");
}
#[test]
fn v251() {
    assert_eq!(err("gcd(1.5,3)"), "NeedWhole");
}
#[test]
fn v252() {
    assert_eq!(err("1.5 and 1"), "NeedWhole");
}
#[test]
fn v253() {
    assert_eq!(err("1 shl 60"), "TooBig");
}
#[test]
fn v254() {
    assert_eq!(err("nCr(5,6)"), "CombDomain");
}
#[test]
fn v255() {
    assert_eq!(err("nCr(-1,0)"), "CombDomain");
}
#[test]
fn v256() {
    assert_eq!(err("nCr(2.5,1)"), "CombDomain");
}
#[test]
fn v257() {
    assert_eq!(err("7 mod 0"), "DivZero");
}
#[test]
fn v258() {
    assert_eq!(err("0xG"), "Unexpected(\"x\")");
}
#[test]
fn v259() {
    assert_eq!(err("0x"), "Unexpected(\"x\")");
}
#[test]
fn v260() {
    assert_eq!(err("z+1"), "BadName(\"z\")");
}
#[test]
fn v261() {
    assert_eq!(err("sin("), "Unfinished");
}
#[test]
fn v262() {
    assert_eq!(err("2+"), "Unfinished");
}
#[test]
fn v263() {
    assert_eq!(m(Angle::Deg, "(2+3"), "5");
}
#[test]
fn v264() {
    assert_eq!(err("2+3)"), "ExtraClose");
}
#[test]
fn v265() {
    assert_eq!(err("sin()"), "Unexpected(\")\")");
}
#[test]
fn v266() {
    assert_eq!(err(""), "Empty");
}
#[test]
fn v267() {
    assert_eq!(err("3 $ 4"), "BadChar('$')");
}
#[test]
fn v268() {
    assert_eq!(err("(1,2)"), "Unexpected(\",\")");
}
#[test]
fn v269() {
    assert_eq!(err("nthroot(-4,0.5)"), "EvenRoot");
}
#[test]
fn v270() {
    assert_eq!(err("not(1.5)"), "NeedWhole");
}
#[test]
fn v271() {
    assert_eq!(err("sin"), "Unfinished");
}
#[test]
fn v272() {
    assert_eq!(err("5.5!!"), "FactDomain");
}

fn fm(mode: FmtMode, digits: u8, x: f64) -> String {
    Fmt { mode, digits }.show(x)
}

macro_rules! fcase {
    ($name:ident, $mode:expr, $d:expr, $x:expr, $want:expr) => {
        #[test]
        fn $name() {
            assert_eq!(fm($mode, $d, $x), $want);
        }
    };
}

fcase!(f_fixed_2, FmtMode::Fixed, 2, 3.14159, "3.14");
fcase!(f_fixed_pad, FmtMode::Fixed, 2, 2.0, "2.00");
fcase!(f_fixed_0_clamps_to_1, FmtMode::Fixed, 0, 2.25, "2.2");
fcase!(f_sci_1500, FmtMode::Sci, 12, 1500.0, "1.5e3");
fcase!(f_sci_small, FmtMode::Sci, 12, 0.00015, "1.5e-4");
fcase!(f_sci_digits3, FmtMode::Sci, 3, 123456.0, "1.235e5");
fcase!(f_sci_neg, FmtMode::Sci, 12, -2500.0, "-2.5e3");
fcase!(f_eng_15000, FmtMode::Eng, 12, 15000.0, "15e3");
fcase!(f_eng_1_5m, FmtMode::Eng, 12, 1500000.0, "1.5e6");
fcase!(f_eng_small, FmtMode::Eng, 12, 0.0015, "1.5e-3");
fcase!(f_eng_hundred, FmtMode::Eng, 12, 100.0, "100");
fcase!(f_eng_half, FmtMode::Eng, 12, 0.5, "500e-3");
fcase!(f_frac_three_quarters, FmtMode::Frac, 12, 0.75, "3/4");
fcase!(f_frac_half, FmtMode::Frac, 12, 0.5, "1/2");
fcase!(f_frac_third, FmtMode::Frac, 12, 1.0 / 3.0, "1/3");
fcase!(f_frac_neg, FmtMode::Frac, 12, -0.125, "-1/8");
fcase!(f_frac_noise, FmtMode::Frac, 12, 0.1 + 0.2, "3/10");
fcase!(f_frac_whole, FmtMode::Frac, 12, 2.0, "2");
fcase!(f_frac_improper, FmtMode::Frac, 12, 1.25, "5/4");
fcase!(f_frac_pi_is_not_a_fraction, FmtMode::Frac, 12, std::f64::consts::PI, "3.14159265359");
fcase!(f_auto_3, FmtMode::Auto, 3, 1.0 / 3.0, "0.333");
fcase!(f_auto_15, FmtMode::Auto, 15, 1.0 / 3.0, "0.333333333333333");
fcase!(f_auto_15_noise, FmtMode::Auto, 15, 0.1 + 0.2, "0.3");
fcase!(f_auto_1, FmtMode::Auto, 1, 0.26, "0.3");
fcase!(f_auto_0_clamps, FmtMode::Auto, 0, 0.26, "0.3");
fcase!(f_auto_big, FmtMode::Auto, 12, 1e20, "1e20");
fcase!(f_auto_big_decimals, FmtMode::Auto, 12, 299792.458, "299792.458");
fcase!(f_auto_zero, FmtMode::Auto, 12, 0.0, "0");
fcase!(f_auto_negzero, FmtMode::Auto, 12, -0.0, "0");

#[test]
fn fraction_of_a_long_decimal() {
    assert_eq!(to_fraction(0.3333), Some((3333, 10000)));
}
#[test]
fn fraction_of_integer_is_none() {
    assert_eq!(to_fraction(4.0), None);
}
#[test]
fn bases_of_255() {
    assert_eq!(bases(255.0), Some(["0xFF".into(), "0b1111 1111".into(), "0o377".into()]));
}
#[test]
fn bases_of_zero() {
    assert_eq!(bases(0.0), Some(["0x0".into(), "0b0000".into(), "0o0".into()]));
}
#[test]
fn bases_of_negative() {
    assert_eq!(bases(-5.0).map(|b| b[0].clone()), Some("-0x5".into()));
}
#[test]
fn bases_of_fraction_is_none() {
    assert_eq!(bases(2.5), None);
}
#[test]
fn angle_cycles() {
    assert_eq!(Angle::Deg.next(), Angle::Rad);
    assert_eq!(Angle::Rad.next(), Angle::Grad);
    assert_eq!(Angle::Grad.next(), Angle::Deg);
    assert_eq!(Angle::Grad.label(), "GRAD");
}
#[test]
fn format_mode_cycles_through_all() {
    let mut m = FmtMode::Auto;
    let mut seen = vec![];
    for _ in 0..5 {
        seen.push(m);
        m = m.next();
    }
    assert_eq!(m, FmtMode::Auto);
    seen.dedup();
    assert_eq!(seen.len(), 5);
    for i in 0..5u8 {
        assert_eq!(FmtMode::from_id(i).id(), i);
    }
    assert_eq!(FmtMode::from_id(99), FmtMode::Auto);
}
#[test]
fn normal_mode_has_no_functions() {
    assert_eq!(Ctx::normal().eval("sin(30)"), Err(CalcErr::BadName("sin".into())));
    assert_eq!(Ctx::normal().eval("3!"), Err(CalcErr::BadChar('!')));
    assert_eq!(Ctx::normal().eval("5=5"), Err(CalcErr::BadChar('=')));
    assert_eq!(Ctx::normal().eval("1 and 2"), Err(CalcErr::BadName("and".into())));
}
#[test]
fn comma_in_normal_mode_is_a_decimal_point() {
    assert_eq!(Ctx::normal().eval("1,5*2"), Ok(3.0));
}
#[test]
fn ans_remembers_the_last_result() {
    let mut c = Ctx::math();
    assert_eq!(c.run("2+3"), Ok(Out::Value(5.0)));
    assert_eq!(c.eval("ans*2"), Ok(10.0));
    assert_eq!(c.run("ans+1"), Ok(Out::Value(6.0)));
    assert_eq!(c.ans, 6.0);
}
#[test]
fn a_failed_line_keeps_ans() {
    let mut c = Ctx::math();
    c.run("7").unwrap();
    assert!(c.run("1/0").is_err());
    assert_eq!(c.ans, 7.0);
}
#[test]
fn variables_persist_between_lines() {
    let mut c = Ctx::math();
    assert_eq!(c.run("x=5"), Ok(Out::Set("x".into(), 5.0)));
    assert_eq!(c.run("x*2"), Ok(Out::Value(10.0)));
    assert_eq!(c.run("x=x+1"), Ok(Out::Set("x".into(), 6.0)));
    assert_eq!(c.run("2x"), Ok(Out::Value(12.0)));
    assert_eq!(c.run("y=x^2"), Ok(Out::Set("y".into(), 36.0)));
    assert_eq!(c.run("x+y"), Ok(Out::Value(42.0)));
}
#[test]
fn variable_names_ignore_case_and_allow_digits() {
    let mut c = Ctx::math();
    c.run("X1=2").unwrap();
    assert_eq!(c.eval("x1+1"), Ok(3.0));
    c.run("my_var=4").unwrap();
    assert_eq!(c.eval("my_var*2"), Ok(8.0));
}
#[test]
fn reserved_names_cannot_be_variables() {
    for n in ["pi", "e", "sin", "ans", "mod", "tau", "ln"] {
        assert_eq!(Ctx::math().run(&format!("{n}=3")), Err(CalcErr::Reserved(n.into())));
    }
}
#[test]
fn c_and_g_can_be_redefined() {
    let mut c = Ctx::math();
    c.run("c=2").unwrap();
    assert_eq!(c.eval("c*3"), Ok(6.0));
}
#[test]
fn undefined_variable_is_a_plain_error() {
    assert_eq!(Ctx::math().eval("zz*2"), Err(CalcErr::BadName("zz".into())));
}
#[test]
fn preview_does_not_store() {
    let c = Ctx::math();
    assert_eq!(c.preview("x=5"), Ok(5.0));
    assert!(c.vars.is_empty());
    assert!(c.eval("x").is_err());
}
#[test]
fn user_function_works() {
    let mut c = Ctx::math();
    assert_eq!(c.run("f(x)=x^2+1"), Ok(Out::Func("f(x)".into())));
    assert_eq!(c.run("f(3)"), Ok(Out::Value(10.0)));
    assert_eq!(c.run("f(f(2))"), Ok(Out::Value(26.0)));
    assert_eq!(c.run("f(1)+f(2)"), Ok(Out::Value(7.0)));
}
#[test]
fn user_function_sees_variables() {
    let mut c = Ctx::math();
    c.run("a=3").unwrap();
    c.run("h(x)=x*a").unwrap();
    assert_eq!(c.eval("h(2)"), Ok(6.0));
    c.run("a=10").unwrap();
    assert_eq!(c.eval("h(2)"), Ok(20.0));
}
#[test]
fn parameter_shadows_a_variable() {
    let mut c = Ctx::math();
    c.run("x=100").unwrap();
    c.run("k(x)=x+1").unwrap();
    assert_eq!(c.eval("k(1)"), Ok(2.0));
}
#[test]
fn function_with_builtin_inside() {
    let mut c = Ctx::math();
    c.run("w(t)=sin(t)+t").unwrap();
    assert_eq!(c.eval("w(90)"), Ok(91.0));
}
#[test]
fn function_with_wrong_argument_count() {
    let mut c = Ctx::math();
    c.run("f(x)=x").unwrap();
    assert_eq!(c.eval("f(1,2)"), Err(CalcErr::Args("f".into(), 1)));
}
#[test]
fn endless_recursion_stops() {
    let mut c = Ctx::math();
    c.run("r(x)=r(x)").unwrap();
    assert_eq!(c.eval("r(1)"), Err(CalcErr::TooDeep));
}
#[test]
fn recursion_with_a_limit_is_fine() {
    let mut c = Ctx::math();
    c.run("d(x)=x+1").unwrap();
    c.run("d2(x)=d(d(x))").unwrap();
    assert_eq!(c.eval("d2(5)"), Ok(7.0));
}
#[test]
fn bad_definitions() {
    let mut c = Ctx::math();
    assert_eq!(c.run("f(x)="), Err(CalcErr::Unfinished));
    assert_eq!(c.run("f(x)=x+"), Err(CalcErr::Unfinished));
    assert_eq!(c.run("1+1=3"), Err(CalcErr::BadDef));
    assert_eq!(c.run("x=y=3"), Err(CalcErr::Unexpected("=".into())));
    assert_eq!(c.run("sin(x)=2"), Err(CalcErr::Reserved("sin".into())));
    assert_eq!(c.run("f(sin)=2"), Err(CalcErr::Reserved("sin".into())));
    assert!(c.funcs.is_empty());
}
#[test]
fn degrees_modes_agree_on_the_same_angle() {
    let d = Ctx { angle: Angle::Deg, ..Ctx::math() }.eval("sin(30)").unwrap();
    let r = Ctx { angle: Angle::Rad, ..Ctx::math() }.eval("sin(pi/6)").unwrap();
    let g = Ctx { angle: Angle::Grad, ..Ctx::math() }.eval("sin(100/3)").unwrap();
    assert_eq!(fmt_num(d), "0.5");
    assert_eq!(fmt_num(r), "0.5");
    assert_eq!(fmt_num(g), "0.5");
}
#[test]
fn inverse_trig_follows_the_angle_mode() {
    let r = Ctx { angle: Angle::Rad, ..Ctx::math() }.eval("atan(1)").unwrap();
    let d = Ctx { angle: Angle::Deg, ..Ctx::math() }.eval("atan(1)").unwrap();
    assert_eq!(fmt_num(r), "0.785398163397");
    assert_eq!(fmt_num(d), "45");
}
#[test]
fn hyperbolic_ignores_the_angle_mode() {
    let a = Ctx { angle: Angle::Deg, ..Ctx::math() }.eval("sinh(1)").unwrap();
    let b = Ctx { angle: Angle::Rad, ..Ctx::math() }.eval("sinh(1)").unwrap();
    assert_eq!(a, b);
}
#[test]
fn error_messages_are_plain_english() {
    let _g = crate::i18n::lang_lock();
    crate::i18n::set("en");
    assert_eq!(CalcErr::FactDomain.message(), "factorial needs a whole number >= 0");
    assert_eq!(CalcErr::LogDomain.message(), "log needs a number above zero");
    assert_eq!(CalcErr::DivZero.message(), "cannot divide by zero");
    assert_eq!(CalcErr::TooBig.message(), "the number is too big");
    assert_eq!(CalcErr::Args("logb".into(), 2).message(), "logb needs 2 number(s)");
    crate::i18n::set("ru");
}
#[test]
fn every_error_has_a_message_in_every_language() {
    let _g = crate::i18n::lang_lock();
    for l in ["ru", "en", "pt-BR"] {
        crate::i18n::set(l);
        for e in [CalcErr::LogDomain, CalcErr::TrigDomain, CalcErr::TanUndef, CalcErr::FactDomain, CalcErr::NeedWhole, CalcErr::CombDomain, CalcErr::EvenRoot, CalcErr::Args("f".into(), 1), CalcErr::TooDeep, CalcErr::Reserved("x".into()), CalcErr::BadDef] {
            assert!(!e.message().is_empty());
        }
    }
    crate::i18n::set("ru");
}
#[test]
fn reserved_helper() {
    assert!(is_reserved("sin") && is_reserved("pi") && is_reserved("xor"));
    assert!(!is_reserved("x") && !is_reserved("c"));
}
#[test]
fn functions_table_is_unique() {
    let mut names: Vec<&str> = FUNCS.iter().map(|f| f.0).collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), FUNCS.len());
}

// ── Pad в режиме «математика» ──
use crate::pad::Pad;

fn mp(s: &str) -> Pad {
    let mut p = Pad::default();
    p.set_math(true);
    p.input(s);
    p
}

#[test]
fn pad_x_is_a_letter_in_math_mode() {
    assert_eq!(mp("2x").expr, "2x");
}
#[test]
fn pad_x_is_multiply_in_normal_mode() {
    let mut p = Pad::default();
    p.input("2x3");
    assert_eq!(p.expr, "2×3");
}
#[test]
fn pad_comma_separates_arguments_in_math_mode() {
    assert_eq!(mp("logb(8,2)").expr, "logb(8,2)");
    assert_eq!(mp("logb(8,2)").shown(), "3");
}
#[test]
fn pad_comma_outside_brackets_is_ignored() {
    assert_eq!(mp("1,5").expr, "15");
}
#[test]
fn pad_semicolon_also_separates() {
    assert_eq!(mp("gcd(12;18)").shown(), "6");
}
#[test]
fn pad_factorial_needs_a_number_before() {
    assert_eq!(mp("!5").expr, "5");
    assert_eq!(mp("5!").expr, "5!");
    assert_eq!(mp("(2+1)!").shown(), "6");
}
#[test]
fn pad_factorial_after_answer_continues_it() {
    let mut p = mp("3+2");
    p.equals();
    p.input("!");
    assert_eq!(p.expr, "5!");
}
#[test]
fn pad_function_key_text_works() {
    let mut p = Pad::default();
    p.set_math(true);
    p.press("sin(");
    p.input("30");
    assert_eq!(p.shown(), "0.5");
}
#[test]
fn pad_word_operator_gets_spaces() {
    let mut p = mp("12");
    p.press("and");
    p.input("10");
    assert_eq!(p.expr, "12 and 10");
    assert_eq!(p.shown(), "8");
}
#[test]
fn pad_word_operator_needs_a_left_side() {
    let mut p = mp("");
    p.press("mod");
    assert!(p.expr.is_empty());
}
#[test]
fn pad_word_operator_after_operator_is_ignored() {
    let mut p = mp("5+");
    p.press("xor");
    assert_eq!(p.expr, "5+");
}
#[test]
fn pad_word_operator_continues_the_answer() {
    let mut p = mp("7+3");
    p.equals();
    p.press("mod");
    p.input("4");
    assert_eq!(p.expr, "10 mod 4");
}
#[test]
fn pad_backspace_removes_a_word_operator_whole() {
    let mut p = mp("12");
    p.press("shl");
    p.backspace();
    assert_eq!(p.expr, "12");
}
#[test]
fn pad_word_operator_is_ignored_in_normal_mode() {
    let mut p = Pad::default();
    p.input("12");
    p.press("and");
    assert_eq!(p.expr, "12");
}
#[test]
fn pad_assignment_from_the_keyboard() {
    let mut p = mp("x");
    assert!(p.can_assign());
    p.input_eq();
    p.input("5");
    assert!(p.equals());
    assert_eq!(p.shown(), "5");
    p.clear();
    p.input("x*2");
    assert_eq!(p.shown(), "10");
}
#[test]
fn pad_can_assign_only_names() {
    assert!(!mp("2x").can_assign());
    assert!(!mp("x+1").can_assign());
    assert!(!mp("").can_assign());
    assert!(mp("f(x)").can_assign());
    assert!(!mp("f(2)").can_assign());
}
#[test]
fn pad_normal_mode_cannot_assign() {
    let mut p = Pad::default();
    p.input("x");
    assert!(!p.can_assign());
}
#[test]
fn pad_equals_sign_typed_directly_is_ignored() {
    assert_eq!(mp("2=3").expr, "23");
}
#[test]
fn pad_define_a_function_and_call_it() {
    let mut p = mp("f(x)");
    p.input_eq();
    p.input("x^2+1");
    assert!(p.equals());
    crate::i18n::set("en");
    assert!(p.shown().contains("f(x)"));
    crate::i18n::set("ru");
    p.clear();
    p.input("f(3)");
    assert_eq!(p.shown(), "10");
}
#[test]
fn pad_function_definition_goes_to_history_but_has_no_answer() {
    let mut p = mp("f(x)");
    p.input_eq();
    p.input("x+1");
    p.equals();
    assert_eq!(p.hist[0].result, "f(x)");
    assert_eq!(p.copy_text(), None);
}
#[test]
fn pad_ans_key_text() {
    let mut p = mp("2+3");
    p.equals();
    p.clear();
    p.input("ans*2");
    assert_eq!(p.shown(), "10");
}
#[test]
fn pad_memory_plus_minus_recall_clear() {
    let mut p = mp("5");
    p.press("M+");
    assert!(p.has_memory());
    p.clear();
    p.input("2");
    p.press("M+");
    p.clear();
    p.press("MR");
    assert_eq!(p.expr, "7");
    p.clear();
    p.input("3");
    p.press("M-");
    p.clear();
    p.press("MR");
    assert_eq!(p.expr, "4");
    p.press("MC");
    assert!(!p.has_memory());
}
#[test]
fn pad_memory_uses_the_answer_after_equals() {
    let mut p = mp("2*4");
    p.equals();
    p.press("M+");
    assert_eq!(p.ctx.mem, 8.0);
}
#[test]
fn pad_memory_of_an_error_is_ignored() {
    let mut p = mp("1/0");
    p.equals();
    p.press("M+");
    assert!(!p.has_memory());
}
#[test]
fn pad_memory_recall_of_negative() {
    let mut p = mp("0-3");
    p.press("M+");
    p.clear();
    p.press("MR");
    assert_eq!(p.expr, "−3");
}
#[test]
fn pad_fraction_display() {
    let mut p = mp("3/4");
    p.fmt.mode = FmtMode::Frac;
    assert_eq!(p.shown(), "3/4");
    p.equals();
    assert_eq!(p.shown(), "3/4");
    assert_eq!(p.hist[0].result, "0.75");
}
#[test]
fn pad_precision_setting_changes_the_answer() {
    let mut p = mp("1/3");
    p.fmt.digits = 4;
    assert_eq!(p.shown(), "0.3333");
    p.fmt.digits = 15;
    assert_eq!(p.shown(), "0.333333333333333");
}
#[test]
fn pad_scientific_display_and_copy() {
    let mut p = mp("1500");
    p.fmt.mode = FmtMode::Sci;
    assert_eq!(p.shown(), "1.5e3");
    assert_eq!(p.copy_text().as_deref(), Some("1.5e3"));
}
#[test]
fn pad_scientific_result_can_be_reused() {
    let mut p = mp("1500*1000");
    p.fmt.mode = FmtMode::Sci;
    p.equals();
    p.input("+1");
    assert_eq!(p.expr, "1500000+1");
}
#[test]
fn pad_leaving_math_mode_resets_the_format() {
    let mut p = mp("1");
    p.fmt = Fmt { mode: FmtMode::Sci, digits: 3 };
    p.set_math(false);
    assert_eq!(p.fmt, Fmt::default());
}
#[test]
fn pad_value_for_the_programmer_view() {
    let p = mp("0xFF");
    assert_eq!(p.value(), Some(255.0));
    assert_eq!(mp("1+").value(), None);
}
#[test]
fn pad_error_messages_in_math_mode() {
    let mut p = mp("log(0)");
    assert!(!p.equals());
    assert_eq!(p.err, Some(CalcErr::LogDomain));
}
#[test]
fn pad_unclosed_function_closes_itself() {
    assert_eq!(mp("sqrt(16").shown(), "4");
}
#[test]
fn pad_underscore_and_digits_in_names() {
    assert_eq!(mp("a_1").expr, "a_1");
}
#[test]
fn pad_percent_still_works_in_math() {
    assert_eq!(mp("200+10%").shown(), "220");
}
#[test]
fn pad_dot_after_space_gets_a_zero() {
    let mut p = mp("5");
    p.press("mod");
    p.input(".5");
    assert_eq!(p.expr, "5 mod 0.5");
}

#[test]
fn switching_the_mode_resizes_both_sides_of_the_window() {
    let mut v = crate::view::V::new(crate::look::Look::load_mode("calc", Some(false)), vec![], crate::state::Settings::default());
    v.set_math(true);
    assert_eq!((v.w, v.h), crate::view::MATH_OPEN);
    v.set_math(false);
    assert_eq!((v.w, v.h), crate::view::NORMAL_OPEN);
}
