#include <stdint.h>
void diag_grader_c_packed(const int64_t *, int16_t *) __attribute__((aligned(64)));
#define FAMILY 2
#define KERNEL diag_grader_c_packed
#include "sources/narrow.c"
