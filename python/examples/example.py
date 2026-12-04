#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Print the same unit operations and error details as the C99 example."""

import sys

import ricemath_units_glue as glue

foot = glue.find_unit("ft")
sys.stdout.write(f"foot factor: {foot.value:.15g}\n")
force = glue.parse_unit("kg*m/s^2")
sys.stdout.write(f"force factor: {force.value:.15g}\n")
area = glue.power(foot, 2)
sys.stdout.write(f"square foot factor: {area.value:.15g}\n")
metre = glue.find_unit("m")
sys.stdout.write(f"3 ft in m: {glue.convert(3.0, foot, metre):.15g}\n")
sys.stdout.write(f"32 degF in degC (f32): {glue.convert_text_f32(32.0, 'degF', 'degC'):.6g}\n")
try:
    glue.root(foot, 0)
except glue.InvalidInputError as error:
    sys.stdout.write(
        f"root error: code={error.status} kind={int(error.kind)} name={error.kind_name} "
        f"position={error.position} field={error.name} reason={error.reason}\n",
    )
else:
    sys.exit("root unexpectedly succeeded")
