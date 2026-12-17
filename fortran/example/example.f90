! Copyright (c) 2026 Kevin J. Rice
program example
  use, intrinsic :: iso_c_binding
  use ricemath_units_glue
  implicit none
  real(c_double) :: pascals
  integer(c_int32_t) :: status
  type(rm_detail) :: detail

  status = rm_convert_text(1.0_c_double, "psi", "Pa", pascals, detail)
  if (status == 0) print "(a,f0.3,a)", "1 psi = ", pascals, " Pa"

  status = rm_convert_text(1.0_c_double, "m", "s", pascals, detail)
  if (status /= 0) print "(2a)", "error: ", rm_error_kind_name(status)
end program example
