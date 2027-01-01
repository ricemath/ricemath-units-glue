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

  !> One limit of the statistics: the results below it and at or above it.
  type, bind(c), public :: rm_limit
    real(c_double) :: limit = 0.0_c_double
    integer(c_int64_t) :: below = 0, at_or_above = 0
  end type
  !> The statistics structure of the C library (layout of RmUnitsglueStats).
  type, bind(c) :: rm_stats_c
    integer(c_size_t) :: size = 0
    type(c_ptr) :: summary = c_null_ptr, limits = c_null_ptr
    integer(c_size_t) :: limit_count = 0
    type(c_ptr) :: hist_counts = c_null_ptr
    integer(c_size_t) :: hist_bins = 0
    real(c_double) :: hist_low = 0.0_c_double, hist_high = 0.0_c_double
    integer(c_int64_t) :: hist_below = 0, hist_above = 0
    type(c_ptr) :: group_ids = c_null_ptr
    integer(c_size_t) :: group_id_count = 0
    type(c_ptr) :: groups = c_null_ptr
    integer(c_size_t) :: group_count = 0
  end type
  integer, parameter, public :: rm_max_limits = 16, rm_max_bins = 512
  !> The statistics of one result column of a bulk call. The library fills it in the same pass
  !> (never a Fortran loop). The fields count, failed, mean, std_dev, min_row, min_value, max_row
  !> and max_value are set after the call; has_mean, has_std_dev and has_extremes tell whether
  !> there was a value (no good row gives none). limit(1:n_limits) holds the limits with their
  !> counts and counts(1:bins) the histogram with hist_below and hist_above.
  type, public :: rm_statistics
    logical :: has_summary = .false., has_mean = .false., has_std_dev = .false.
    logical :: has_extremes = .false.
    integer(c_int64_t) :: state(10) = 0
    integer(c_int64_t) :: count = 0, failed = 0, min_row = 0, max_row = 0
    real(c_double) :: mean = 0.0_c_double, std_dev = 0.0_c_double
    real(c_double) :: min_value = 0.0_c_double, max_value = 0.0_c_double
    integer :: n_limits = 0
    type(rm_limit) :: limit(rm_max_limits)
    integer :: bins = 0
    real(c_double) :: hist_low = 0.0_c_double, hist_high = 0.0_c_double
    integer(c_int64_t) :: hist_below = 0, hist_above = 0
    integer(c_int64_t) :: counts(rm_max_bins) = 0
    type(rm_stats_c) :: c
  end type

  !> Table counts and target dimension; first_failed is a zero-based row when has_first_failed is 1.
  type, bind(c), public :: rm_table_summary
    integer(c_size_t) :: converted = 0, failed = 0, first_failed = 0
    integer(c_int32_t) :: has_first_failed = 0, dimension(7) = 0
  end type

  interface
    integer(c_int32_t) function c_convert_table(values, rows, from, lens, to, n, out, status, summary, d) &
        bind(c, name="rm_unitsglue_convert_table")
      import
      real(c_double), intent(in) :: values(*)
      integer(c_size_t), value :: rows, n
      type(c_ptr), intent(in) :: from(*)
      integer(c_size_t), intent(in) :: lens(*)
      character(kind=c_char), intent(in) :: to(*)
      real(c_double), intent(inout) :: out(*)
      integer(c_int32_t), intent(inout) :: status(*)
      type(rm_table_summary), intent(inout) :: summary
      type(rm_detail), intent(out) :: d
    end function
    integer(c_int32_t) function rm_bulk_shape(fn) bind(c, name="rm_unitsglue_bulk_shape")
      import
      integer(c_int32_t), value :: fn
    end function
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
    integer(c_int32_t) function c_call_batch_stats(fn, rows, first_row, inputs, lens, outputs, status, stats) &
        bind(c, name="rm_unitsglue_call_batch_stats")
      import
      integer(c_int32_t), value :: fn
      integer(c_size_t), value :: rows
      integer(c_int64_t), value :: first_row
      type(c_ptr), intent(in) :: inputs(*)
      integer(c_size_t), intent(in) :: lens(*)
      type(c_ptr), intent(in) :: outputs(*)
      type(c_ptr), value :: status
      type(c_ptr), intent(in) :: stats(*)
    end function
    integer(c_int32_t) function c_stats_merge(into, other) bind(c, name="rm_unitsglue_stats_merge")
      import
      type(rm_stats_c), intent(inout) :: into
      type(rm_stats_c), intent(in) :: other
    end function
    integer(c_int32_t) function c_summary_init(summary) bind(c, name="rm_unitsglue_summary_init")
      import
      integer(c_int64_t), intent(out) :: summary(*)
    end function
    integer(c_int64_t) function c_summary_count(summary) bind(c, name="rm_unitsglue_summary_count")
      import
      integer(c_int64_t), intent(in) :: summary(*)
    end function
    integer(c_int64_t) function c_summary_failed(summary) bind(c, name="rm_unitsglue_summary_failed")
      import
      integer(c_int64_t), intent(in) :: summary(*)
    end function
    integer(c_int32_t) function c_summary_mean(summary, out) bind(c, name="rm_unitsglue_summary_mean")
      import
      integer(c_int64_t), intent(in) :: summary(*)
      real(c_double), intent(out) :: out
    end function
    integer(c_int32_t) function c_summary_std_dev(summary, out) bind(c, name="rm_unitsglue_summary_std_dev")
      import
      integer(c_int64_t), intent(in) :: summary(*)
      real(c_double), intent(out) :: out
    end function
    integer(c_int32_t) function c_summary_min(summary, row, value) bind(c, name="rm_unitsglue_summary_min")
      import
      integer(c_int64_t), intent(in) :: summary(*)
      integer(c_int64_t), intent(out) :: row
      real(c_double), intent(out) :: value
    end function
    integer(c_int32_t) function c_summary_max(summary, row, value) bind(c, name="rm_unitsglue_summary_max")
      import
      integer(c_int64_t), intent(in) :: summary(*)
      integer(c_int64_t), intent(out) :: row
      real(c_double), intent(out) :: value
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
  public :: rm_stats_merge, rm_bulk_shape, rm_convert_table

  !> rm_convert_text converts a plain value, or a rm_measured with its standard deviation.
  interface rm_convert_text
    module procedure rm_convert_text, rm_convert_text_measured
  end interface

contains

  !> Convert rows with individual unit texts. Bad rows have NaN and a status; a whole-call
  !> error leaves all outputs unchanged. A length mismatch returns invalid_input.
  integer(c_int32_t) function rm_convert_table(values, from, to, out, status, summary, detail)
    real(c_double), intent(in) :: values(:)
    character(len=*), intent(in) :: from(:), to
    real(c_double), intent(inout) :: out(:)
    integer(c_int32_t), intent(inout) :: status(:)
    type(rm_table_summary), intent(inout) :: summary
    type(rm_detail), intent(out), optional :: detail
    character(kind=c_char), target :: texts(max(1, len(from)), size(from))
    character(kind=c_char) :: target_text(len(to))
    type(c_ptr) :: pointers(size(from))
    integer(c_size_t) :: lens(size(from))
    type(rm_detail) :: d
    integer :: i, j
    d = rm_detail()
    if (size(from) /= size(values) .or. size(out) /= size(values) .or. size(status) /= size(values)) then
      rm_convert_table = 1
      d%code = 1
    else
      do i = 1, size(from)
        lens(i) = int(len_trim(from(i)), c_size_t)
        do j = 1, len_trim(from(i))
          texts(j, i) = from(i)(j:j)
        end do
        pointers(i) = c_loc(texts(1, i))
      end do
      do j = 1, len(to)
        target_text(j) = to(j:j)
      end do
      rm_convert_table = c_convert_table(values, size(values, kind=c_size_t), pointers, lens, &
          target_text, int(len(to), c_size_t), out, status, summary, d)
    end if
    call set_detail(detail, d)
  end function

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

  !> Links the C structure to the parts of the statistics (the pointers need the target).
  subroutine stats_link(st)
    type(rm_statistics), intent(inout), target :: st
    st%c%size = int(c_sizeof(st%c), c_size_t)
    st%c%summary = c_null_ptr
    if (st%has_summary) st%c%summary = c_loc(st%state)
    st%c%limits = c_null_ptr
    if (st%n_limits > 0) st%c%limits = c_loc(st%limit)
    st%c%limit_count = int(st%n_limits, c_size_t)
    st%c%hist_counts = c_null_ptr
    if (st%bins > 0) st%c%hist_counts = c_loc(st%counts)
    st%c%hist_bins = int(st%bins, c_size_t)
    st%c%hist_low = st%hist_low
    st%c%hist_high = st%hist_high
    st%c%hist_below = st%hist_below
    st%c%hist_above = st%hist_above
  end subroutine

  !> Reads the named fields from the summary state that the library wrote.
  subroutine stats_read(st)
    type(rm_statistics), intent(inout) :: st
    integer(c_int32_t) :: c
    st%hist_below = st%c%hist_below
    st%hist_above = st%c%hist_above
    if (.not. st%has_summary) return
    st%count = c_summary_count(st%state)
    st%failed = c_summary_failed(st%state)
    st%has_mean = c_summary_mean(st%state, st%mean) == 0
    st%has_std_dev = c_summary_std_dev(st%state, st%std_dev) == 0
    c = c_summary_min(st%state, st%min_row, st%min_value)
    st%has_extremes = c == 0
    if (c == 0) c = c_summary_max(st%state, st%max_row, st%max_value)
    st%has_extremes = st%has_extremes .and. c == 0
  end subroutine

  !> Asks for statistics: a fresh structure with the wanted parts (summary, limits, histogram as
  !> low, high and number of bins). Returns 0, or -7 for too many limits or a bad number of bins.
  integer(c_int32_t) function stats_request(st, summary, limits, histogram)
    type(rm_statistics), intent(out) :: st
    logical, intent(in), optional :: summary
    real(c_double), intent(in), optional :: limits(:), histogram(3)
    integer(c_int32_t) :: c
    stats_request = 0
    if (present(summary)) st%has_summary = summary
    if (st%has_summary) c = c_summary_init(st%state)
    if (present(limits)) then
      if (size(limits) > rm_max_limits) then
        stats_request = -7
        return
      end if
      st%n_limits = size(limits)
      st%limit(1:st%n_limits)%limit = limits
    end if
    if (present(histogram)) then
      if (histogram(3) < 1.0_c_double .or. histogram(3) > real(rm_max_bins, c_double)) then
        stats_request = -7
        return
      end if
      st%bins = int(histogram(3))
      st%hist_low = histogram(1)
      st%hist_high = histogram(2)
    end if
  end function

  !> The bulk call with statistics for a function with n_out results; stats(1:n_out) are asked
  !> for beforehand with stats_request. One call of the C library does all of the work.
  integer(c_int32_t) function bulk_stats(fn, ins, lens, outs, status, first_row, stats)
    integer(c_int32_t), intent(in) :: fn
    type(c_ptr), intent(in) :: ins(:), outs(:)
    integer(c_size_t), intent(in) :: lens(:)
    integer(c_int32_t), intent(inout), target :: status(:)
    integer(c_int64_t), intent(in) :: first_row
    type(rm_statistics), intent(inout), target :: stats(:)
    type(c_ptr) :: pointers(size(stats))
    integer :: j
    do j = 1, size(stats)
      call stats_link(stats(j))
      pointers(j) = c_loc(stats(j)%c)
    end do
    bulk_stats = c_call_batch_stats(fn, size(status, kind=c_size_t), first_row, ins, lens, outs, &
                                    c_loc(status), pointers)
    if (bulk_stats == 0) then
      do j = 1, size(stats)
        call stats_read(stats(j))
      end do
    end if
  end function

  !> Joins the statistics of another part into `into` (for example two threads or two chunks of a
  !> file). Both must have the same limits and the same histogram. Returns 0, or -7 when the parts
  !> do not fit. The counts, the smallest and the largest result agree with one call over the joined
  !> input; the last bits of the mean and the standard deviation can differ.
  integer(c_int32_t) function rm_stats_merge(into, other)
    type(rm_statistics), intent(inout), target :: into
    type(rm_statistics), intent(inout), target :: other
    call stats_link(into)
    call stats_link(other)
    rm_stats_merge = c_stats_merge(into%c, other%c)
    if (rm_stats_merge == 0) call stats_read(into)
  end function

  !> Bulk convert: one call of the C library for a whole column. A unit is its index in the unit
  !> table, as a real number; from and to have one value or one value for each row. A bad row is
  !> NaN in result and its code is in status. Returns 0, or a negative code of the C call
  !> (-4: a column has a wrong length); after a negative code nothing is written.
  !> Optional statistics of the results (made by the library in the same pass): summary,
  !> limits and histogram (low, high, bins) ask for parts; `stats` receives them; first_row is the
  !> number of the first row in the whole file. Without these arguments the call is unchanged.
  !> The statistics describe the results of the formula; a failed row is counted and left out.
  integer(c_int32_t) function rm_bulk_convert(value, from, to, result, status, stats, summary, &
                                              limits, histogram, first_row)
    real(c_double), intent(in), target :: value(:), from(:), to(:)
    real(c_double), intent(out), target :: result(:)
    integer(c_int32_t), intent(out), target :: status(:)
    type(rm_statistics), intent(out), optional :: stats
    logical, intent(in), optional :: summary
    real(c_double), intent(in), optional :: limits(:), histogram(3)
    integer(c_int64_t), intent(in), optional :: first_row
    type(c_ptr) :: ins(3), outs(1)
    integer(c_size_t) :: lens(3)
    type(rm_statistics) :: local(1)
    integer(c_int64_t) :: first
    ins = [c_loc(value), c_loc(from), c_loc(to)]
    lens = [size(value, kind=c_size_t), size(from, kind=c_size_t), size(to, kind=c_size_t)]
    outs(1) = c_loc(result)
    if (.not. present(stats)) then
      rm_bulk_convert = c_call_batch(rm_bulk_find("convert"), size(status, kind=c_size_t), ins, lens, outs, status)
      return
    end if
    first = 0
    if (present(first_row)) first = first_row
    rm_bulk_convert = stats_request(local(1), summary, limits, histogram)
    if (rm_bulk_convert /= 0) return
    rm_bulk_convert = bulk_stats(rm_bulk_find("convert"), ins, lens, outs, status, first, local)
    if (rm_bulk_convert == 0) stats = local(1)
  end function

  !> Bulk convert with a standard deviation (convert_u): two results. The statistics arguments are
  !> those of rm_bulk_convert; `stats` is for result and `stats_std` for result_std.
  integer(c_int32_t) function rm_bulk_convert_u(value, std_dev, from, to, result, result_std, status, &
                                                stats, stats_std, summary, limits, histogram, first_row)
    real(c_double), intent(in), target :: value(:), std_dev(:), from(:), to(:)
    real(c_double), intent(out), target :: result(:), result_std(:)
    integer(c_int32_t), intent(out), target :: status(:)
    type(rm_statistics), intent(out), optional :: stats, stats_std
    logical, intent(in), optional :: summary
    real(c_double), intent(in), optional :: limits(:), histogram(3)
    integer(c_int64_t), intent(in), optional :: first_row
    type(c_ptr) :: ins(4), outs(2)
    integer(c_size_t) :: lens(4)
    type(rm_statistics) :: local(2)
    integer(c_int64_t) :: first
    ins = [c_loc(value), c_loc(std_dev), c_loc(from), c_loc(to)]
    lens = [size(value, kind=c_size_t), size(std_dev, kind=c_size_t), size(from, kind=c_size_t), &
            size(to, kind=c_size_t)]
    outs = [c_loc(result), c_loc(result_std)]
    if (.not. present(stats) .and. .not. present(stats_std)) then
      rm_bulk_convert_u = c_call_batch(rm_bulk_find("convert_u"), size(status, kind=c_size_t), ins, lens, outs, status)
      return
    end if
    first = 0
    if (present(first_row)) first = first_row
    rm_bulk_convert_u = stats_request(local(1), summary, limits, histogram)
    if (rm_bulk_convert_u == 0) rm_bulk_convert_u = stats_request(local(2), summary, limits, histogram)
    if (rm_bulk_convert_u /= 0) return
    rm_bulk_convert_u = bulk_stats(rm_bulk_find("convert_u"), ins, lens, outs, status, first, local)
    if (rm_bulk_convert_u /= 0) return
    if (present(stats)) stats = local(1)
    if (present(stats_std)) stats_std = local(2)
  end function

  !> Bulk factor_value of units given by index. The statistics arguments are those of rm_bulk_convert.
  integer(c_int32_t) function rm_bulk_factor_value(unit, result, status, stats, summary, limits, &
                                                   histogram, first_row)
    real(c_double), intent(in), target :: unit(:)
    real(c_double), intent(out), target :: result(:)
    integer(c_int32_t), intent(out), target :: status(:)
    type(rm_statistics), intent(out), optional :: stats
    logical, intent(in), optional :: summary
    real(c_double), intent(in), optional :: limits(:), histogram(3)
    integer(c_int64_t), intent(in), optional :: first_row
    type(c_ptr) :: ins(1), outs(1)
    integer(c_size_t) :: lens(1)
    type(rm_statistics) :: local(1)
    integer(c_int64_t) :: first
    ins(1) = c_loc(unit)
    lens(1) = size(unit, kind=c_size_t)
    outs(1) = c_loc(result)
    if (.not. present(stats)) then
      rm_bulk_factor_value = c_call_batch(rm_bulk_find("factor_value"), size(status, kind=c_size_t), ins, lens, outs, status)
      return
    end if
    first = 0
    if (present(first_row)) first = first_row
    rm_bulk_factor_value = stats_request(local(1), summary, limits, histogram)
    if (rm_bulk_factor_value /= 0) return
    rm_bulk_factor_value = bulk_stats(rm_bulk_find("factor_value"), ins, lens, outs, status, first, local)
    if (rm_bulk_factor_value == 0) stats = local(1)
  end function

end module ricemath_units_glue
