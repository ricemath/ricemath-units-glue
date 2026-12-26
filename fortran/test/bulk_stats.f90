! Copyright (c) 2026 Kevin J. Rice
! Bulk call statistics: the library makes them in the same pass; a second pass over the stored
! results is the reference, as in the Rust test of the library.
program bulk_stats
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use ricemath_units_glue
  implicit none
  integer :: failures = 0, i
  real(c_double) :: v(10), r(10), vw(10), rw(10), one(1), r1(1), z(1), good(10), m, sd
  integer(c_int32_t) :: st(10), s1(1), c, stw(10)
  integer :: n
  type(rm_statistics) :: s, a, b, w, e, o, f, plain

  z = 0.0_c_double
  v = [1.0_c_double, 4.0_c_double, 0.0_c_double, 2.5_c_double, 9.0_c_double, 0.0_c_double, &
       7.0_c_double, 3.0_c_double, 8.0_c_double, 0.5_c_double]
  v(3) = ieee_value(v(3), ieee_quiet_nan)
  v(6) = ieee_value(v(6), ieee_quiet_nan)
  ! Given the reference rows, when the statistics are asked for, then they equal a second pass.
  c = rm_bulk_convert(v, z, z, r, st, s, summary=.true., limits=[2.0_c_double, 8.0_c_double], &
                      histogram=[0.0_c_double, 10.0_c_double, 5.0_c_double])
  if (c /= 0) call fail("call code")
  good = 0.0_c_double
  n = 0
  do i = 1, 10
    if (st(i) == 0) then
      n = n + 1
      good(n) = r(i)
    end if
  end do
  m = sum(good(1:n)) / real(n, c_double)
  sd = sqrt(sum((good(1:n) - m)**2) / real(n - 1, c_double))
  if (s%count /= n .or. s%failed /= 10 - n) call fail("counts")
  if (abs(s%mean - m) > 1.0e-12_c_double .or. abs(s%std_dev - sd) > 1.0e-12_c_double) call fail("mean, std_dev")
  if (.not. same(s%min_value, minval(good(1:n))) .or. .not. same(s%max_value, maxval(good(1:n)))) call fail("min, max")
  if (s%min_row /= 9 .or. s%max_row /= 4) call fail("rows of min and max")
  if (s%limit(1)%below /= count(good(1:n) < 2.0_c_double) .or. &
      s%limit(2)%at_or_above /= count(good(1:n) >= 8.0_c_double)) call fail("limits")
  do i = 0, 4
    if (s%counts(i + 1) /= count(good(1:n) >= 2.0_c_double * i .and. good(1:n) < 2.0_c_double * i + 2.0_c_double)) &
      call fail("histogram")
  end do
  ! Given no statistics argument, when the call runs, then it works as before (same bits).
  c = rm_bulk_convert(v, z, z, rw, stw)
  if (c /= 0 .or. any(stw /= st)) call fail("plain call")
  if (any(transfer(rw, [0_c_int64_t]) /= transfer(r, [0_c_int64_t]) .and. stw == 0)) call fail("plain bits")
  ! Given two parts, when merged, then the result equals the statistics of the joined input.
  c = rm_bulk_convert(v(1:4), z, z, r(1:4), st(1:4), a, summary=.true., limits=[3.0_c_double])
  c = rm_bulk_convert(v(5:10), z, z, r(5:10), st(5:10), b, summary=.true., limits=[3.0_c_double], &
                      first_row=4_c_int64_t)
  c = rm_bulk_convert(v, z, z, rw, stw, w, summary=.true., limits=[3.0_c_double])
  if (rm_stats_merge(a, b) /= 0) call fail("merge")
  if (a%count /= w%count .or. a%failed /= w%failed .or. a%min_row /= w%min_row .or. a%max_row /= w%max_row &
      .or. .not. same(a%min_value, w%min_value) .or. .not. same(a%max_value, w%max_value)) call fail("merged fields")
  if (abs(a%mean - w%mean) > 1.0e-12_c_double .or. abs(a%std_dev - w%std_dev) > 1.0e-12_c_double) call fail("merged mean")
  if (any(a%limit(1:1)%below /= w%limit(1:1)%below) .or. any(a%limit(1:1)%at_or_above /= w%limit(1:1)%at_or_above)) &
    call fail("merged limits")
  c = rm_bulk_convert(v, z, z, rw, stw, f, summary=.true., limits=[4.0_c_double])
  if (rm_stats_merge(a, f) == 0) call fail("parts with other limits must not merge")
  ! Given an empty input or one element, then the result agrees with the Rust edge cases.
  c = rm_bulk_convert(v(1:0), z, z, r(1:0), st(1:0), e, summary=.true.)
  if (c /= 0 .or. e%count /= 0 .or. e%failed /= 0 .or. e%has_mean .or. e%has_std_dev .or. e%has_extremes) &
    call fail("empty input")
  one = 5.0_c_double
  c = rm_bulk_convert(one, z, z, r1, s1, o, summary=.true.)
  if (o%count /= 1 .or. .not. same(o%mean, 5.0_c_double) .or. o%min_row /= 0 .or. o%has_std_dev .or. .not. o%has_mean) &
    call fail("one element")
  one = ieee_value(one(1), ieee_quiet_nan)
  c = rm_bulk_convert(one, z, z, r1, s1, plain, summary=.true.)
  if (plain%count /= 0 .or. plain%failed /= 1 .or. plain%has_mean) call fail("one failed row")
  vw = 0.0_c_double
  c = rm_bulk_convert(vw, z, z, rw, stw, w, histogram=[0.0_c_double, 1.0_c_double, 0.0_c_double])
  if (c == 0) call fail("zero bins")
  print "(a,i0,a)", "fortran bulk statistics: ", failures, " failures"
  if (failures > 0) error stop 1

contains
  logical function same(x, y)
    real(c_double), intent(in) :: x, y
    same = transfer(x, 0_c_int64_t) == transfer(y, 0_c_int64_t)
  end function
  subroutine fail(msg)
    character(len=*), intent(in) :: msg
    failures = failures + 1
    print "(2a)", "FAIL: ", msg
  end subroutine
end program
