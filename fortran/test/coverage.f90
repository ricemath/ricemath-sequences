!> Reads the C header and fails when a function has no binding in the module source.
!> A binding is a line of the module with the name "rm_sequences_<name>". The list of
!> exceptions is empty: each function of the header has a routine.
program coverage
  implicit none
  character(len=*), parameter :: header_path = "../capi/include/ricemath_sequences.h"
  character(len=*), parameter :: module_path = "src/ricemath_sequences.f90"
  character(len=:), allocatable :: header, source, name
  integer :: pos, start, stop_at, missing, found
  header = slurp(header_path)
  source = slurp(module_path)
  missing = 0
  found = 0
  pos = 1
  do
    start = index(header(pos:), "rm_sequences_")
    if (start == 0) exit
    start = pos + start - 1 + len("rm_sequences_")
    stop_at = start
    do while (stop_at <= len(header))
      if (.not. (header(stop_at:stop_at) >= "a" .and. header(stop_at:stop_at) <= "z" &
          .or. header(stop_at:stop_at) >= "0" .and. header(stop_at:stop_at) <= "9" &
          .or. header(stop_at:stop_at) == "_")) exit
      stop_at = stop_at + 1
    end do
    name = header(start:stop_at - 1)
    pos = stop_at
    if (stop_at > len(header)) exit
    if (header(stop_at:stop_at) /= "(") cycle
    found = found + 1
    if (index(source, 'bind(C, name="rm_sequences_'//name//'")') == 0) then
      missing = missing + 1
      print '(a)', "coverage: no Fortran binding for "//name
    end if
  end do
  print '(a,i0,a,i0,a)', "coverage: ", found, " header functions, ", missing, " without a binding"
  if (found < 40 .or. missing /= 0) error stop 1

contains

  function slurp(path) result(text)
    character(len=*), intent(in) :: path
    character(len=:), allocatable :: text
    integer :: unit, ios, n
    character(len=4096) :: buf
    open (newunit=unit, file=path, status="old", action="read", iostat=ios)
    if (ios /= 0) then
      print '(a)', "coverage: cannot open "//path
      error stop 2
    end if
    text = ""
    do
      read (unit, '(a)', advance="no", size=n, iostat=ios) buf
      if (n > 0) text = text//buf(1:n)
      if (is_iostat_eor(ios)) then
        text = text//char(10)
        cycle
      end if
      if (ios /= 0) exit
    end do
    close (unit)
  end function

end program coverage
