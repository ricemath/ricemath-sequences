!> Fortran binding of the ricemath sequences C library (capi/include/ricemath_sequences.h).
!>
!> Every routine returns `status` (zero is success). The process never stops on a bad input.
!> Use `rm_error_kind` and `rm_error_kind_name` to read a status. Values of C unsigned types
!> (u32, u64, u128) are held in the signed Fortran integer of the same size: the bits are the
!> same. Use `rm_u64_text` to print a u64.
module ricemath_sequences
  use, intrinsic :: iso_c_binding
  implicit none
  private

  integer, parameter, public :: rm_i128 = selected_int_kind(38)
  integer(c_int32_t), parameter, public :: RM_OK = 0, RM_INVALID_INPUT = 1, RM_OVERFLOW = 2, &
    RM_NO_VALUE = 3, RM_NULL_POINTER = 4, RM_PANIC = 5, RM_UNKNOWN_ERROR = 6

  !> Caller-owned error detail (same layout as RmSequencesErrorDetail).
  type, bind(C), public :: rm_error_detail
    integer(c_int32_t) :: code = 0
    integer(c_int32_t) :: set = 0
    integer(c_int64_t) :: expected = 0
    integer(c_int64_t) :: found = 0
    integer(c_int64_t) :: index = 0
    real(c_double) :: expected_value = 0
    real(c_double) :: found_value = 0
    character(kind=c_char) :: field(32) = c_null_char
    character(kind=c_char) :: reason(128) = c_null_char
  end type rm_error_detail

  public :: rm_error_kind, rm_error_kind_name, rm_version, rm_detail_field, rm_detail_reason, rm_u64_text
  public :: rm_totient, rm_divisor_count, rm_mobius, rm_divisor_sigma, rm_omega, rm_big_omega, rm_binomial, rm_catalan, rm_bell, rm_factorial, rm_double_factorial, rm_subfactorial, rm_fibonacci, rm_lucas, rm_nth_prime, rm_stirling2, rm_stirling1, rm_polygonal, rm_pyramidal, rm_polygonal_index, rm_berlekamp_massey, rm_euler_transform, rm_inverse_euler_transform, rm_fibonacci_into, rm_partitions_into, rm_distinct_partitions_into, rm_primes_into, rm_fibonacci_index, rm_guess_linear_recurrence, rm_linear_recurrence_nth, rm_linear_recurrence_nth_mod, rm_is_prime, rm_next_prime, rm_prev_prime, rm_binomial_transform, rm_inverse_binomial_transform, rm_mobius_transform, rm_inverse_mobius_transform
  public :: rm_motzkin, rm_motzkin_u128, rm_schroeder_large, rm_schroeder_large_u128, rm_schroeder_small, rm_schroeder_small_u128, rm_zigzag, rm_zigzag_u128, rm_zigzag_work_len, rm_bernoulli, rm_genocchi, rm_prime_count_work_len, rm_prime_count
  public :: rm_is_prime_u128, rm_factor, rm_factor_u128, rm_radical, rm_abc_quality

  interface
    integer(c_int32_t) function c_error_kind(code) bind(C, name="rm_sequences_error_kind")
      import :: c_int32_t
      integer(c_int32_t), value :: code
    end function
    type(c_ptr) function c_error_kind_name(code) bind(C, name="rm_sequences_error_kind_name")
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: code
    end function
    type(c_ptr) function c_version() bind(C, name="rm_sequences_version")
      import :: c_ptr
    end function
    integer(c_int32_t) function c_totient(n, out, detail) bind(C, name="rm_sequences_totient")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_divisor_count(n, out, detail) bind(C, name="rm_sequences_divisor_count")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_mobius(n, out, detail) bind(C, name="rm_sequences_mobius")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t), value :: n
      integer(c_int8_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_divisor_sigma(k, n, out, detail) bind(C, name="rm_sequences_divisor_sigma")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: k
      integer(c_int64_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_omega(n, out, detail) bind(C, name="rm_sequences_omega")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t), value :: n
      integer(c_int32_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_big_omega(n, out, detail) bind(C, name="rm_sequences_big_omega")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t), value :: n
      integer(c_int32_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_binomial(n, k, out, detail) bind(C, name="rm_sequences_binomial")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t), value :: n
      integer(c_int64_t), value :: k
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_catalan(n, out, detail) bind(C, name="rm_sequences_catalan")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_bell(n, out, detail) bind(C, name="rm_sequences_bell")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_factorial(n, out, detail) bind(C, name="rm_sequences_factorial")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_double_factorial(n, out, detail) bind(C, name="rm_sequences_double_factorial")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_subfactorial(n, out, detail) bind(C, name="rm_sequences_subfactorial")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_fibonacci(n, out, detail) bind(C, name="rm_sequences_fibonacci")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_lucas(n, out, detail) bind(C, name="rm_sequences_lucas")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_nth_prime(n, out, detail) bind(C, name="rm_sequences_nth_prime")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_stirling2(n, k, out, detail) bind(C, name="rm_sequences_stirling2")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(c_int32_t), value :: k
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_stirling1(n, k, out, detail) bind(C, name="rm_sequences_stirling1")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(c_int32_t), value :: k
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_polygonal(s, n, out, detail) bind(C, name="rm_sequences_polygonal")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: s
      integer(c_int64_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_pyramidal(s, n, out, detail) bind(C, name="rm_sequences_pyramidal")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: s
      integer(c_int64_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_polygonal_index(s, x, out, found, detail) bind(C, name="rm_sequences_polygonal_index")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: s
      integer(c_int64_t), value :: x
      integer(c_int64_t), intent(out) :: out
      integer(c_int32_t), intent(out) :: found
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_berlekamp_massey(seq, seq_len, p, out, out_len, work, work_len, written, detail) bind(C, name="rm_sequences_berlekamp_massey")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t), intent(in) :: seq(*)
      integer(c_size_t), value :: seq_len
      integer(c_int64_t), value :: p
      integer(c_int64_t) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_int64_t) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_size_t), intent(out) :: written
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_euler_transform(a, a_len, out, out_len, work, work_len, detail) bind(C, name="rm_sequences_euler_transform")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(rm_i128), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      integer(rm_i128) :: out(*)
      integer(c_size_t), value :: out_len
      integer(rm_i128) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_inverse_euler_transform(b, b_len, out, out_len, work, work_len, detail) bind(C, name="rm_sequences_inverse_euler_transform")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(rm_i128), intent(in) :: b(*)
      integer(c_size_t), value :: b_len
      integer(rm_i128) :: out(*)
      integer(c_size_t), value :: out_len
      integer(rm_i128) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_fibonacci_into(out, out_len, detail) bind(C, name="rm_sequences_fibonacci_into")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_partitions_into(out, out_len, detail) bind(C, name="rm_sequences_partitions_into")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_distinct_partitions_into(out, out_len, detail) bind(C, name="rm_sequences_distinct_partitions_into")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_primes_into(out, out_len, detail) bind(C, name="rm_sequences_primes_into")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_fibonacci_index(x, out, found, detail) bind(C, name="rm_sequences_fibonacci_index")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(rm_i128), value :: x
      integer(c_int32_t), intent(out) :: out
      integer(c_int32_t), intent(out) :: found
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_guess_linear_recurrence(seq, seq_len, out, out_len, work, work_len, written, found, detail) bind(C, name="rm_sequences_guess_linear_recurrence")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(rm_i128), intent(in) :: seq(*)
      integer(c_size_t), value :: seq_len
      integer(rm_i128) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_int64_t) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_size_t), intent(out) :: written
      integer(c_int32_t), intent(out) :: found
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_linear_recurrence_nth(coeffs, coeffs_len, init, init_len, n, work, work_len, out, detail) bind(C, name="rm_sequences_linear_recurrence_nth")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(rm_i128), intent(in) :: coeffs(*)
      integer(c_size_t), value :: coeffs_len
      integer(rm_i128), intent(in) :: init(*)
      integer(c_size_t), value :: init_len
      integer(c_int64_t), value :: n
      integer(rm_i128) :: work(*)
      integer(c_size_t), value :: work_len
      integer(rm_i128), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_linear_recurrence_nth_mod(coeffs, coeffs_len, init, init_len, n, p, work, work_len, out, detail) bind(C, name="rm_sequences_linear_recurrence_nth_mod")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t), intent(in) :: coeffs(*)
      integer(c_size_t), value :: coeffs_len
      integer(c_int64_t), intent(in) :: init(*)
      integer(c_size_t), value :: init_len
      integer(c_int64_t), value :: n
      integer(c_int64_t), value :: p
      integer(c_int64_t) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_is_prime(n, out, detail) bind(C, name="rm_sequences_is_prime")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t), value :: n
      integer(c_int32_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_next_prime(n, out, detail) bind(C, name="rm_sequences_next_prime")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_prev_prime(n, out, detail) bind(C, name="rm_sequences_prev_prime")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_binomial_transform(a, a_len, out, out_len, detail) bind(C, name="rm_sequences_binomial_transform")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(rm_i128), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      integer(rm_i128) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_inverse_binomial_transform(a, a_len, out, out_len, detail) bind(C, name="rm_sequences_inverse_binomial_transform")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(rm_i128), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      integer(rm_i128) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_mobius_transform(a, a_len, out, out_len, detail) bind(C, name="rm_sequences_mobius_transform")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(rm_i128), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      integer(rm_i128) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_inverse_mobius_transform(a, a_len, out, out_len, detail) bind(C, name="rm_sequences_inverse_mobius_transform")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(rm_i128), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      integer(rm_i128) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_motzkin(n, out, detail) bind(C, name="rm_sequences_motzkin")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_is_prime_u128(n, out, detail) bind(C, name="rm_sequences_is_prime_u128")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(rm_i128), value :: n
      integer(c_int32_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_factor(n, primes, exponents, out_len, written, detail) bind(C, name="rm_sequences_factor")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t), value :: n
      integer(c_int64_t), intent(out) :: primes(*)
      integer(c_int32_t), intent(out) :: exponents(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(out) :: written
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_factor_u128(n, max_steps, primes, exponents, out_len, written, rest, detail) &
        bind(C, name="rm_sequences_factor_u128")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(rm_i128), value :: n
      integer(c_int64_t), value :: max_steps
      integer(rm_i128), intent(out) :: primes(*)
      integer(c_int32_t), intent(out) :: exponents(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(out) :: written
      integer(rm_i128), intent(out) :: rest
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_radical(n, out, detail) bind(C, name="rm_sequences_radical")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_abc_quality(a, b, c, out, detail) bind(C, name="rm_sequences_abc_quality")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, c_double, rm_i128, rm_error_detail
      integer(c_int64_t), value :: a, b, c
      real(c_double), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_motzkin_u128(n, out, detail) bind(C, name="rm_sequences_motzkin_u128")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(rm_i128), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_schroeder_large(n, out, detail) bind(C, name="rm_sequences_schroeder_large")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_schroeder_large_u128(n, out, detail) bind(C, name="rm_sequences_schroeder_large_u128")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(rm_i128), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_schroeder_small(n, out, detail) bind(C, name="rm_sequences_schroeder_small")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_schroeder_small_u128(n, out, detail) bind(C, name="rm_sequences_schroeder_small_u128")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(rm_i128), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_zigzag(n, work, work_len, out, detail) bind(C, name="rm_sequences_zigzag")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(rm_i128) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_zigzag_u128(n, work, work_len, out, detail) bind(C, name="rm_sequences_zigzag_u128")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(rm_i128) :: work(*)
      integer(c_size_t), value :: work_len
      integer(rm_i128), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_zigzag_work_len(n, out, detail) bind(C, name="rm_sequences_zigzag_work_len")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(c_size_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_bernoulli(n, work, work_len, numerator, denominator, detail) bind(C, name="rm_sequences_bernoulli")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(rm_i128) :: work(*)
      integer(c_size_t), value :: work_len
      integer(rm_i128), intent(out) :: numerator
      integer(rm_i128), intent(out) :: denominator
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_genocchi(n, work, work_len, out, detail) bind(C, name="rm_sequences_genocchi")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int32_t), value :: n
      integer(rm_i128) :: work(*)
      integer(c_size_t), value :: work_len
      integer(rm_i128), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_prime_count_work_len(x, out, detail) bind(C, name="rm_sequences_prime_count_work_len")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t), value :: x
      integer(c_size_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
    integer(c_int32_t) function c_prime_count(x, work, work_len, out, detail) bind(C, name="rm_sequences_prime_count")
      import :: c_int32_t, c_int64_t, c_int8_t, c_size_t, rm_i128, rm_error_detail
      integer(c_int64_t), value :: x
      integer(c_int64_t) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_int64_t), intent(out) :: out
      type(rm_error_detail) :: detail
    end function
  end interface

contains

  !> The error kind (0 to 6) of a status.
  integer(c_int32_t) function rm_error_kind(status)
    integer(c_int32_t), intent(in) :: status
    rm_error_kind = c_error_kind(status)
  end function

  !> The name of an error kind, for example "Overflow".
  function rm_error_kind_name(status) result(name)
    integer(c_int32_t), intent(in) :: status
    character(len=:), allocatable :: name
    name = c_text(c_error_kind_name(status))
  end function

  !> The version of the library.
  function rm_version() result(text)
    character(len=:), allocatable :: text
    text = c_text(c_version())
  end function

  function c_text(p) result(text)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: chars(:)
    integer :: i, n
    if (.not. c_associated(p)) then
      text = ""
      return
    end if
    call c_f_pointer(p, chars, [4096])
    n = 0
    do i = 1, 4096
      if (chars(i) == c_null_char) exit
      n = i
    end do
    allocate (character(len=n) :: text)
    do i = 1, n
      text(i:i) = chars(i)
    end do
  end function

  !> The name of the input that was refused (empty when there is none).
  function rm_detail_field(detail) result(text)
    type(rm_error_detail), intent(in) :: detail
    character(len=:), allocatable :: text
    text = chars_text(detail%field)
  end function

  !> The reason text of an error detail.
  function rm_detail_reason(detail) result(text)
    type(rm_error_detail), intent(in) :: detail
    character(len=:), allocatable :: text
    text = chars_text(detail%reason)
  end function

  function chars_text(chars) result(text)
    character(kind=c_char), intent(in) :: chars(:)
    character(len=:), allocatable :: text
    integer :: i, n
    n = 0
    do i = 1, size(chars)
      if (chars(i) == c_null_char) exit
      n = i
    end do
    allocate (character(len=n) :: text)
    do i = 1, n
      text(i:i) = chars(i)
    end do
  end function

  !> The decimal text of a u64 that is held in a signed integer.
  function rm_u64_text(v) result(text)
    integer(c_int64_t), intent(in) :: v
    character(len=:), allocatable :: text
    integer(rm_i128) :: w
    character(len=40) :: buf
    w = int(v, rm_i128)
    if (w < 0) w = w + 2_rm_i128**64
    write (buf, '(i0)') w
    text = trim(buf)
  end function

  !> Calls rm_sequences_totient. Inputs, buffers and results are as in the C header.
  subroutine rm_totient(n, out, status, detail)
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_totient(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_divisor_count. Inputs, buffers and results are as in the C header.
  subroutine rm_divisor_count(n, out, status, detail)
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_divisor_count(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_mobius. Inputs, buffers and results are as in the C header.
  subroutine rm_mobius(n, out, status, detail)
    integer(c_int64_t), intent(in) :: n
    integer(c_int8_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_mobius(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_divisor_sigma. Inputs, buffers and results are as in the C header.
  subroutine rm_divisor_sigma(k, n, out, status, detail)
    integer(c_int32_t), intent(in) :: k
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_divisor_sigma(k, n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_omega. Inputs, buffers and results are as in the C header.
  subroutine rm_omega(n, out, status, detail)
    integer(c_int64_t), intent(in) :: n
    integer(c_int32_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_omega(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_big_omega. Inputs, buffers and results are as in the C header.
  subroutine rm_big_omega(n, out, status, detail)
    integer(c_int64_t), intent(in) :: n
    integer(c_int32_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_big_omega(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_binomial. Inputs, buffers and results are as in the C header.
  subroutine rm_binomial(n, k, out, status, detail)
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: k
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_binomial(n, k, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_catalan. Inputs, buffers and results are as in the C header.
  subroutine rm_catalan(n, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_catalan(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_bell. Inputs, buffers and results are as in the C header.
  subroutine rm_bell(n, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_bell(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_factorial. Inputs, buffers and results are as in the C header.
  subroutine rm_factorial(n, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_factorial(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_double_factorial. Inputs, buffers and results are as in the C header.
  subroutine rm_double_factorial(n, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_double_factorial(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_subfactorial. Inputs, buffers and results are as in the C header.
  subroutine rm_subfactorial(n, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_subfactorial(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_fibonacci. Inputs, buffers and results are as in the C header.
  subroutine rm_fibonacci(n, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_fibonacci(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_lucas. Inputs, buffers and results are as in the C header.
  subroutine rm_lucas(n, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_lucas(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_nth_prime. Inputs, buffers and results are as in the C header.
  subroutine rm_nth_prime(n, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_nth_prime(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_stirling2. Inputs, buffers and results are as in the C header.
  subroutine rm_stirling2(n, k, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(c_int32_t), intent(in) :: k
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_stirling2(n, k, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_stirling1. Inputs, buffers and results are as in the C header.
  subroutine rm_stirling1(n, k, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(c_int32_t), intent(in) :: k
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_stirling1(n, k, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_polygonal. Inputs, buffers and results are as in the C header.
  subroutine rm_polygonal(s, n, out, status, detail)
    integer(c_int32_t), intent(in) :: s
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_polygonal(s, n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_pyramidal. Inputs, buffers and results are as in the C header.
  subroutine rm_pyramidal(s, n, out, status, detail)
    integer(c_int32_t), intent(in) :: s
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_pyramidal(s, n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_polygonal_index. Inputs, buffers and results are as in the C header.
  subroutine rm_polygonal_index(s, x, out, found, status, detail)
    integer(c_int32_t), intent(in) :: s
    integer(c_int64_t), intent(in) :: x
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: found
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    found = 0
    status = c_polygonal_index(s, x, out, found, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_berlekamp_massey. Inputs, buffers and results are as in the C header.
  subroutine rm_berlekamp_massey(seq, p, out, work, written, status, detail)
    integer(c_int64_t), intent(in) :: seq(:)
    integer(c_int64_t), intent(in) :: p
    integer(c_int64_t), intent(inout) :: out(:)
    integer(c_int64_t), intent(inout) :: work(:)
    integer(c_size_t), intent(out) :: written
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    written = 0
    status = c_berlekamp_massey(seq, int(size(seq), c_size_t), p, out, int(size(out), c_size_t), work, int(size(work), c_size_t), written, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_euler_transform. Inputs, buffers and results are as in the C header.
  subroutine rm_euler_transform(a, out, work, status, detail)
    integer(rm_i128), intent(in) :: a(:)
    integer(rm_i128), intent(inout) :: out(:)
    integer(rm_i128), intent(inout) :: work(:)
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    status = c_euler_transform(a, int(size(a), c_size_t), out, int(size(out), c_size_t), work, int(size(work), c_size_t), d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_inverse_euler_transform. Inputs, buffers and results are as in the C header.
  subroutine rm_inverse_euler_transform(b, out, work, status, detail)
    integer(rm_i128), intent(in) :: b(:)
    integer(rm_i128), intent(inout) :: out(:)
    integer(rm_i128), intent(inout) :: work(:)
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    status = c_inverse_euler_transform(b, int(size(b), c_size_t), out, int(size(out), c_size_t), work, int(size(work), c_size_t), d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_fibonacci_into. Inputs, buffers and results are as in the C header.
  subroutine rm_fibonacci_into(out, status, detail)
    integer(c_int64_t), intent(inout) :: out(:)
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    status = c_fibonacci_into(out, int(size(out), c_size_t), d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_partitions_into. Inputs, buffers and results are as in the C header.
  subroutine rm_partitions_into(out, status, detail)
    integer(c_int64_t), intent(inout) :: out(:)
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    status = c_partitions_into(out, int(size(out), c_size_t), d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_distinct_partitions_into. Inputs, buffers and results are as in the C header.
  subroutine rm_distinct_partitions_into(out, status, detail)
    integer(c_int64_t), intent(inout) :: out(:)
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    status = c_distinct_partitions_into(out, int(size(out), c_size_t), d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_primes_into. Inputs, buffers and results are as in the C header.
  subroutine rm_primes_into(out, status, detail)
    integer(c_int64_t), intent(inout) :: out(:)
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    status = c_primes_into(out, int(size(out), c_size_t), d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_fibonacci_index. Inputs, buffers and results are as in the C header.
  subroutine rm_fibonacci_index(x, out, found, status, detail)
    integer(rm_i128), intent(in) :: x
    integer(c_int32_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: found
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    found = 0
    status = c_fibonacci_index(x, out, found, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_guess_linear_recurrence. Inputs, buffers and results are as in the C header.
  subroutine rm_guess_linear_recurrence(seq, out, work, written, found, status, detail)
    integer(rm_i128), intent(in) :: seq(:)
    integer(rm_i128), intent(inout) :: out(:)
    integer(c_int64_t), intent(inout) :: work(:)
    integer(c_size_t), intent(out) :: written
    integer(c_int32_t), intent(out) :: found
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    written = 0
    found = 0
    status = c_guess_linear_recurrence(seq, int(size(seq), c_size_t), out, int(size(out), c_size_t), work, int(size(work), c_size_t), written, found, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_linear_recurrence_nth. Inputs, buffers and results are as in the C header.
  subroutine rm_linear_recurrence_nth(coeffs, init, n, work, out, status, detail)
    integer(rm_i128), intent(in) :: coeffs(:)
    integer(rm_i128), intent(in) :: init(:)
    integer(c_int64_t), intent(in) :: n
    integer(rm_i128), intent(inout) :: work(:)
    integer(rm_i128), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_linear_recurrence_nth(coeffs, int(size(coeffs), c_size_t), init, int(size(init), c_size_t), n, work, int(size(work), c_size_t), out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_linear_recurrence_nth_mod. Inputs, buffers and results are as in the C header.
  subroutine rm_linear_recurrence_nth_mod(coeffs, init, n, p, work, out, status, detail)
    integer(c_int64_t), intent(in) :: coeffs(:)
    integer(c_int64_t), intent(in) :: init(:)
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: p
    integer(c_int64_t), intent(inout) :: work(:)
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_linear_recurrence_nth_mod(coeffs, int(size(coeffs), c_size_t), init, int(size(init), c_size_t), n, p, work, int(size(work), c_size_t), out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_is_prime. Inputs, buffers and results are as in the C header.
  subroutine rm_is_prime(n, out, status, detail)
    integer(c_int64_t), intent(in) :: n
    integer(c_int32_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_is_prime(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_next_prime. Inputs, buffers and results are as in the C header.
  subroutine rm_next_prime(n, out, status, detail)
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_next_prime(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_prev_prime. Inputs, buffers and results are as in the C header.
  subroutine rm_prev_prime(n, out, status, detail)
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_prev_prime(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_binomial_transform. Inputs, buffers and results are as in the C header.
  subroutine rm_binomial_transform(a, out, status, detail)
    integer(rm_i128), intent(in) :: a(:)
    integer(rm_i128), intent(inout) :: out(:)
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    status = c_binomial_transform(a, int(size(a), c_size_t), out, int(size(out), c_size_t), d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_inverse_binomial_transform. Inputs, buffers and results are as in the C header.
  subroutine rm_inverse_binomial_transform(a, out, status, detail)
    integer(rm_i128), intent(in) :: a(:)
    integer(rm_i128), intent(inout) :: out(:)
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    status = c_inverse_binomial_transform(a, int(size(a), c_size_t), out, int(size(out), c_size_t), d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_mobius_transform. Inputs, buffers and results are as in the C header.
  subroutine rm_mobius_transform(a, out, status, detail)
    integer(rm_i128), intent(in) :: a(:)
    integer(rm_i128), intent(inout) :: out(:)
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    status = c_mobius_transform(a, int(size(a), c_size_t), out, int(size(out), c_size_t), d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_inverse_mobius_transform. Inputs, buffers and results are as in the C header.
  subroutine rm_inverse_mobius_transform(a, out, status, detail)
    integer(rm_i128), intent(in) :: a(:)
    integer(rm_i128), intent(inout) :: out(:)
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    status = c_inverse_mobius_transform(a, int(size(a), c_size_t), out, int(size(out), c_size_t), d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_motzkin. Inputs, buffers and results are as in the C header.
  subroutine rm_motzkin(n, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_motzkin(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_is_prime_u128. Inputs, buffers and results are as in the C header.
  subroutine rm_is_prime_u128(n, out, status, detail)
    integer(rm_i128), intent(in) :: n
    integer(c_int32_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_is_prime_u128(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_factor. The capacity is the size of primes; written counts the entries set.
  subroutine rm_factor(n, primes, exponents, written, status, detail)
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: primes(:)
    integer(c_int32_t), intent(out) :: exponents(:)
    integer(c_size_t), intent(out) :: written
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    written = 0
    status = c_factor(n, primes, exponents, int(min(size(primes), size(exponents)), c_size_t), written, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_factor_u128. The capacity is the size of primes; rest is 1 when complete.
  subroutine rm_factor_u128(n, max_steps, primes, exponents, written, rest, status, detail)
    integer(rm_i128), intent(in) :: n
    integer(c_int64_t), intent(in) :: max_steps
    integer(rm_i128), intent(out) :: primes(:)
    integer(c_int32_t), intent(out) :: exponents(:)
    integer(c_size_t), intent(out) :: written
    integer(rm_i128), intent(out) :: rest
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    written = 0
    rest = 0
    status = c_factor_u128(n, max_steps, primes, exponents, int(min(size(primes), size(exponents)), c_size_t), written, rest, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_radical. Inputs, buffers and results are as in the C header.
  subroutine rm_radical(n, out, status, detail)
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_radical(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_abc_quality. Inputs, buffers and results are as in the C header.
  subroutine rm_abc_quality(a, b, c, out, status, detail)
    integer(c_int64_t), intent(in) :: a, b, c
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_abc_quality(a, b, c, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_motzkin_u128. Inputs, buffers and results are as in the C header.
  subroutine rm_motzkin_u128(n, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(rm_i128), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_motzkin_u128(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_schroeder_large. Inputs, buffers and results are as in the C header.
  subroutine rm_schroeder_large(n, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_schroeder_large(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_schroeder_large_u128. Inputs, buffers and results are as in the C header.
  subroutine rm_schroeder_large_u128(n, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(rm_i128), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_schroeder_large_u128(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_schroeder_small. Inputs, buffers and results are as in the C header.
  subroutine rm_schroeder_small(n, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_schroeder_small(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_schroeder_small_u128. Inputs, buffers and results are as in the C header.
  subroutine rm_schroeder_small_u128(n, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(rm_i128), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_schroeder_small_u128(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_zigzag. Inputs, buffers and results are as in the C header.
  subroutine rm_zigzag(n, work, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(rm_i128), intent(inout) :: work(:)
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_zigzag(n, work, int(size(work), c_size_t), out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_zigzag_u128. Inputs, buffers and results are as in the C header.
  subroutine rm_zigzag_u128(n, work, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(rm_i128), intent(inout) :: work(:)
    integer(rm_i128), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_zigzag_u128(n, work, int(size(work), c_size_t), out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_zigzag_work_len. Inputs, buffers and results are as in the C header.
  subroutine rm_zigzag_work_len(n, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(c_size_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_zigzag_work_len(n, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_bernoulli. The denominator is a u128 held in a signed integer of the same size.
  subroutine rm_bernoulli(n, work, numerator, denominator, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(rm_i128), intent(inout) :: work(:)
    integer(rm_i128), intent(out) :: numerator
    integer(rm_i128), intent(out) :: denominator
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    numerator = 0
    denominator = 0
    status = c_bernoulli(n, work, int(size(work), c_size_t), numerator, denominator, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_genocchi. Inputs, buffers and results are as in the C header.
  subroutine rm_genocchi(n, work, out, status, detail)
    integer(c_int32_t), intent(in) :: n
    integer(rm_i128), intent(inout) :: work(:)
    integer(rm_i128), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_genocchi(n, work, int(size(work), c_size_t), out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_prime_count_work_len. Inputs, buffers and results are as in the C header.
  subroutine rm_prime_count_work_len(x, out, status, detail)
    integer(c_int64_t), intent(in) :: x
    integer(c_size_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_prime_count_work_len(x, out, d)
    if (present(detail)) detail = d
  end subroutine

  !> Calls rm_sequences_prime_count. Inputs, buffers and results are as in the C header.
  subroutine rm_prime_count(x, work, out, status, detail)
    integer(c_int64_t), intent(in) :: x
    integer(c_int64_t), intent(inout) :: work(:)
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(rm_error_detail), intent(out), optional :: detail
    type(rm_error_detail) :: d
    out = 0
    status = c_prime_count(x, work, int(size(work), c_size_t), out, d)
    if (present(detail)) detail = d
  end subroutine

end module ricemath_sequences
