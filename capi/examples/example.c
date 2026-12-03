/* Build and link commands: docs/c-api.md. */
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t value = 0;
    int32_t code = rm_sequences_fibonacci(10, &value, &detail);
    if (code != RM_SEQUENCES_OK) {
        return EXIT_FAILURE;
    }
    printf("fibonacci(10) = %.15g\n", (double)value);
    code = rm_sequences_binomial(10, 3, &value, &detail);
    if (code != RM_SEQUENCES_OK) {
        return EXIT_FAILURE;
    }
    printf("binomial(10, 3) = %.15g\n", (double)value);
    code = rm_sequences_factorial(6, &value, &detail);
    if (code != RM_SEQUENCES_OK) {
        return EXIT_FAILURE;
    }
    printf("factorial(6) = %.15g\n", (double)value);
    code = rm_sequences_totient(36, &value, &detail);
    if (code != RM_SEQUENCES_OK) {
        return EXIT_FAILURE;
    }
    printf("totient(36) = %.15g\n", (double)value);
    code = rm_sequences_next_prime(100, &value, &detail);
    if (code != RM_SEQUENCES_OK) {
        return EXIT_FAILURE;
    }
    printf("next_prime(100) = %.15g\n", (double)value);
    code = rm_sequences_totient(0, &value, &detail);
    if (rm_sequences_error_kind(code) != RM_SEQUENCES_INVALID_INPUT) {
        return EXIT_FAILURE;
    }
    printf("totient(0): code=%" PRId32 " kind=%" PRId32 " name=%s position=%" PRId32
           " field=%s reason=%s\n", code, rm_sequences_error_kind(code),
           rm_sequences_error_kind_name(code), code / 256 - 1,
           detail.field, detail.reason);
    return EXIT_SUCCESS;
}
