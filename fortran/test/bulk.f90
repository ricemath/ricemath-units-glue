! Copyright (c) 2026 Kevin J. Rice
! Bulk calls: one call of the C library for a whole column.
program bulk
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use ricemath_units_glue
  implicit none
  integer :: failures = 0, i
  real(c_double) :: v(4), r(4), r2(4), one(1), r1(1)
  real(c_double) :: zero4(4), one4(4)
  real(c_double), allocatable :: e(:), er(:)
  integer(c_int32_t) :: st(4), st2(4), s1(1), c
  integer(c_int32_t), allocatable :: es(:)

  v = [1.0_c_double, 2.0_c_double, 3.0_c_double, 4.0_c_double]
  v(3) = ieee_value(v(3), ieee_quiet_nan)
  ! a bad row: its status is 1 (same code as the C call), the good rows equal the call on one row
  c = rm_bulk_convert(v, [1.0_c_double], [2.0_c_double], r, st)
  if (c /= 0) call fail("call code")
  if (st(3) /= 1 .or. .not. ieee_is_nan(r(3))) call fail("bad row")
  if (any(st([1, 2, 4]) /= 0)) call fail("good rows")
  do i = 1, 4
    if (i == 3) cycle
    one = v(i)
    c = rm_bulk_convert(one, [1.0_c_double], [2.0_c_double], r1, s1)
    if (.not. same(r1(1), r(i))) call fail("row differs from the call on one row")
  end do
  ! a constant input equals a repeated column
  zero4 = 1.0_c_double
  one4 = 2.0_c_double
  c = rm_bulk_convert(v, zero4, one4, r2, st2)
  if (any(st2 /= st) .or. .not. all([(same(r2(i), r(i)), i=1, 4)] .or. [.false., .false., .true., .false.])) call fail("constant input")
  ! an empty column: no row, code 0
  allocate (e(0), er(0), es(0))
  c = rm_bulk_convert(e, [1.0_c_double], [2.0_c_double], er, es)
  if (c /= 0) call fail("empty column")
  ! columns of different length: code -4, as in C
  c = rm_bulk_convert(v, [1.0_c_double, 1.0_c_double, 1.0_c_double], one4, r2, st2)
  if (c /= -4) call fail("different length")
  ! an unknown unit index: status 4
  c = rm_bulk_convert(v, [1.0e9_c_double], [1.0_c_double], r2, st2)
  if (any(st2([1, 2, 4]) /= 4)) call fail("unknown unit")
  if (rm_bulk_find("convert_u") /= 1 .or. rm_bulk_find("nothing") >= 0) call fail("find")
  print "(a,i0,a)", "fortran bulk: ", failures, " failures"
  if (failures > 0) error stop 1

contains
  logical function same(a, b)
    real(c_double), intent(in) :: a, b
    same = transfer(a, 0_c_int64_t) == transfer(b, 0_c_int64_t)
  end function
  subroutine fail(msg)
    character(len=*), intent(in) :: msg
    failures = failures + 1
    print "(2a)", "FAIL: ", msg
  end subroutine
end program
