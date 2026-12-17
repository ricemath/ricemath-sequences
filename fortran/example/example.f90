!> A complete example: a binomial coefficient, a prime test, and a refused input.
program example
  use, intrinsic :: iso_c_binding
  use ricemath_sequences
  implicit none
  integer(c_int64_t) :: ways, t
  integer(c_int32_t) :: status, prime_flag
  type(rm_error_detail) :: detail

  call rm_binomial(12_c_int64_t, 5_c_int64_t, ways, status)
  if (status == RM_OK) print '(a,a)', "choose 5 of 12: ", rm_u64_text(ways)

  call rm_is_prime(1000000007_c_int64_t, prime_flag, status)
  if (status == RM_OK .and. prime_flag == 1) print '(a)', "1000000007 is prime"

  call rm_totient(0_c_int64_t, t, status, detail)
  if (status /= RM_OK) then
    print '(a,a,a,a)', "error: ", rm_error_kind_name(status), " in ", rm_detail_field(detail)
  end if

  call rm_factorial(100_c_int32_t, t, status)
  if (status /= RM_OK) print '(a,a)', "error: ", rm_error_kind_name(status)
end program example
