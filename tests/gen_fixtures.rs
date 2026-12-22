//! Regression tests for the generator's numeric route X expression evaluator.
use std::process::Command;

const EXPRESSIONS: &str = r#"
import ast
import operator
from fractions import Fraction
from types import SimpleNamespace
import pathlib
import re
import struct
import sys

# Load only numeric helpers: this neither imports oracle packages nor generates files.
tree = ast.parse(pathlib.Path('tools/oracle/gen_fixtures.py').read_text())
selected = []
for node in tree.body:
    if isinstance(node, ast.FunctionDef) and node.name in ('x_expression', 'x_text', 'x_spec', 'signature_lookup', 'x_convert', 'rtext'):
        selected.append(node)
    elif isinstance(node, ast.Assign) and any(
        isinstance(target, ast.Name) and target.id in ('X_BINARY', 'X_UNARY', 'CONVERSION_TEXT')
        for target in node.targets
    ):
        selected.append(node)
namespace = dict(ast=ast, operator=operator, re=re, Fr=Fraction)
exec(compile(ast.Module(body=selected, type_ignores=[]), '<numeric helpers>', 'exec'), namespace)

if sys.argv[1] == 'arithmetic':
    # Given exact conversion parts, shared formatting preserves the prior rational text.
    for ratio, pi, zero in [
        (Fraction(1, 3), -2, Fraction(-45967, 100)),
        (Fraction(5, 9), 0, Fraction(0)),
        (Fraction(2**126, 3), 4, Fraction(27315, 100)),
    ]:
        expected = f"{namespace['rtext'](ratio)};{pi};{namespace['rtext'](zero)}"
        assert namespace['CONVERSION_TEXT'].format(ratio, pi, zero) == expected
    env = dict(v0=0.3048, v1=0.45359237, v2=9.80665)
    expressions = [
        'v0', '1', '-0.0', '+v0', '-v0**2', '(-v0)**2',
        'v0**-2', 'v0/v1*v2', 'v0/(v1*v2)', '(v0/v1)*v2',
        'v0**2**3', '(v0**2)**3', 'v0**(1/3)',
        '(2**53+1)-2**53', '1e300*1e-300/v0', 'v0+v1-v2',
    ]
    for expression in expressions:
        expected = eval(expression, {'__builtins__': {}}, env)
        actual = namespace['x_expression'](ast.parse(expression, mode='eval').body, env)
        assert type(actual) is type(expected), expression
        assert struct.pack('>d', float(actual)) == struct.pack('>d', float(expected)), expression

    factors = dict(m=1.0, ft=0.3048, lb=0.45359237, s=1.0, um=1e-6, deg=0.017453292519943295)
    namespace['x_symbol'] = factors.get
    for text, expected in [
        ('ft/lb/s', factors['ft']/factors['lb']/factors['s']),
        (' \tft/lb/s \t', factors['ft']/factors['lb']/factors['s']),
        ('(ft/lb)*s', (factors['ft']/factors['lb'])*factors['s']),
        ('m/(ft/s)', factors['m']/(factors['ft']/factors['s'])),
        ('ft^-02', factors['ft']**-2),
        ('deg^2', factors['deg']**2),
        ('um/ft', factors['um']/factors['ft']),
        ('1', 1.0),
    ]:
        actual = namespace['x_text'](text)
        assert struct.pack('>d', actual) == struct.pack('>d', expected), text
    assert namespace['x_text']('unknown') is None
    assert namespace['x_spec']('m s^-2') == factors['m']*factors['s']**(-2)
    assert namespace['x_spec']('u|m') == factors['um']
    assert namespace['x_spec']('invalid?') is None

    # Given signature rows, lookup preserves crate/function/variant error precedence.
    namespace['fo'] = SimpleNamespace(OracleError=ValueError)
    rows = [['crate', 'function', 'variant']]
    triples = {('crate', 'function', 'variant'): rows}
    assert namespace['signature_lookup'](('crate', 'function', 'variant'), rows, triples) is rows
    for key, expected in [
        (('missing', 'missing', 'missing'), 'InvalidInput:krate'),
        (('crate', 'missing', 'missing'), 'InvalidInput:function'),
        (('crate', 'function', 'missing'), 'InvalidInput:variant'),
    ]:
        try:
            namespace['signature_lookup'](key, rows, triples)
        except ValueError as error:
            assert str(error) == expected
        else:
            raise AssertionError(key)

    # Given equivalent spec/text conversions, the shared path preserves numeric bits.
    import contextlib
    import math
    namespace.update(np=SimpleNamespace(float64=float, errstate=contextlib.nullcontext),
                     math=math, X_TEMP={})
    namespace['np'].errstate = lambda **kwargs: contextlib.nullcontext()
    for text in (False, True):
        a, b = (' ft ', 'm ') if text else ('ft', 'm')
        actual = namespace['x_convert'](a, b, 2.5, text=text)
        assert struct.pack('>d', actual) == struct.pack('>d', 2.5*factors['ft']/factors['m'])
        assert namespace['x_convert']('unknown', 'm', 1.0, text=text) is None
        assert namespace['x_convert']('m', 'ft', 1.7e308, text=text) is None
else:
    for expression in [
        'f()', 'v0.real', '[1]', '(1, 2)', '1//2', '1%2',
        'True', 'False', 'None', '...', '1j', '"1"',
    ]:
        try:
            namespace['x_expression'](ast.parse(expression, mode='eval').body, {})
        except ValueError as error:
            assert str(error) == 'unsupported route X expression'
        else:
            raise AssertionError(expression)
"#;

/// True when `python3` cannot start: the test then prints a SKIP reason and returns.
fn python3_missing() -> bool {
    let missing = std::process::Command::new("python3")
        .arg("--version")
        .output()
        .is_err();
    if missing {
        eprintln!("SKIP: python3 cannot start");
    }
    missing
}

#[test]
fn route_x_preserves_arithmetic_and_rejects_executable_syntax() {
    if python3_missing() {
        return;
    }
    // Given numeric or executable syntax, when route X evaluates it, then preserve bits or reject it.
    for mode in ["arithmetic", "reject"] {
        let output = Command::new("python3")
            .args(["-I", "-c", EXPRESSIONS, mode])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
