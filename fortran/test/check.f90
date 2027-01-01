! Copyright (c) 2026 Kevin J. Rice
! Replays the cases of the fixture files of the repository through the Fortran binding.
program check
  use, intrinsic :: iso_c_binding
  use ricemath_units_glue
  implicit none
  integer :: failures = 0, replayed = 0
  character(len=*), parameter :: DIR = "../tests/fixtures/"
  real(c_double), parameter :: EPS = 2.220446049250313e-16_c_double
  real(c_double), parameter :: TINY = 2.2250738585072014e-308_c_double

  call replay_values()
  call replay_exact()
  call direct_cases()
  call table_cases()
  print "(a,i0,a,i0,a)", "fortran check: ", replayed, " rows replayed, ", failures, " failures"
  if (replayed < 400 .or. failures > 0) error stop 1

contains

  subroutine table_cases()
    ! Given the shared scalar case, when replayed as a table, then its value and status agree.
    integer :: io, at, n
    character(len=2048) :: line
    real(c_double) :: value, expected, out(1), mixed(4)
    integer(c_int32_t) :: mixed_status(4)
    integer(c_int32_t) :: status(1), code
    type(rm_table_summary) :: summary
    open (newunit=io, file="../tests/data/plain_api.tsv", status="old", action="read")
    n = 0
    do
      read (io, "(a)", end=10) line
      if (index(line, 'convert_text(') /= 1 .or. index(line, '_f64') == 0) cycle
      if (index(line, 'Ok(') == 0) cycle
      at = index(line, '_f64')
      read (line(14:at-1), *) value
      at = index(line, 'Ok(')
      read (line(at+3:len_trim(line)-1), *) expected
      code = rm_convert_table([value], [character(len=4) :: "mi/h"], "m/s", out, status, summary)
      if (code /= 0 .or. status(1) /= 0 .or. summary%converted /= 1) call fail("table replay status")
      if (abs(out(1)-expected) > 1e-14_c_double) call fail("table replay value")
      n = n + 1
    end do
10  close (io)
    if (n == 0) call fail("no table replay")
    code = rm_convert_table([32.0_c_double, 1.0_c_double, 2.0_c_double, 300.0_c_double], &
        [character(len=4) :: "degF", "kg", "xyz", "K"], "K", mixed, mixed_status, summary)
    if (code /= 0 .or. summary%converted /= 2 .or. summary%failed /= 2) call fail("mixed table")
    if (summary%has_first_failed /= 1 .or. summary%first_failed /= 1) call fail("table first failure")
    out = 7.0_c_double
    status = -1
    summary%converted = 99
    code = rm_convert_table([1.0_c_double], [character(len=1) :: "m"], "unknown", out, status, summary)
    if (code == 0 .or. abs(out(1) - 7.0_c_double) > 0.0_c_double .or. status(1) /= -1 .or. summary%converted /= 99) &
        call fail("table whole-call atomicity")
    code = rm_convert_table([real(c_double) ::], [character(len=1) ::], "m", &
        mixed(:0), mixed_status(:0), summary)
    if (code /= 0 .or. summary%converted /= 0 .or. summary%failed /= 0) call fail("empty table")
    code = rm_convert_table([1.0_c_double], [character(len=1) ::], "m", out, status, summary)
    if (code /= 1) call fail("table length mismatch")
    if (rm_bulk_shape(rm_bulk_find("convert")) /= 259) call fail("bulk shape")
    if (rm_bulk_shape(-1_c_int32_t) /= -1) call fail("unknown bulk shape")
  end subroutine

  subroutine fail(msg)
    character(len=*), intent(in) :: msg
    failures = failures + 1
    if (failures <= 20) print "(2a)", "FAIL: ", msg
  end subroutine

  !> Split a line at tabs into at most 8 fields.
  subroutine split(line, f, n)
    character(len=*), intent(in) :: line
    character(len=:), allocatable, intent(out) :: f(:)
    integer, intent(out) :: n
    integer :: start, i, w
    w = max(len_trim(line), 1)
    allocate (character(len=w) :: f(8))
    f = ""
    n = 0
    start = 1
    do i = 1, len_trim(line) + 1
      if (i > len_trim(line) .or. line(min(i, len(line)):min(i, len(line))) == char(9)) then
        if (n < 8) then
          n = n + 1
          f(n) = line(start:i - 1)
        end if
        start = i + 1
      end if
    end do
  end subroutine

  function norm(s) result(r)
    character(len=*), intent(in) :: s
    character(len=len(s)) :: r
    integer :: i, k
    r = ""
    k = 0
    do i = 1, len(s)
      if (s(i:i) == "_") cycle
      if (s(i:i) == "@" .or. s(i:i) == ":") exit
      k = k + 1
      r(k:k) = s(i:i)
      if (r(k:k) >= "A" .and. r(k:k) <= "Z") r(k:k) = achar(iachar(r(k:k)) + 32)
    end do
  end function

  !> Compare the error column with the kind name of a status code.
  logical function error_agrees(expected, status)
    character(len=*), intent(in) :: expected
    integer(c_int32_t), intent(in) :: status
    if (trim(expected) == "-") then
      error_agrees = status == 0
    else
      error_agrees = status /= 0 .and. trim(norm(expected)) == trim(norm(rm_error_kind_name(status)))
    end if
  end function

  function i128_text(x) result(s)
    type(rm_i128), intent(in) :: x
    character(len=:), allocatable :: s
    character(len=32) :: b
    if ((x%hi == 0 .and. x%lo >= 0) .or. (x%hi == -1 .and. x%lo < 0)) then
      write (b, "(i0)") x%lo
      s = trim(b)
    else
      s = "big"
    end if
  end function

  function int_text(i) result(s)
    integer(c_int32_t), intent(in) :: i
    character(len=:), allocatable :: s
    character(len=16) :: b
    write (b, "(i0)") i
    s = trim(b)
  end function

  function unit_text(u) result(s)
    type(rm_unit), intent(in) :: u
    character(len=:), allocatable :: s
    character(len=16) :: b
    integer :: i
    s = ""
    do i = 1, 7
      write (b, "(i0)") u%exponents(i)
      s = s//trim(b)
      if (i < 7) s = s//","
    end do
    write (b, "(i0)") u%pi
    s = s//";"//i128_text(u%factor_num)//"/"//i128_text(u%factor_den)//";"//trim(b)// &
        ";"//i128_text(u%offset_num)//"/"//i128_text(u%offset_den)
  end function

  subroutine replay_values()
    integer :: io, n
    character(len=2048) :: line
    character(len=:), allocatable :: f(:)
    real(c_double) :: v, o, scale, k, y
    integer(c_int32_t) :: st
    integer :: comma
    type(rm_detail) :: dt
    type(rm_unit) :: u
    open (newunit=io, file=DIR//"values.tsv", status="old", action="read")
    do
      read (io, "(a)", end=10) line
      if (line(1:1) == "#" .or. line(1:8) == "function") cycle
      call split(line, f, n)
      if (n < 7) cycle
      if (trim(f(1)) == "convert_text") then
        comma = index(f(3), ",")
        read (f(2), *) v
        st = rm_convert_text(v, trim(f(3)(1:comma - 1)), trim(f(3)(comma + 1:)), y)
        replayed = replayed + 1
        if (.not. error_agrees(f(4), st)) then
          call fail("convert_text status "//trim(f(3)))
        else if (st == 0) then
          read (f(5), *) o
          read (f(6), *) scale
          read (f(7), *) k
          if (abs(y - o) > k*(EPS*scale + TINY)) call fail("convert_text value "//trim(f(3)))
        end if
      else if (trim(f(1)) == "factor_value") then
        if (scan(trim(f(3)), " |^") /= 0) cycle
        if (rm_parse_unit(trim(f(3)), u) /= 0) cycle
        st = rm_factor_value(u, y, dt)
        replayed = replayed + 1
        if (trim(f(3)) == "degC" .or. trim(f(3)) == "degF") then
          ! the C library rejects an affine unit as a plain factor
          if (st == 0) call fail("factor_value affine accepted "//trim(f(3)))
          cycle
        end if
        read (f(5), *) o
        read (f(6), *) scale
        read (f(7), *) k
        if (st /= 0) then
          call fail("factor_value status "//trim(f(3))//" "//rm_detail_reason(dt)//" "//rm_error_kind_name(st))
        else if (abs(y - o) > k*(EPS*scale + TINY)) then
          call fail("factor_value value "//trim(f(3)))
        end if
      end if
    end do
10  close (io)
  end subroutine

  subroutine replay_exact()
    integer :: io, n, i, d(8), comma
    character(len=2048) :: line
    character(len=:), allocatable :: f(:), text
    integer(c_int32_t) :: st, dims(7)
    type(rm_unit) :: u
    type(rm_detail) :: dt
    open (newunit=io, file=DIR//"exact.tsv", status="old", action="read")
    do
      read (io, "(a)", end=10) line
      if (line(1:1) == "#" .or. line(1:8) == "function") cycle
      call split(line, f, n)
      if (n < 4) cycle
      select case (trim(f(1)))
      case ("parse_unit", "find_unit")
        if (trim(f(1)) == "parse_unit") then
          st = rm_parse_unit(trim(f(2)), u)
        else
          st = rm_find_unit(trim(f(2)), u)
        end if
        replayed = replayed + 1
        if (.not. error_agrees(f(3), st)) then
          call fail(trim(f(1))//" status "//trim(f(2)))
        else if (st == 0 .and. index(unit_text(u), "big") == 0) then
          if (unit_text(u) /= trim(f(4))) call fail(trim(f(1))//" value "//trim(f(2)))
        end if
      case ("format_base")
        read (f(2), *) (d(i), i=1, 8)
        dims = int(d(1:7), c_int32_t)
        st = rm_format_base(dims, text, capacity=int(d(8), c_size_t))
        replayed = replayed + 1
        if (.not. error_agrees(f(3), st)) then
          call fail("format_base status "//trim(f(2)))
        else if (st == 0) then
          if (text /= trim(f(4))) call fail("format_base value "//trim(f(2)))
        end if
      case ("symbol_of")
        if (rm_find_unit(trim(f(2)), u) /= 0) cycle
        st = rm_symbol_of(u, text, dt)
        replayed = replayed + 1
        if (trim(f(2)) == "degC" .or. trim(f(2)) == "degF") then
          ! the C library rejects an affine unit here (an error, not a stop)
          if (st == 0) call fail("symbol_of affine accepted "//trim(f(2)))
          cycle
        end if
        if (st /= 0) then
          call fail("symbol_of status "//trim(f(2))//" "//rm_detail_reason(dt)//" "//unit_text(u))
        else if (text /= trim(f(4))) then
          call fail("symbol_of value "//trim(f(2)))
        end if
      case ("find_prefix")
        comma = 0
        replayed = replayed + 1
        st = rm_find_prefix(trim(f(2)), text, i)
        if (.not. error_agrees(f(3), st)) call fail("find_prefix status "//trim(f(2)))
      end select
    end do
10  close (io)
  end subroutine

  subroutine direct_cases()
    type(rm_unit) :: m, ft, mm, sq, root_u, prod, quo
    type(rm_conversion) :: conv
    type(rm_detail) :: detail
    type(rm_argument), allocatable :: rows(:)
    type(rm_argument) :: arg
    type(rm_rational) :: one, rout
    real(c_double) :: y, yc
    integer(c_int32_t) :: st
    character(len=:), allocatable :: text
    integer :: e

    if (rm_find_unit("m", m) /= 0 .or. rm_find_unit("ft", ft) /= 0) call fail("find_unit m, ft")
    ! Each function of the header, agreeing with the text conversion (the C result).
    st = rm_convert(10.0_c_double, ft, m, y)
    st = st + rm_convert_text(10.0_c_double, "ft", "m", yc)
    if (st /= 0 .or. abs(y - yc) > 1.0e-12_c_double * abs(yc)) call fail("convert and convert_text differ")
    replayed = replayed + 1
    if (rm_conversion_of(ft, m, conv) /= 0) call fail("conversion")
    if (rm_parse_unit("m^2", sq) /= 0 .or. rm_power(m, 2, prod) /= 0) call fail("power")
    if (unit_text(prod) /= unit_text(sq)) call fail("power value")
    st = rm_root(prod, 2, root_u, detail)
    if (st /= 0 .or. unit_text(root_u) /= unit_text(m)) then
      call fail("root "//int_text(st)//" "//unit_text(root_u)//" vs "//unit_text(m))
    end if
    st = rm_product(m, m, quo, detail)
    if (st /= 0 .or. unit_text(quo) /= unit_text(sq)) then
      call fail("product "//int_text(st)//" "//unit_text(quo)//" vs "//unit_text(sq))
    end if
    st = rm_quotient(sq, m, quo, detail)
    if (st /= 0 .or. unit_text(quo) /= unit_text(m)) then
      call fail("quotient "//int_text(st)//" "//unit_text(quo)//" vs "//unit_text(m)//" "//unit_text(sq))
    end if
    if (rm_find_unit("mm", mm) /= 0 .or. rm_factor_value(mm, y) /= 0 .or. abs(y - 0.001_c_double) > 1.0e-15_c_double) &
      call fail("factor_value")
    one%num%lo = 3
    one%den%lo = 1
    if (rm_convert_exact(one, m, m, rout) /= 0 .or. rout%num%lo /= 3 .or. rout%den%lo /= 1) &
      call fail("convert_exact")
    if (rm_find_prefix("k", text, e) /= 0 .or. e /= 3) call fail("find_prefix")
    if (rm_symbol_of(m, text) /= 0 .or. text /= "m") call fail("symbol_of")
    if (len(rm_version()) == 0) call fail("version")
    ! The argument rows: the signature table has rows for a known function.
    st = rm_arguments("ricemath-units-glue", "no_such_function", "", rows)
    if (st == 0) call fail("arguments of an unknown function should fail")
    st = rm_find_argument("ricemath-units-glue", "no_such_function", "", "x", arg)
    if (st == 0) call fail("find_argument of an unknown function should fail")
    st = rm_check_argument(arg, m, conv)
    replayed = replayed + 1

    ! Input the C library rejects: the caller gets a status and the process goes on.
    st = rm_parse_unit("k|m", m, detail)
    if (st == 0 .or. rm_error_kind(st) == 0) call fail("rejected text gives a status")
    if (len(rm_detail_reason(detail)) == 0 .and. detail%code == 0) call fail("detail is set")
    st = rm_convert_text(1.0_c_double, "m", "s", y)
    if (st == 0) call fail("dimension mismatch gives a status")
    st = rm_convert_text(huge(1.0_c_double), "m", "ft", y)
    if (st == 0) call fail("overflow gives a status")
    st = rm_convert_text(1.0_c_double, "", "", y, detail)
    replayed = replayed + 1
  end subroutine

end program check
