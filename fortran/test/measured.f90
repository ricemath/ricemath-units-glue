! Copyright (c) 2026 Kevin J. Rice
! Replays the measured rows of the Rust library (RICEMATH_UNITS_GLUE_MEASURED names measured_results.tsv)
! through the rm_measured overload of rm_convert_text, and checks the edge cases.
program measured
  use, intrinsic :: iso_c_binding
  use ricemath_units_glue
  implicit none
  integer :: failures = 0, replayed = 0

  call replay()
  call edges()
  print "(a,i0,a,i0,a)", "fortran measured: ", replayed, " rows replayed, ", failures, " failures"
  if (replayed < 1000 .or. failures > 0) error stop 1

contains

  subroutine fail(msg)
    character(len=*), intent(in) :: msg
    failures = failures + 1
    if (failures <= 20) print "(2a)", "FAIL: ", msg
  end subroutine

  !> The double of 16 hex digits.
  function number(hex) result(x)
    character(len=*), intent(in) :: hex
    real(c_double) :: x
    integer(c_int64_t) :: bits
    read (hex, "(z16)") bits
    x = transfer(bits, x)
  end function

  !> Equal bits of two doubles.
  logical function same(a, b)
    real(c_double), intent(in) :: a, b
    same = transfer(a, 0_c_int64_t) == transfer(b, 0_c_int64_t)
  end function

  !> Split a line at tabs into 8 fields of 64 characters.
  subroutine split(line, f)
    character(len=*), intent(in) :: line
    character(len=64), intent(out) :: f(8)
    integer :: start, stop, n
    f = ""
    n = 0
    start = 1
    do while (n < 8 .and. start <= len_trim(line) + 1)
      stop = index(line(start:), char(9))
      n = n + 1
      if (stop == 0) then
        f(n) = line(start:len_trim(line))
        exit
      end if
      f(n) = line(start:start + stop - 2)
      start = start + stop
    end do
  end subroutine

  !> The text of a C field name.
  function field_of(d) result(s)
    type(rm_detail), intent(in) :: d
    character(len=:), allocatable :: s
    integer :: i
    s = ""
    do i = 1, size(d%field)
      if (d%field(i) == c_null_char) exit
      s = s//d%field(i)
    end do
  end function

  !> The conversion is rejected as invalid input that names std_dev.
  logical function names_std_dev(v, s, from, to)
    real(c_double), intent(in) :: v, s
    character(len=*), intent(in) :: from, to
    type(rm_measured) :: out
    type(rm_detail) :: d
    integer(c_int32_t) :: st
    st = rm_convert_text(rm_measured(v, s), from, to, out, d)
    ! Kind 1 is invalid input (the low byte of the status).
    names_std_dev = iand(st, 255_c_int32_t) == 1_c_int32_t .and. field_of(d) == "std_dev"
  end function

  subroutine replay()
    integer :: io, ios, total
    character(len=2048) :: line
    character(len=64) :: f(8)
    character(len=:), allocatable :: from, to
    type(rm_measured) :: out
    integer(c_int32_t) :: st
    character(len=4096) :: name
    call get_environment_variable("RICEMATH_UNITS_GLUE_MEASURED", name)
    if (len_trim(name) == 0) error stop "RICEMATH_UNITS_GLUE_MEASURED is not set"
    open (newunit=io, file=trim(name), status="old", action="read")
    total = 0
    do
      read (io, "(a)", iostat=ios) line
      if (ios /= 0) exit
      call split(line, f)
      if (f(1)(1:3) == "END") then
        read (f(1)(5:), *) total
        exit
      end if
      from = trim(f(2))
      to = trim(f(3))
      replayed = replayed + 1
      if (trim(f(6)) == "ok") then
        st = rm_convert_text(rm_measured(number(f(4)), number(f(5))), from, to, out)
        if (st /= 0) then
          call fail("status "//trim(line))
        else if (.not. same(out%value, number(f(7))) .or. .not. same(out%std_dev, number(f(8)))) then
          call fail("bits "//trim(line))
        end if
      else if (.not. names_std_dev(number(f(4)), number(f(5)), from, to)) then
        call fail("error "//trim(line))
      end if
    end do
    close (io)
    if (total /= replayed) call fail("END line count")
  end subroutine

  subroutine edges()
    type(rm_measured) :: out
    real(c_double) :: plain, bad(3)
    integer(c_int32_t) :: st
    integer :: i
    st = rm_convert_text(2.5_c_double, "km", "m", plain)
    st = st + rm_convert_text(rm_measured(2.5_c_double, 0.0_c_double), "km", "m", out)
    if (st /= 0 .or. .not. same(out%std_dev, 0.0_c_double) .or. .not. same(out%value, plain)) call fail("std_dev 0 is exact")
    st = rm_convert_text(rm_measured(32.0_c_double, 1.8_c_double), "degF", "degC", out)
    if (st /= 0 .or. .not. same(out%value, 0.0_c_double) .or. abs(out%std_dev - 1.0_c_double) > 1.0e-12_c_double) then
      call fail("temperature difference has no offset")
    end if
    bad(1) = -1.0_c_double
    bad(2) = transfer(int(z"7FF0000000000000", c_int64_t), bad(2))
    bad(3) = transfer(int(z"7FF8000000000000", c_int64_t), bad(3))
    do i = 1, 3
      if (.not. names_std_dev(1.0_c_double, bad(i), "m", "km")) call fail("bad std_dev")
    end do
  end subroutine
end program
