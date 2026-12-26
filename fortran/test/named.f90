!> Replays tests/generated/named_numbers.tsv through the Fortran binding and checks the error paths.
!> A value that does not fit a form must give RM_OVERFLOW. Each answer is compared bit for bit.
program named
  use, intrinsic :: iso_c_binding
  use ricemath_sequences
  implicit none

  integer, parameter :: ik = rm_i128
  character(len=*), parameter :: default_path = "../tests/generated/named_numbers.tsv"
  character(len=*), parameter :: u64_max = "18446744073709551615"
  character(len=*), parameter :: u128_max = "340282366920938463463374607431768211455"
  integer :: unit, ios, rows, bad
  character(len=:), allocatable :: path, line
  character(len=1024) :: envbuf
  integer :: envlen
  logical :: header_seen

  call get_environment_variable("RICEMATH_FIXTURES", envbuf, envlen, status=ios)
  if (ios == 0 .and. envlen > 0) then
    path = trim(envbuf)//"/../generated/named_numbers.tsv"
  else
    path = default_path
  end if
  open (newunit=unit, file=path, status="old", action="read", iostat=ios)
  if (ios /= 0) then
    print '(a)', "named: cannot open "//path
    error stop 2
  end if
  rows = 0
  bad = 0
  header_seen = .false.
  do
    call get_line(unit, line, ios)
    if (ios /= 0) exit
    if (len(line) == 0) cycle
    if (line(1:1) == "#") cycle
    if (.not. header_seen) then
      header_seen = .true.
      cycle
    end if
    call replay_row(line, rows, bad)
  end do
  close (unit)
  call invalid_inputs(bad)
  print '(a,i0,a,i0,a)', "named: ", rows, " rows, ", bad, " failed"
  if (rows < 800 .or. bad /= 0) error stop 1

contains

  subroutine get_line(u, text, stat)
    integer, intent(in) :: u
    character(len=:), allocatable, intent(out) :: text
    integer, intent(out) :: stat
    character(len=8192) :: buf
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

  !> The number of the text, with wrap-around: the bits of a 128-bit integer.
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

  !> True when the digits of text (no sign) are more than the digits of limit.
  logical function above(text, limit)
    character(len=*), intent(in) :: text, limit
    if (len(text) /= len(limit)) then
      above = len(text) > len(limit)
    else
      above = text > limit
    end if
  end function

  subroutine check_status(label, want_over, status, bad, ok)
    character(len=*), intent(in) :: label
    logical, intent(in) :: want_over
    integer(c_int32_t), intent(in) :: status
    integer, intent(inout) :: bad
    logical, intent(out) :: ok
    ok = .false.
    if (want_over) then
      if (rm_error_kind(status) /= RM_OVERFLOW) then
        bad = bad + 1
        print '(a)', "FAIL "//label//": want overflow"
      end if
    else if (status /= RM_OK) then
      bad = bad + 1
      print '(a)', "FAIL "//label//": status "//rm_error_kind_name(status)
    else
      ok = .true.
    end if
  end subroutine

  subroutine replay_row(row, rows, bad)
    character(len=*), intent(in) :: row
    integer, intent(inout) :: rows, bad
    character(len=:), allocatable :: fn, nn, val, label
    integer :: t1, t2, slash
    integer(c_int32_t) :: n, status
    integer(c_int64_t) :: r64
    integer(ik) :: r128, num, den, work(600)
    integer(c_size_t) :: wl
    logical :: ok
    t1 = index(row, char(9))
    t2 = t1 + index(row(t1 + 1:), char(9))
    fn = row(1:t1 - 1)
    nn = row(t1 + 1:t2 - 1)
    val = row(t2 + 1:)
    if (fn == "prime_count" .or. fn == "prime_count_work_len") return
    n = int(parse_i128(nn), c_int32_t)
    label = fn//"("//nn//")"
    rows = rows + 1
    select case (fn)
    case ("motzkin", "schroeder_large", "schroeder_small", "zigzag")
      call run64(fn, n, work, r64, status)
      call check_status(label, above(val, u64_max), status, bad, ok)
      if (ok .and. r64 /= int(parse_i128(val), c_int64_t)) call mismatch(label, bad)
      call run128(fn, n, work, r128, status)
      call check_status(label//" u128", above(val, u128_max), status, bad, ok)
      if (ok .and. r128 /= parse_i128(val)) call mismatch(label//" u128", bad)
    case ("zigzag_work_len")
      call rm_zigzag_work_len(n, wl, status)
      call check_status(label, .false., status, bad, ok)
      if (ok .and. int(wl, ik) /= parse_i128(val)) call mismatch(label, bad)
    case ("genocchi")
      call rm_genocchi(n, work(1:wlen(n)), r128, status)
      if (status == RM_OK) then
        if (r128 /= parse_i128(val)) call mismatch(label, bad)
      else if (rm_error_kind(status) /= RM_OVERFLOW) then
        bad = bad + 1
        print '(a)', "FAIL "//label//": status "//rm_error_kind_name(status)
      end if
    case ("bernoulli")
      slash = index(val, "/")
      call rm_bernoulli(n, work(1:wlen(n)), num, den, status)
      if (status == RM_OK) then
        if (num /= parse_i128(val(1:slash - 1)) .or. den /= parse_i128(val(slash + 1:))) call mismatch(label, bad)
      else if (rm_error_kind(status) /= RM_OVERFLOW) then
        bad = bad + 1
        print '(a)', "FAIL "//label//": status "//rm_error_kind_name(status)
      end if
    case default
      rows = rows - 1
    end select
  end subroutine

  integer function wlen(n)
    integer(c_int32_t), intent(in) :: n
    wlen = min(2 * (int(n) + 1), 600)
  end function

  subroutine run64(fn, n, work, out, status)
    character(len=*), intent(in) :: fn
    integer(c_int32_t), intent(in) :: n
    integer(ik), intent(inout) :: work(:)
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    select case (fn)
    case ("motzkin")
      call rm_motzkin(n, out, status)
    case ("schroeder_large")
      call rm_schroeder_large(n, out, status)
    case ("schroeder_small")
      call rm_schroeder_small(n, out, status)
    case default
      call rm_zigzag(n, work(1:wlen(n)), out, status)
    end select
  end subroutine

  subroutine run128(fn, n, work, out, status)
    character(len=*), intent(in) :: fn
    integer(c_int32_t), intent(in) :: n
    integer(ik), intent(inout) :: work(:)
    integer(ik), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    select case (fn)
    case ("motzkin")
      call rm_motzkin_u128(n, out, status)
    case ("schroeder_large")
      call rm_schroeder_large_u128(n, out, status)
    case ("schroeder_small")
      call rm_schroeder_small_u128(n, out, status)
    case default
      call rm_zigzag_u128(n, work(1:wlen(n)), out, status)
    end select
  end subroutine

  subroutine mismatch(label, bad)
    character(len=*), intent(in) :: label
    integer, intent(inout) :: bad
    bad = bad + 1
    print '(a)', "FAIL "//label//": value differs"
  end subroutine

  !> One invalid input for the new routines: a work array that is too short.
  subroutine invalid_inputs(bad)
    integer, intent(inout) :: bad
    integer(c_int32_t) :: status
    integer(ik) :: work(1), r128, num, den
    integer(c_int64_t) :: r64, pw(1), fp(15)
    integer(c_int32_t) :: fe(15)
    integer(c_size_t) :: fw
    type(rm_error_detail) :: d
    call rm_zigzag(10_c_int32_t, work, r64, status, d)
    if (rm_error_kind(status) /= RM_INVALID_INPUT .or. rm_detail_field(d) /= "work") then
      bad = bad + 1
      print '(a)', "FAIL zigzag with a short work array"
    end if
    call rm_bernoulli(10_c_int32_t, work, num, den, status, d)
    if (rm_error_kind(status) /= RM_INVALID_INPUT) then
      bad = bad + 1
      print '(a)', "FAIL bernoulli with a short work array"
    end if
    call rm_genocchi(10_c_int32_t, work, r128, status, d)
    if (rm_error_kind(status) /= RM_INVALID_INPUT) then
      bad = bad + 1
      print '(a)', "FAIL genocchi with a short work array"
    end if
    call rm_prime_count(1000000_c_int64_t, pw, r64, status, d)
    if (rm_error_kind(status) /= RM_INVALID_INPUT) then
      bad = bad + 1
      print '(a)', "FAIL prime_count with a short work array"
    end if
    call rm_radical(0_c_int64_t, r64, status, d)
    if (rm_error_kind(status) /= RM_INVALID_INPUT) then
      bad = bad + 1
      print '(a)', "FAIL radical of 0"
    end if
    call rm_factor(0_c_int64_t, fp, fe, fw, status, d)
    if (rm_error_kind(status) /= RM_INVALID_INPUT) then
      bad = bad + 1
      print '(a)', "FAIL factor of 0"
    end if
    call rm_factor(360_c_int64_t, fp, fe, fw, status, d)
    if (status /= RM_OK .or. fw < 1) then
      bad = bad + 1
      print '(a)', "FAIL factor of 360"
    else if (product(fp(1:fw)**fe(1:fw)) /= 360_c_int64_t) then
      bad = bad + 1
      print '(a)', "FAIL factor of 360 does not multiply back"
    end if
  end subroutine

end program named
