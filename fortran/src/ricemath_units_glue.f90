! Copyright (c) 2026 Kevin J. Rice
! Fortran binding of the C library of capi/ (header capi/include/ricemath_unitsglue.h).
module ricemath_units_glue
  use, intrinsic :: iso_c_binding
  implicit none
  private

  type, bind(c), public :: rm_i128
    integer(c_int64_t) :: lo = 0
    integer(c_int64_t) :: hi = 0
  end type
  type, bind(c), public :: rm_unit
    integer(c_int32_t) :: exponents(7) = 0
    integer(c_int32_t) :: pi = 0
    type(rm_i128) :: factor_num, factor_den, offset_num, offset_den
    real(c_double) :: value = 0
  end type
  type, bind(c), public :: rm_detail
    integer(c_int32_t) :: code = 0
    integer(c_int32_t) :: set = 0
    integer(c_int64_t) :: expected = 0, found = 0, index = 0
    real(c_double) :: expected_value = 0, found_value = 0
    character(kind=c_char) :: field(32) = c_null_char
    character(kind=c_char) :: reason(128) = c_null_char
  end type
  !> A value with its standard deviation, in the unit of the value (0 means exact).
  type, bind(c), public :: rm_measured
    real(c_double) :: value = 0
    real(c_double) :: std_dev = 0
  end type
  type, bind(c), public :: rm_text
    type(c_ptr) :: ptr = c_null_ptr
    integer(c_size_t) :: len = 0
  end type
  type, bind(c), public :: rm_rational
    type(rm_i128) :: num, den
  end type
  type, bind(c), public :: rm_conversion
    type(rm_rational) :: ratio
    integer(c_int32_t) :: pi = 0
    type(rm_rational) :: zero
  end type
  type, bind(c) :: rm_prefix_c
    type(rm_text) :: symbol, name
    integer(c_int32_t) :: exponent = 0
  end type
  type, bind(c), public :: rm_argument
    type(rm_text) :: krate, function, variant, name, stated, expression
    integer(c_int32_t) :: role = 0
    type(rm_unit) :: unit
  end type

  interface
    integer(c_int32_t) function c_product(a, b, out, d) bind(c, name="rm_unitsglue_product")
      import
      type(rm_unit), intent(in) :: a, b
      type(rm_unit), intent(out) :: out
      type(rm_detail), intent(out) :: d
    end function
    integer(c_int32_t) function c_quotient(a, b, out, d) bind(c, name="rm_unitsglue_quotient")
      import
      type(rm_unit), intent(in) :: a, b
      type(rm_unit), intent(out) :: out
      type(rm_detail), intent(out) :: d
    end function
    integer(c_int32_t) function c_power(u, k, out, d) bind(c, name="rm_unitsglue_power")
      import
      type(rm_unit), intent(in) :: u
      integer(c_int32_t), value :: k
      type(rm_unit), intent(out) :: out
      type(rm_detail), intent(out) :: d
    end function
    integer(c_int32_t) function c_root(u, n, out, d) bind(c, name="rm_unitsglue_root")
      import
      type(rm_unit), intent(in) :: u
      integer(c_int32_t), value :: n
      type(rm_unit), intent(out) :: out
      type(rm_detail), intent(out) :: d
    end function
    integer(c_int32_t) function c_factor_value(u, out, d) bind(c, name="rm_unitsglue_factor_value")
      import
      type(rm_unit), intent(in) :: u
      real(c_double), intent(out) :: out
      type(rm_detail), intent(out) :: d
    end function
    integer(c_int32_t) function c_conversion(a, b, out, d) bind(c, name="rm_unitsglue_conversion")
      import
      type(rm_unit), intent(in) :: a, b
      type(rm_conversion), intent(out) :: out
      type(rm_detail), intent(out) :: d
    end function
    integer(c_int32_t) function c_convert(v, a, b, out, d) bind(c, name="rm_unitsglue_convert")
      import
      real(c_double), value :: v
      type(rm_unit), intent(in) :: a, b
      real(c_double), intent(out) :: out
      type(rm_detail), intent(out) :: d
    end function
    integer(c_int32_t) function c_convert_exact(v, a, b, out, d) bind(c, name="rm_unitsglue_convert_exact")
      import
      type(rm_rational), intent(in) :: v
      type(rm_unit), intent(in) :: a, b
      type(rm_rational), intent(out) :: out
      type(rm_detail), intent(out) :: d
    end function
    integer(c_int32_t) function c_format_base(dims, buf, n, out, d) bind(c, name="rm_unitsglue_format_base")
      import
      integer(c_int32_t), intent(in) :: dims(7)
      character(kind=c_char), intent(out) :: buf(*)
      integer(c_size_t), value :: n
      integer(c_size_t), intent(out) :: out
      type(rm_detail), intent(out) :: d
    end function
    integer(c_int32_t) function c_symbol_of(u, out, d) bind(c, name="rm_unitsglue_symbol_of")
      import
      type(rm_unit), intent(in) :: u
      type(rm_text), intent(out) :: out
      type(rm_detail), intent(out) :: d
    end function
    integer(c_int32_t) function c_find_unit(s, n, out, d) bind(c, name="rm_unitsglue_find_unit")
      import
      character(kind=c_char), intent(in) :: s(*)
      integer(c_size_t), value :: n
      type(rm_unit), intent(out) :: out
      type(rm_detail), intent(out) :: d
    end function
    integer(c_int32_t) function c_find_prefix(s, n, out, d) bind(c, name="rm_unitsglue_find_prefix")
      import
      character(kind=c_char), intent(in) :: s(*)
      integer(c_size_t), value :: n
      type(rm_prefix_c), intent(out) :: out
      type(rm_detail), intent(out) :: d
    end function
    integer(c_int32_t) function c_parse_unit(s, n, out, d) bind(c, name="rm_unitsglue_parse_unit")
      import
      character(kind=c_char), intent(in) :: s(*)
      integer(c_size_t), value :: n
      type(rm_unit), intent(out) :: out
      type(rm_detail), intent(out) :: d
    end function
    integer(c_int32_t) function c_convert_text(v, a, na, b, nb, out, d) bind(c, name="rm_unitsglue_convert_text")
      import
      real(c_double), value :: v
      character(kind=c_char), intent(in) :: a(*), b(*)
      integer(c_size_t), value :: na, nb
      real(c_double), intent(out) :: out
      type(rm_detail), intent(out) :: d
    end function
    integer(c_int32_t) function c_convert_text_u(v, s, a, na, b, nb, out, d) bind(c, name="rm_unitsglue_convert_text_u")
      import
      real(c_double), value :: v, s
      character(kind=c_char), intent(in) :: a(*), b(*)
      integer(c_size_t), value :: na, nb
      type(rm_measured), intent(out) :: out
      type(rm_detail), intent(out) :: d
    end function
    integer(c_int32_t) function c_arguments(k, nk, f, nf, v, nv, buf, cap, count, d) &
        bind(c, name="rm_unitsglue_arguments")
      import
      character(kind=c_char), intent(in) :: k(*), f(*), v(*)
      integer(c_size_t), value :: nk, nf, nv, cap
      type(rm_argument), intent(inout) :: buf(*)
      integer(c_size_t), intent(out) :: count
      type(rm_detail), intent(out) :: d
    end function
    integer(c_int32_t) function c_find_argument(k, nk, f, nf, v, nv, n, nn, out, d) &
        bind(c, name="rm_unitsglue_find_argument")
      import
      character(kind=c_char), intent(in) :: k(*), f(*), v(*), n(*)
      integer(c_size_t), value :: nk, nf, nv, nn
      type(rm_argument), intent(out) :: out
      type(rm_detail), intent(out) :: d
    end function
    integer(c_int32_t) function c_check_argument(a, u, out, d) bind(c, name="rm_unitsglue_check_argument")
      import
      type(rm_argument), intent(in) :: a
      type(rm_unit), intent(in) :: u
      type(rm_conversion), intent(out) :: out
      type(rm_detail), intent(out) :: d
    end function
    integer(c_int32_t) function c_error_kind(code) bind(c, name="rm_unitsglue_error_kind")
      import
      integer(c_int32_t), value :: code
    end function
    function c_error_kind_name(code) bind(c, name="rm_unitsglue_error_kind_name")
      import
      integer(c_int32_t), value :: code
      type(c_ptr) :: c_error_kind_name
    end function
    integer(c_int32_t) function c_call_batch(fn, rows, inputs, lens, outputs, status) &
        bind(c, name="rm_unitsglue_call_batch")
      import
      integer(c_int32_t), value :: fn
      integer(c_size_t), value :: rows
      type(c_ptr), intent(in) :: inputs(*)
      integer(c_size_t), intent(in) :: lens(*)
      type(c_ptr), intent(in) :: outputs(*)
      integer(c_int32_t), intent(out) :: status(*)
    end function
    integer(c_int32_t) function c_bulk_find(name, n) bind(c, name="rm_unitsglue_bulk_find")
      import
      character(kind=c_char), intent(in) :: name(*)
      integer(c_size_t), value :: n
    end function
    function c_version() bind(c, name="rm_unitsglue_version")
      import
      type(c_ptr) :: c_version
    end function
  end interface

  public :: rm_product, rm_quotient, rm_power, rm_root, rm_factor_value, rm_conversion_of
  public :: rm_convert, rm_convert_exact, rm_format_base, rm_symbol_of, rm_find_unit
  public :: rm_find_prefix, rm_parse_unit, rm_convert_text, rm_arguments, rm_find_argument
  public :: rm_check_argument, rm_error_kind, rm_error_kind_name, rm_version, rm_detail_reason
  public :: rm_text_of, rm_bulk_find, rm_bulk_convert, rm_bulk_convert_u, rm_bulk_factor_value

  !> rm_convert_text converts a plain value, or a rm_measured with its standard deviation.
  interface rm_convert_text
    module procedure rm_convert_text, rm_convert_text_measured
  end interface

contains

  subroutine set_detail(d, dd)
    type(rm_detail), intent(out), optional :: d
    type(rm_detail), intent(in) :: dd
    if (present(d)) d = dd
  end subroutine

  function from_c(p) result(s)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: s
    character(kind=c_char), pointer :: a(:)
    integer :: n, i
    s = ""
    if (.not. c_associated(p)) return
    call c_f_pointer(p, a, [4096])
    n = 0
    do while (n < 4096)
      if (a(n + 1) == c_null_char) exit
      n = n + 1
    end do
    s = repeat(" ", n)
    do i = 1, n
      s(i:i) = a(i)
    end do
  end function

  !> The text of a static text record of the library.
  function rm_text_of(t) result(s)
    type(rm_text), intent(in) :: t
    character(len=:), allocatable :: s
    character(kind=c_char), pointer :: a(:)
    integer :: i
    s = ""
    if (.not. c_associated(t%ptr) .or. t%len == 0) return
    call c_f_pointer(t%ptr, a, [int(t%len)])
    s = repeat(" ", int(t%len))
    do i = 1, int(t%len)
      s(i:i) = a(i)
    end do
  end function

  !> The reason text of a detail record (empty after a success).
  function rm_detail_reason(d) result(s)
    type(rm_detail), intent(in) :: d
    character(len=:), allocatable :: s
    integer :: n, i
    n = 0
    do while (n < 128)
      if (d%reason(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: s)
    do i = 1, n
      s(i:i) = d%reason(i)
    end do
  end function

  !> The kind of a status code: 0 is success.
  integer function rm_error_kind(code)
    integer(c_int32_t), intent(in) :: code
    rm_error_kind = c_error_kind(code)
  end function

  function rm_error_kind_name(code) result(s)
    integer(c_int32_t), intent(in) :: code
    character(len=:), allocatable :: s
    s = from_c(c_error_kind_name(code))
  end function

  function rm_version() result(s)
    character(len=:), allocatable :: s
    s = from_c(c_version())
  end function

  integer(c_int32_t) function rm_product(a, b, out, detail)
    type(rm_unit), intent(in) :: a, b
    type(rm_unit), intent(out) :: out
    type(rm_detail), intent(out), optional :: detail
    type(rm_detail) :: d
    rm_product = c_product(a, b, out, d)
    call set_detail(detail, d)
  end function

  integer(c_int32_t) function rm_quotient(a, b, out, detail)
    type(rm_unit), intent(in) :: a, b
    type(rm_unit), intent(out) :: out
    type(rm_detail), intent(out), optional :: detail
    type(rm_detail) :: d
    rm_quotient = c_quotient(a, b, out, d)
    call set_detail(detail, d)
  end function

  integer(c_int32_t) function rm_power(u, k, out, detail)
    type(rm_unit), intent(in) :: u
    integer, intent(in) :: k
    type(rm_unit), intent(out) :: out
    type(rm_detail), intent(out), optional :: detail
    type(rm_detail) :: d
    rm_power = c_power(u, int(k, c_int32_t), out, d)
    call set_detail(detail, d)
  end function

  integer(c_int32_t) function rm_root(u, n, out, detail)
    type(rm_unit), intent(in) :: u
    integer, intent(in) :: n
    type(rm_unit), intent(out) :: out
    type(rm_detail), intent(out), optional :: detail
    type(rm_detail) :: d
    rm_root = c_root(u, int(n, c_int32_t), out, d)
    call set_detail(detail, d)
  end function

  integer(c_int32_t) function rm_factor_value(u, out, detail)
    type(rm_unit), intent(in) :: u
    real(c_double), intent(out) :: out
    type(rm_detail), intent(out), optional :: detail
    type(rm_detail) :: d
    rm_factor_value = c_factor_value(u, out, d)
    call set_detail(detail, d)
  end function

  integer(c_int32_t) function rm_conversion_of(a, b, out, detail)
    type(rm_unit), intent(in) :: a, b
    type(rm_conversion), intent(out) :: out
    type(rm_detail), intent(out), optional :: detail
    type(rm_detail) :: d
    rm_conversion_of = c_conversion(a, b, out, d)
    call set_detail(detail, d)
  end function

  integer(c_int32_t) function rm_convert(value, a, b, out, detail)
    real(c_double), intent(in) :: value
    type(rm_unit), intent(in) :: a, b
    real(c_double), intent(out) :: out
    type(rm_detail), intent(out), optional :: detail
    type(rm_detail) :: d
    rm_convert = c_convert(value, a, b, out, d)
    call set_detail(detail, d)
  end function

  integer(c_int32_t) function rm_convert_exact(value, a, b, out, detail)
    type(rm_rational), intent(in) :: value
    type(rm_unit), intent(in) :: a, b
    type(rm_rational), intent(out) :: out
    type(rm_detail), intent(out), optional :: detail
    type(rm_detail) :: d
    rm_convert_exact = c_convert_exact(value, a, b, out, d)
    call set_detail(detail, d)
  end function

  integer(c_int32_t) function rm_format_base(dims, text, detail, capacity)
    integer(c_int32_t), intent(in) :: dims(7)
    integer(c_size_t), intent(in), optional :: capacity
    character(len=:), allocatable, intent(out) :: text
    type(rm_detail), intent(out), optional :: detail
    character(kind=c_char) :: buf(512)
    integer(c_size_t) :: n, cap
    integer :: i
    type(rm_detail) :: d
    n = 0
    cap = 512_c_size_t
    if (present(capacity)) cap = min(capacity, 512_c_size_t)
    rm_format_base = c_format_base(dims, buf, cap, n, d)
    call set_detail(detail, d)
    text = ""
    if (rm_format_base /= 0) return
    text = repeat(" ", int(n))
    do i = 1, int(n)
      text(i:i) = buf(i)
    end do
  end function

  integer(c_int32_t) function rm_symbol_of(u, text, detail)
    type(rm_unit), intent(in) :: u
    character(len=:), allocatable, intent(out) :: text
    type(rm_detail), intent(out), optional :: detail
    type(rm_text) :: t
    type(rm_detail) :: d
    rm_symbol_of = c_symbol_of(u, t, d)
    call set_detail(detail, d)
    text = ""
    if (rm_symbol_of == 0) text = rm_text_of(t)
  end function

  integer(c_int32_t) function rm_find_unit(symbol, out, detail)
    character(len=*), intent(in) :: symbol
    type(rm_unit), intent(out) :: out
    type(rm_detail), intent(out), optional :: detail
    type(rm_detail) :: d
    rm_find_unit = c_find_unit(symbol, len(symbol, c_size_t), out, d)
    call set_detail(detail, d)
  end function

  integer(c_int32_t) function rm_find_prefix(symbol, name, exponent, detail)
    character(len=*), intent(in) :: symbol
    character(len=:), allocatable, intent(out) :: name
    integer, intent(out) :: exponent
    type(rm_detail), intent(out), optional :: detail
    type(rm_prefix_c) :: p
    type(rm_detail) :: d
    rm_find_prefix = c_find_prefix(symbol, len(symbol, c_size_t), p, d)
    call set_detail(detail, d)
    name = ""
    exponent = 0
    if (rm_find_prefix == 0) then
      name = rm_text_of(p%name)
      exponent = p%exponent
    end if
  end function

  integer(c_int32_t) function rm_parse_unit(text, out, detail)
    character(len=*), intent(in) :: text
    type(rm_unit), intent(out) :: out
    type(rm_detail), intent(out), optional :: detail
    type(rm_detail) :: d
    rm_parse_unit = c_parse_unit(text, len(text, c_size_t), out, d)
    call set_detail(detail, d)
  end function

  integer(c_int32_t) function rm_convert_text(value, from, to, out, detail)
    real(c_double), intent(in) :: value
    character(len=*), intent(in) :: from, to
    real(c_double), intent(out) :: out
    type(rm_detail), intent(out), optional :: detail
    type(rm_detail) :: d
    rm_convert_text = c_convert_text(value, from, len(from, c_size_t), to, len(to, c_size_t), out, d)
    call set_detail(detail, d)
  end function

  !> Convert a value with its standard deviation. The value has the bits of the plain call; the
  !> standard deviation is multiplied by the absolute value of the ratio and no offset is added.
  !> A bad standard deviation gives an invalid-input status with the field std_dev.
  integer(c_int32_t) function rm_convert_text_measured(value, from, to, out, detail)
    type(rm_measured), intent(in) :: value
    character(len=*), intent(in) :: from, to
    type(rm_measured), intent(out) :: out
    type(rm_detail), intent(out), optional :: detail
    type(rm_detail) :: d
    rm_convert_text_measured = c_convert_text_u(value%value, value%std_dev, from, len(from, c_size_t), &
                                                to, len(to, c_size_t), out, d)
    call set_detail(detail, d)
  end function

  !> The argument rows of a function; rows is allocated to the row count.
  integer(c_int32_t) function rm_arguments(krate, function, variant, rows, detail)
    character(len=*), intent(in) :: krate, function, variant
    type(rm_argument), allocatable, intent(out) :: rows(:)
    type(rm_detail), intent(out), optional :: detail
    type(rm_argument), allocatable :: buf(:)
    integer(c_size_t) :: n
    type(rm_detail) :: d
    allocate (buf(256))
    n = 0
    rm_arguments = c_arguments(krate, len(krate, c_size_t), function, len(function, c_size_t), &
                               variant, len(variant, c_size_t), buf, 256_c_size_t, n, d)
    call set_detail(detail, d)
    if (rm_arguments == 0) then
      rows = buf(1:int(n))
    else
      allocate (rows(0))
    end if
  end function

  integer(c_int32_t) function rm_find_argument(krate, function, variant, name, out, detail)
    character(len=*), intent(in) :: krate, function, variant, name
    type(rm_argument), intent(out) :: out
    type(rm_detail), intent(out), optional :: detail
    type(rm_detail) :: d
    rm_find_argument = c_find_argument(krate, len(krate, c_size_t), function, len(function, c_size_t), &
                                       variant, len(variant, c_size_t), name, len(name, c_size_t), out, d)
    call set_detail(detail, d)
  end function

  integer(c_int32_t) function rm_check_argument(argument, unit, out, detail)
    type(rm_argument), intent(in) :: argument
    type(rm_unit), intent(in) :: unit
    type(rm_conversion), intent(out) :: out
    type(rm_detail), intent(out), optional :: detail
    type(rm_detail) :: d
    rm_check_argument = c_check_argument(argument, unit, out, d)
    call set_detail(detail, d)
  end function

  !> The id of a bulk function from its name, or -1 (one call of the C library).
  integer(c_int32_t) function rm_bulk_find(name)
    character(len=*), intent(in) :: name
    rm_bulk_find = c_bulk_find(name, len(name, c_size_t))
  end function

  !> Bulk convert: one call of the C library for a whole column. A unit is its index in the unit
  !> table, as a real number; from and to have one value or one value for each row. A bad row is
  !> NaN in result and its code is in status. Returns 0, or a negative code of the C call
  !> (-4: a column has a wrong length); after a negative code nothing is written.
  integer(c_int32_t) function rm_bulk_convert(value, from, to, result, status)
    real(c_double), intent(in), target :: value(:), from(:), to(:)
    real(c_double), intent(out), target :: result(:)
    integer(c_int32_t), intent(out) :: status(:)
    type(c_ptr) :: ins(3), outs(1)
    integer(c_size_t) :: lens(3)
    ins = [c_loc(value), c_loc(from), c_loc(to)]
    lens = [size(value, kind=c_size_t), size(from, kind=c_size_t), size(to, kind=c_size_t)]
    outs(1) = c_loc(result)
    rm_bulk_convert = c_call_batch(rm_bulk_find("convert"), size(status, kind=c_size_t), ins, lens, outs, status)
  end function

  !> Bulk convert with a standard deviation (convert_u): two results.
  integer(c_int32_t) function rm_bulk_convert_u(value, std_dev, from, to, result, result_std, status)
    real(c_double), intent(in), target :: value(:), std_dev(:), from(:), to(:)
    real(c_double), intent(out), target :: result(:), result_std(:)
    integer(c_int32_t), intent(out) :: status(:)
    type(c_ptr) :: ins(4), outs(2)
    integer(c_size_t) :: lens(4)
    ins = [c_loc(value), c_loc(std_dev), c_loc(from), c_loc(to)]
    lens = [size(value, kind=c_size_t), size(std_dev, kind=c_size_t), size(from, kind=c_size_t), &
            size(to, kind=c_size_t)]
    outs = [c_loc(result), c_loc(result_std)]
    rm_bulk_convert_u = c_call_batch(rm_bulk_find("convert_u"), size(status, kind=c_size_t), ins, lens, outs, status)
  end function

  !> Bulk factor_value of units given by index.
  integer(c_int32_t) function rm_bulk_factor_value(unit, result, status)
    real(c_double), intent(in), target :: unit(:)
    real(c_double), intent(out), target :: result(:)
    integer(c_int32_t), intent(out) :: status(:)
    type(c_ptr) :: ins(1), outs(1)
    integer(c_size_t) :: lens(1)
    ins(1) = c_loc(unit)
    lens(1) = size(unit, kind=c_size_t)
    outs(1) = c_loc(result)
    rm_bulk_factor_value = c_call_batch(rm_bulk_find("factor_value"), size(status, kind=c_size_t), ins, lens, outs, status)
  end function

end module ricemath_units_glue
