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

- `conversion`: constants, locator missing; not read
- `convert`: constants, locator missing; not read
- `convert_exact`: constants, locator missing; not read
- `converter`: constants, locator missing; not read
- `find_unit`: constants, locator missing; not read
- Checked: no

## Gaps

- `Converter::apply_u`: propagation of uncertainty (JCGM 100:2008) was not read
- `check_argument`: same method as conversion; NIST SP 811 was not read
- `conversion`: the zero points and factors come from NIST SP 811 and the SI Brochure; no source text was read
- `convert`: the conversion factors and zero points come from NIST SP 811; no source text was read
- `convert_exact`: the conversion factors and zero points come from NIST SP 811; no source text was read
- `convert_slice`: same method as converter; NIST SP 811 was not read
- `convert_text`: same method as convert; NIST SP 811 was not read
- `convert_text_u`: propagation of uncertainty (JCGM 100:2008) was not read
- `convert_u`: propagation of uncertainty (JCGM 100:2008) was not read
- `converter`: depends on conversion; NIST SP 811 was not read
- `factor_value`: the rounding of the float value has no source that was read
- `find_prefix`: the prefix table comes from the SI Brochure; no source text was read
- `find_unit`: the unit and prefix table comes from the SI Brochure and NIST SP 811; no source text was read
- `symbol_of`: the symbols of the table come from the SI Brochure and NIST SP 811; no source text was read
