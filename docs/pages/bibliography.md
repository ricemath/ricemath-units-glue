# Sources and methods

<!-- Written by tools/bibliography.py --write. Do not edit by hand. -->

Each work below is listed with the functions that use it and with its read state.

## bipm2019

Bureau International des Poids et Mesures (2019). The International System of Units (SI Brochure).

- `find_prefix`: constants, locator missing; not read
- `find_unit`: constants, locator missing; not read
- `symbol_of`: constants, locator missing; not read
- Checked: no

## jcgm2008

Joint Committee for Guides in Metrology (2008). Evaluation of measurement data: Guide to the expression of uncertainty in measurement, JCGM 100:2008.

- `Converter::apply_u`: formula, locator missing; not read
- Checked: no

## thompson2008

Thompson, A.; Taylor, B. N. (2008). Guide for the Use of the International System of Units (SI), NIST Special Publication 811.

- `conversion`: constants, locator Sec. 4.2.1.1 (T0 = 273.15 K, printed pp. 5-6); Appendix B.8, printed p. 48 (degree Celsius, degree Fahrenheit, degree Rankine entries); read directly
- `convert`: constants, locator Sec. 4.2.1.1 (T0 = 273.15 K, printed pp. 5-6); Appendix B.8, printed p. 48 (degree Celsius, degree Fahrenheit, degree Rankine entries); read directly
- `convert_exact`: constants, locator Sec. 4.2.1.1 (T0 = 273.15 K, printed pp. 5-6); Appendix B.8, printed p. 48 (degree Celsius, degree Fahrenheit, degree Rankine entries); read directly
- `converter`: constants, locator Sec. 4.2.1.1 (T0 = 273.15 K, printed pp. 5-6); Appendix B.8, printed p. 48 (degree Celsius, degree Fahrenheit, degree Rankine entries); read directly
- `find_unit`: constants, locator missing; not read
- Checked: document read 2026-12-26 (SHA-256 788dd8f0bcb0ec06e40c300690266742532a7e760a93be57764b77ed0ef3482f)

## Gaps

- `Converter::apply_u`: propagation of uncertainty (JCGM 100:2008) was not read
- `convert_text_u`: propagation of uncertainty (JCGM 100:2008) was not read
- `convert_u`: propagation of uncertainty (JCGM 100:2008) was not read
- `factor_value`: the rounding of the float value has no source that was read
- `find_prefix`: the prefix table comes from the SI Brochure; no source text was read
- `find_unit`: the unit and prefix table comes from the SI Brochure and NIST SP 811; no source text was read
- `symbol_of`: the symbols of the table come from the SI Brochure and NIST SP 811; no source text was read
