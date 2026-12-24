!> Replays every row of the repository fixture tests/fixtures/values.tsv through the Fortran
!> binding, and checks the error paths. Each answer is compared as exact text: no tolerance.
program replay
  use, intrinsic :: iso_c_binding
  use ricemath_sequences
  implicit none

  integer, parameter :: ik = rm_i128
  character(len=*), parameter :: default_path = "../tests/fixtures/values.tsv"
  integer :: unit, ios, rows, bad, nerr_rows
  character(len=:), allocatable :: path, line, fn, args, err, expected
  character(len=1024) :: envbuf
  integer :: envlen
  integer(c_int32_t) :: kind_code
  logical :: header_seen

  call get_command_argument(1, envbuf, envlen, status=ios)
  if (ios == 0 .and. envlen > 0) then
    path = trim(envbuf)
  else
    call get_environment_variable("RICEMATH_FIXTURES", envbuf, envlen, status=ios)
    if (ios == 0 .and. envlen > 0) then
      path = trim(envbuf)//"/values.tsv"
    else
      path = default_path
    end if
  end if
  open (newunit=unit, file=path, status="old", action="read", iostat=ios)
  if (ios /= 0) then
    print '(a)', "replay: cannot open "//path
    error stop 2
  end if

  rows = 0
  bad = 0
  nerr_rows = 0
  header_seen = .false.
  do
    call get_line(unit, line, ios)
    if (ios /= 0) exit
    if (len(line) == 0) cycle
    if (line(1:1) == "#") cycle
    if (.not. header_seen) then
      header_seen = .true.
      if (line(1:8) /= "function") then
        print '(a)', "replay: bad header"
        error stop 2
      end if
      cycle
    end if
    call split_row(line, fn, args, err, expected)
    rows = rows + 1
    if (err /= "-") nerr_rows = nerr_rows + 1
    call replay_row(fn, args, err, expected, bad)
  end do
  close (unit)

  call extra_checks(bad)

  print '(a,i0,a,i0,a,i0,a)', "replay: ", rows, " rows (", nerr_rows, " error rows), ", bad, " failed"
  if (rows < 2000 .or. bad /= 0) error stop 1

contains

  subroutine get_line(u, text, stat)
    integer, intent(in) :: u
    character(len=:), allocatable, intent(out) :: text
    integer, intent(out) :: stat
    character(len=4096) :: buf
    integer :: n
    text = ""
    do
      read (u, '(a)', advance="no", size=n, iostat=stat) buf
      if (n > 0) text = text//buf(1:n)
      if (stat > 0) return
      if (is_iostat_eor(stat)) then
        stat = 0
        return
      end if
      if (is_iostat_end(stat)) return
    end do
  end subroutine

  subroutine split_row(row, f, a, e, o)
    character(len=*), intent(in) :: row
    character(len=:), allocatable, intent(out) :: f, a, e, o
    integer :: p1, p2, p3, p4
    p1 = index(row, achar(9))
    p2 = p1 + index(row(p1 + 1:), achar(9))
    p3 = p2 + index(row(p2 + 1:), achar(9))
    p4 = p3 + index(row(p3 + 1:), achar(9))
    f = row(1:p1 - 1)
    a = row(p1 + 1:p2 - 1)
    e = row(p2 + 1:p3 - 1)
    if (p4 > p3) then
      o = row(p3 + 1:p4 - 1)
    else
      o = row(p3 + 1:)
    end if
  end subroutine

  !> The i-th field of text, split at ";" (one-based).
  function field(text, i) result(r)
    character(len=*), intent(in) :: text
    integer, intent(in) :: i
    character(len=:), allocatable :: r
    integer :: k, start, depth, n
    n = 1
    start = 1
    depth = 0
    r = ""
    do k = 1, len(text)
      if (text(k:k) == ";" .and. depth == 0) then
        if (n == i) then
          r = text(start:k - 1)
          return
        end if
        n = n + 1
        start = k + 1
      end if
    end do
    if (n == i) r = text(start:)
  end function

  function parse_i128(text) result(v)
    character(len=*), intent(in) :: text
    integer(ik) :: v
    integer :: k, first
    logical :: neg
    v = 0
    neg = .false.
    first = 1
    if (len(text) > 0) then
      if (text(1:1) == "-") then
        neg = .true.
        first = 2
      end if
    end if
    do k = first, len(text)
      v = v * 10 - int(iachar(text(k:k)) - iachar("0"), ik)
    end do
    if (.not. neg) v = -v
  end function

  !> The bits of a u64 value in a signed 64-bit integer.
  function as_u64(v) result(r)
    integer(ik), intent(in) :: v
    integer(c_int64_t) :: r
    if (v > int(huge(0_c_int64_t), ik)) then
      r = int(v - 2_ik**64, c_int64_t)
    else
      r = int(v, c_int64_t)
    end if
  end function

  function as_u32(v) result(r)
    integer(ik), intent(in) :: v
    integer(c_int32_t) :: r
    if (v > int(huge(0_c_int32_t), ik)) then
      r = int(v - 2_ik**32, c_int32_t)
    else
      r = int(v, c_int32_t)
    end if
  end function

  function u64_value(v) result(r)
    integer(c_int64_t), intent(in) :: v
    integer(ik) :: r
    r = int(v, ik)
    if (r < 0) r = r + 2_ik**64
  end function

  function itext(v) result(r)
    integer(ik), intent(in) :: v
    character(len=:), allocatable :: r
    character(len=48) :: buf
    write (buf, '(i0)') v
    r = trim(buf)
  end function

  function count_items(text) result(n)
    character(len=*), intent(in) :: text
    integer :: n
    n = 0
    if (len(text) <= 2) return
    n = 1 + count_char(text, ",")
  end function

  function count_char(text, c) result(n)
    character(len=*), intent(in) :: text
    character(len=1), intent(in) :: c
    integer :: n, k
    n = 0
    do k = 1, len(text)
      if (text(k:k) == c) n = n + 1
    end do
  end function

  !> Parses "[a,b,c]" into i128 values.
  function parse_list(text) result(r)
    character(len=*), intent(in) :: text
    integer(ik), allocatable :: r(:)
    integer :: n, k, start, m
    n = count_items(text)
    allocate (r(n))
    if (n == 0) return
    m = 0
    start = 2
    do k = 2, len(text) - 1
      if (text(k:k) == ",") then
        m = m + 1
        r(m) = parse_i128(text(start:k - 1))
        start = k + 1
      end if
    end do
    r(n) = parse_i128(text(start:len(text) - 1))
  end function

  function parse_u64_list(text) result(r)
    character(len=*), intent(in) :: text
    integer(c_int64_t), allocatable :: r(:)
    integer(ik), allocatable :: w(:)
    integer :: k
    w = parse_list(text)
    allocate (r(size(w)))
    do k = 1, size(w)
      r(k) = as_u64(w(k))
    end do
  end function

  function list_i128(v, n) result(r)
    integer(ik), intent(in) :: v(:)
    integer, intent(in) :: n
    character(len=:), allocatable :: r
    integer :: k
    r = "["
    do k = 1, n
      if (k > 1) r = r//","
      r = r//itext(v(k))
    end do
    r = r//"]"
  end function

  function list_u64(v, n) result(r)
    integer(c_int64_t), intent(in) :: v(:)
    integer, intent(in) :: n
    character(len=:), allocatable :: r
    integer :: k
    r = "["
    do k = 1, n
      if (k > 1) r = r//","
      r = r//itext(u64_value(v(k)))
    end do
    r = r//"]"
  end function

  !> True when the decimal text is a number above the u64 maximum.
  function above_u64(text) result(r)
    character(len=*), intent(in) :: text
    logical :: r
    r = .false.
    if (len(text) == 0) return
    if (verify(text, "0123456789") /= 0) return
    if (len(text) > 20) then
      r = .true.
    else if (len(text) == 20) then
      r = text > "18446744073709551615"
    end if
  end function

  !> True when one item of a list text such as [1,2,3] is above the largest u64.
  logical function list_above_u64(text) result(r)
    character(len=*), intent(in) :: text
    integer :: i, start
    r = .false.
    start = 1
    do i = 1, len(text) + 1
      if (i > len(text)) then
        if (above_u64(strip_brackets(text(start:i - 1)))) r = .true.
      else if (text(i:i) == ",") then
        if (above_u64(strip_brackets(text(start:i - 1)))) r = .true.
        start = i + 1
      end if
    end do
  end function

  function strip_brackets(text) result(r)
    character(len=*), intent(in) :: text
    character(len=:), allocatable :: r
    integer :: i
    r = ""
    do i = 1, len(text)
      if (text(i:i) /= "[" .and. text(i:i) /= "]") r = r//text(i:i)
    end do
  end function

  integer function expected_kind(err, o, u64_out)
    character(len=*), intent(in) :: err, o
    logical, intent(in) :: u64_out
    integer :: c
    expected_kind = 0
    if (err == "-") then
      if (u64_out .and. list_above_u64(o)) expected_kind = 2
      return
    end if
    c = index(err, ":")
    if (c > 0) then
      expected_kind = 1
    else if (err == "Overflow") then
      expected_kind = 2
    else if (err == "NoValue") then
      expected_kind = 3
    else
      expected_kind = -1
    end if
  end function

  subroutine fail(fname, args_text, what)
    character(len=*), intent(in) :: fname, args_text, what
    character(len=:), allocatable :: shown
    shown = args_text
    if (len(shown) > 80) shown = shown(1:80)//"..."
    print '(a)', "FAIL "//fname//" "//shown//": "//what
  end subroutine

  !> Checks a status against the error column; returns true when the answer must be compared.
  logical function status_ok(fname, args_text, err, o, u64_out, status, d, bad)
    character(len=*), intent(in) :: fname, args_text, err, o
    logical, intent(in) :: u64_out
    integer(c_int32_t), intent(in) :: status
    type(rm_error_detail), intent(in) :: d
    integer, intent(inout) :: bad
    integer :: want, c
    status_ok = .false.
    want = expected_kind(err, o, u64_out)
    if (rm_error_kind(status) /= want) then
      bad = bad + 1
      call fail(fname, args_text, "status kind "//itext(int(rm_error_kind(status), ik))// &
                " (" // rm_error_kind_name(status) // "), want "//itext(int(want, ik)))
      return
    end if
    if (want == 0) then
      status_ok = .true.
      return
    end if
    c = index(err, ":")
    if (c > 0) then
      if (rm_detail_field(d) /= err(c + 1:)) then
        bad = bad + 1
        call fail(fname, args_text, "detail field '"//rm_detail_field(d)//"', want '"//err(c + 1:)//"'")
      end if
    end if
  end function

  subroutine same(fname, args_text, got, want, bad)
    character(len=*), intent(in) :: fname, args_text, got, want
    integer, intent(inout) :: bad
    if (got /= want) then
      bad = bad + 1
      call fail(fname, args_text, "got "//got(1:min(len(got), 60))//", want "//want(1:min(len(want), 60)))
    end if
  end subroutine

  subroutine replay_row(fname, a, err, o, bad)
    character(len=*), intent(in) :: fname, a, err, o
    integer, intent(inout) :: bad
    integer(c_int32_t) :: status
    type(rm_error_detail) :: d
    integer(c_int64_t) :: r64
    integer(ik) :: r128
    integer(c_int32_t) :: r32, found
    integer(c_int8_t) :: r8
    integer(c_size_t) :: written
    integer(c_int64_t), allocatable :: u1(:), u2(:), u3(:)
    integer(ik), allocatable :: s1(:), s2(:), s3(:)
    logical :: u64_out
    integer :: n, wl

    u64_out = .true.
    select case (fname)
    case ("totient", "divisor_count", "next_prime", "prev_prime")
      call dispatch_u64_1(fname, as_u64(parse_i128(field(a, 1))), r64, status, d)
      if (status_ok(fname, a, err, o, u64_out, status, d, bad)) call same(fname, a, itext(u64_value(r64)), o, bad)
    case ("catalan", "bell", "factorial", "double_factorial", "subfactorial", "fibonacci", "lucas", "nth_prime")
      call dispatch_u32_1(fname, as_u32(parse_i128(field(a, 1))), r64, status, d)
      if (status_ok(fname, a, err, o, u64_out, status, d, bad)) call same(fname, a, itext(u64_value(r64)), o, bad)
    case ("binomial")
      call rm_binomial(as_u64(parse_i128(field(a, 1))), as_u64(parse_i128(field(a, 2))), r64, status, d)
      if (status_ok(fname, a, err, o, u64_out, status, d, bad)) call same(fname, a, itext(u64_value(r64)), o, bad)
    case ("divisor_sigma")
      call rm_divisor_sigma(as_u32(parse_i128(field(a, 1))), as_u64(parse_i128(field(a, 2))), r64, status, d)
      if (status_ok(fname, a, err, o, u64_out, status, d, bad)) call same(fname, a, itext(u64_value(r64)), o, bad)
    case ("stirling1", "stirling2")
      if (fname == "stirling1") then
        call rm_stirling1(as_u32(parse_i128(field(a, 1))), as_u32(parse_i128(field(a, 2))), r64, status, d)
      else
        call rm_stirling2(as_u32(parse_i128(field(a, 1))), as_u32(parse_i128(field(a, 2))), r64, status, d)
      end if
      if (status_ok(fname, a, err, o, u64_out, status, d, bad)) call same(fname, a, itext(u64_value(r64)), o, bad)
    case ("polygonal", "pyramidal")
      if (fname == "polygonal") then
        call rm_polygonal(as_u32(parse_i128(field(a, 1))), as_u64(parse_i128(field(a, 2))), r64, status, d)
      else
        call rm_pyramidal(as_u32(parse_i128(field(a, 1))), as_u64(parse_i128(field(a, 2))), r64, status, d)
      end if
      if (status_ok(fname, a, err, o, u64_out, status, d, bad)) call same(fname, a, itext(u64_value(r64)), o, bad)
    case ("polygonal_index")
      call rm_polygonal_index(as_u32(parse_i128(field(a, 1))), as_u64(parse_i128(field(a, 2))), r64, found, status, d)
      if (status_ok(fname, a, err, o, .false., status, d, bad)) then
        if (found == 0) then
          call same(fname, a, "none", o, bad)
        else
          call same(fname, a, itext(u64_value(r64)), o, bad)
        end if
      end if
    case ("fibonacci_index")
      call rm_fibonacci_index(parse_i128(field(a, 1)), r32, found, status, d)
      if (status_ok(fname, a, err, o, .false., status, d, bad)) then
        if (found == 0) then
          call same(fname, a, "none", o, bad)
        else
          call same(fname, a, itext(int(r32, ik)), o, bad)
        end if
      end if
    case ("mobius")
      call rm_mobius(as_u64(parse_i128(field(a, 1))), r8, status, d)
      if (status_ok(fname, a, err, o, .false., status, d, bad)) call same(fname, a, itext(int(r8, ik)), o, bad)
    case ("omega", "big_omega")
      if (fname == "omega") then
        call rm_omega(as_u64(parse_i128(field(a, 1))), r32, status, d)
      else
        call rm_big_omega(as_u64(parse_i128(field(a, 1))), r32, status, d)
      end if
      if (status_ok(fname, a, err, o, .false., status, d, bad)) call same(fname, a, itext(int(r32, ik)), o, bad)
    case ("is_prime")
      call rm_is_prime(as_u64(parse_i128(field(a, 1))), r32, status, d)
      if (status_ok(fname, a, err, o, .false., status, d, bad)) then
        if (r32 == 1) then
          call same(fname, a, "true", o, bad)
        else
          call same(fname, a, "false", o, bad)
        end if
      end if
    case ("fibonacci_into", "partitions_into", "distinct_partitions_into", "primes_into")
      n = int(parse_i128(field(a, 1)))
      allocate (u1(n))
      u1 = 0
      select case (fname)
      case ("fibonacci_into")
        call rm_fibonacci_into(u1, status, d)
      case ("partitions_into")
        call rm_partitions_into(u1, status, d)
      case ("distinct_partitions_into")
        call rm_distinct_partitions_into(u1, status, d)
      case default
        call rm_primes_into(u1, status, d)
      end select
      if (status_ok(fname, a, err, o, list_above_u64(o), status, d, bad)) call same(fname, a, list_u64(u1, n), o, bad)
    case ("binomial_transform", "inverse_binomial_transform", "mobius_transform", "inverse_mobius_transform")
      s1 = parse_list(field(a, 1))
      n = int(parse_i128(field(a, 2)))
      allocate (s2(n))
      s2 = 0
      select case (fname)
      case ("binomial_transform")
        call rm_binomial_transform(s1, s2, status, d)
      case ("inverse_binomial_transform")
        call rm_inverse_binomial_transform(s1, s2, status, d)
      case ("mobius_transform")
        call rm_mobius_transform(s1, s2, status, d)
      case default
        call rm_inverse_mobius_transform(s1, s2, status, d)
      end select
      if (status_ok(fname, a, err, o, .false., status, d, bad)) call same(fname, a, list_i128(s2, n), o, bad)
    case ("euler_transform", "inverse_euler_transform")
      s1 = parse_list(field(a, 1))
      n = int(parse_i128(field(a, 2)))
      wl = int(parse_i128(field(a, 3)))
      allocate (s2(n), s3(wl))
      s2 = 0
      s3 = 0
      if (fname == "euler_transform") then
        call rm_euler_transform(s1, s2, s3, status, d)
      else
        call rm_inverse_euler_transform(s1, s2, s3, status, d)
      end if
      if (status_ok(fname, a, err, o, .false., status, d, bad)) call same(fname, a, list_i128(s2, n), o, bad)
    case ("berlekamp_massey")
      u1 = parse_u64_list(field(a, 1))
      n = int(parse_i128(field(a, 3)))
      wl = int(parse_i128(field(a, 4)))
      allocate (u2(n), u3(wl))
      u2 = 0
      u3 = 0
      call rm_berlekamp_massey(u1, as_u64(parse_i128(field(a, 2))), u2, u3, written, status, d)
      if (status_ok(fname, a, err, o, .false., status, d, bad)) then
        call same(fname, a, itext(int(written, ik))//";"//list_u64(u2, int(written)), o, bad)
      end if
    case ("guess_linear_recurrence")
      s1 = parse_list(field(a, 1))
      n = int(parse_i128(field(a, 2)))
      wl = int(parse_i128(field(a, 3)))
      allocate (s2(n), u3(wl))
      s2 = 0
      u3 = 0
      call rm_guess_linear_recurrence(s1, s2, u3, written, found, status, d)
      if (status_ok(fname, a, err, o, .false., status, d, bad)) then
        if (found == 0) then
          call same(fname, a, "none", o, bad)
        else
          call same(fname, a, itext(int(written, ik))//";"//list_i128(s2, int(written)), o, bad)
        end if
      end if
    case ("linear_recurrence_nth")
      s1 = parse_list(field(a, 1))
      s2 = parse_list(field(a, 2))
      wl = int(parse_i128(field(a, 4)))
      allocate (s3(wl))
      s3 = 0
      call rm_linear_recurrence_nth(s1, s2, as_u64(parse_i128(field(a, 3))), s3, r128, status, d)
      if (status_ok(fname, a, err, o, .false., status, d, bad)) call same(fname, a, itext(r128), o, bad)
    case ("linear_recurrence_nth_mod")
      u1 = parse_u64_list(field(a, 1))
      u2 = parse_u64_list(field(a, 2))
      wl = int(parse_i128(field(a, 5)))
      allocate (u3(wl))
      u3 = 0
      call rm_linear_recurrence_nth_mod(u1, u2, as_u64(parse_i128(field(a, 3))), &
                                        as_u64(parse_i128(field(a, 4))), u3, r64, status, d)
      if (status_ok(fname, a, err, o, .false., status, d, bad)) call same(fname, a, itext(u64_value(r64)), o, bad)
    case default
      bad = bad + 1
      call fail(fname, a, "no replay case for this function")
    end select
  end subroutine

  subroutine dispatch_u64_1(fname, n, out, status, d)
    character(len=*), intent(in) :: fname
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out) :: d
    select case (fname)
    case ("totient")
      call rm_totient(n, out, status, d)
    case ("divisor_count")
      call rm_divisor_count(n, out, status, d)
    case ("next_prime")
      call rm_next_prime(n, out, status, d)
    case default
      call rm_prev_prime(n, out, status, d)
    end select
  end subroutine

  subroutine dispatch_u32_1(fname, n, out, status, d)
    character(len=*), intent(in) :: fname
    integer(c_int32_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out) :: d
    select case (fname)
    case ("catalan")
      call rm_catalan(n, out, status, d)
    case ("bell")
      call rm_bell(n, out, status, d)
    case ("factorial")
      call rm_factorial(n, out, status, d)
    case ("double_factorial")
      call rm_double_factorial(n, out, status, d)
    case ("subfactorial")
      call rm_subfactorial(n, out, status, d)
    case ("fibonacci")
      call rm_fibonacci(n, out, status, d)
    case ("lucas")
      call rm_lucas(n, out, status, d)
    case default
      call rm_nth_prime(n, out, status, d)
    end select
  end subroutine

  !> Cases outside the fixture: the caller gets a status and the process goes on.
  subroutine extra_checks(bad)
    integer, intent(inout) :: bad
    integer(c_int32_t) :: status
    type(rm_error_detail) :: d
    integer(c_int64_t) :: r64
    integer(c_int64_t) :: tiny(1)
    integer(ik) :: none_in(0), none_out(0)

    call rm_totient(0_c_int64_t, r64, status)
    if (rm_error_kind(status) /= RM_INVALID_INPUT) then
      bad = bad + 1
      print '(a)', "FAIL totient(0) without detail"
    end if
    call rm_totient(0_c_int64_t, r64, status, d)
    if (rm_error_kind_name(status) /= "invalid_input" .or. rm_detail_field(d) /= "n" &
        .or. len(rm_detail_reason(d)) == 0) then
      bad = bad + 1
      print '(a)', "FAIL totient(0) detail text"
    end if
    call rm_factorial(100_c_int32_t, r64, status, d)
    kind_code = rm_error_kind(status)
    if (status == RM_OK .or. kind_code /= RM_OVERFLOW) then
      bad = bad + 1
      print '(a)', "FAIL factorial(100) must overflow"
    end if
    call rm_primes_into(tiny, status, d)
    if (status /= RM_OK .or. tiny(1) /= 2) then
      bad = bad + 1
      print '(a)', "FAIL primes_into one value"
    end if
    call rm_mobius_transform(none_in, none_out, status, d)
    if (status /= RM_OK) then
      bad = bad + 1
      print '(a)', "FAIL mobius_transform of an empty list"
    end if
    if (len(rm_version()) == 0) then
      bad = bad + 1
      print '(a)', "FAIL version text is empty"
    end if
    if (rm_u64_text(-1_c_int64_t) /= "18446744073709551615") then
      bad = bad + 1
      print '(a)', "FAIL rm_u64_text"
    end if
  end subroutine

end program replay
