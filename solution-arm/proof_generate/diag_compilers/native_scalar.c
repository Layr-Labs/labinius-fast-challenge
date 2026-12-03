#include <stdint.h>
void diag_grader_c_scalar(const int64_t *, int16_t *) __attribute__((aligned(64)));
#define FAMILY 0
#define KERNEL diag_grader_c_scalar
#include "sources/narrow.c"
