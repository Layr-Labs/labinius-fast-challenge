#include <stdint.h>
void diag_grader_c_neon(const int64_t *, int16_t *) __attribute__((aligned(64)));
#define FAMILY 1
#define KERNEL diag_grader_c_neon
#include "sources/narrow.c"
