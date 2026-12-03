#define _GNU_SOURCE
#include <arm_neon.h>
#include <errno.h>
#include <inttypes.h>
#include <pthread.h>
#include <sched.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

enum { P = 9721, SLOTS = 648, GROUPS = 13, TRANSFORMS = 104, LANES = 8,
       ROUTES = 5, REG_ROUTES = 3, MAX_PANELS = 24, MAX_WORKERS = 8, SWEEPS = 16 };
enum { A, A2, A_SIGN, A_KEY, HYBRID };
typedef int (*sink_fn)(const int16_t *, const void *, void *, size_t, int16_t *, const int32_t *);
extern int sink_reference(const int16_t *, const void *, void *, size_t, int16_t *, const int32_t *);
extern int sink_duplicate(const int16_t *, const void *, void *, size_t, int16_t *, const int32_t *);
extern int sink_sign(const int16_t *, const void *, void *, size_t, int16_t *, const int32_t *);
extern int sink_key(const int16_t *, const void *, void *, size_t, int16_t *, const int32_t *);
extern int sink_hybrid(const int16_t *, const void *, void *, size_t, int16_t *, const int32_t *);
extern void issue_dot16(uint64_t);
extern void issue_dot20(uint64_t);
extern void issue_hybrid(uint64_t);

static sink_fn const sinks[ROUTES] = {sink_reference, sink_duplicate, sink_sign, sink_key, sink_hybrid};
static void (*const issue[REG_ROUTES])(uint64_t) = {issue_dot16, issue_dot20, issue_hybrid};
static const int32_t coefficients[4] __attribute__((aligned(16))) = {
    -68047, (UINT64_C(4294967296) / P + 1) / 2, P, 0
};
static const size_t xs_count = TRANSFORMS * SLOTS * LANES;
static const size_t base_bytes = SLOTS * LANES * sizeof(int64_t);
static const size_t digit_bytes = 4 * SLOTS * LANES * sizeof(int16_t);
static size_t key_bytes(int route) { return SLOTS * GROUPS * (route >= A_KEY ? 96u : 80u); }

static void fail(const char *msg) { fprintf(stderr, "sinkdiag error: %s\n", msg); abort(); }
static void check_pthread(int rc) { if (rc) fail(strerror(rc)); }
static void *allocate(size_t bytes) {
    void *p = NULL;
    if (posix_memalign(&p, 4096, bytes)) fail("allocation");
    return p;
}
static uint64_t ticks(void) {
    struct timespec ts;
    if (clock_gettime(CLOCK_MONOTONIC_RAW, &ts)) fail("clock");
    return (uint64_t)ts.tv_sec * UINT64_C(1000000000) + (uint64_t)ts.tv_nsec;
}
static uint32_t next32(uint32_t *s) {
    *s ^= *s << 13; *s ^= *s >> 17; *s ^= *s << 5;
    return *s;
}
static int centered(int64_t v) {
    int r = v % P;
    if (r > P/2) r -= P;
    if (r < -P/2) r += P;
    return r;
}
static void split(int v, int8_t *low, int8_t *high) {
    int x = (uint32_t)v & 255;
    if (x >= 128) x -= 256;
    *low = (int8_t)x;
    *high = (int8_t)((v - x) / 256);
}
struct keys {
    int16_t *narrow;
    int8_t *wide, *hybrid, *active;
    int64_t bias[SLOTS];
};
static void build_keys(struct keys *k, uint32_t seed) {
    k->narrow = allocate(key_bytes(A));
    k->wide = allocate(key_bytes(A_KEY));
    k->hybrid = allocate(key_bytes(HYBRID));
    k->active = allocate(key_bytes(HYBRID));
    for (int s = 0; s < SLOTS; ++s) {
        k->bias[s] = 0;
        for (int g = 0; g < GROUPS; ++g) {
            size_t j = (size_t)s * GROUPS + g;
            int16_t *n = k->narrow + j * 40;
            int8_t *wide = k->wide + j * 96;
            int8_t *hybrid = k->hybrid + j * 96;
            for (int i = 0; i < 40; ++i) n[i] = (int)(next32(&seed) % 9721) - 4860;
            memcpy(wide, n, 80);
            memcpy(hybrid, n, 80);
            for (int i = 0; i < 8; ++i) {
                int8_t *m = hybrid + (i < 4 ? 0 : 80);
                int ix = 2 * (i % 4);
                split(n[i], &m[ix], &m[ix + 8]);
                split(centered(256 * n[i]), &m[ix + 1], &m[ix + 9]);
                k->bias[s] -= INT64_C(32768) * n[i];
            }
            memcpy(wide + 80, hybrid + 80, 16);
        }
    }
}
static const void *key_image(const struct keys *k, int route) {
    if (route == HYBRID) return k->hybrid;
    if (route == A_KEY) return k->wide;
    return k->narrow;
}
static void fill_xs(int16_t *xs, uint32_t seed) {
    for (size_t i = 0; i < xs_count; ++i) xs[i] = (int)(next32(&seed) & 65535) - 32768;
}

// Verify the production-shaped sinks, including each site's peeled final group.
static void verify(const struct keys *k, uint32_t seed) {
    int16_t *xs = allocate(xs_count * sizeof(*xs));
    int64_t *base = allocate(base_bytes), *ref_base = allocate(base_bytes);
    int16_t *digits = allocate(digit_bytes), *ref_digits = allocate(digit_bytes);
    fill_xs(xs, seed);
    memset(ref_base, 0, base_bytes);
    int qc = sink_reference(xs, k->narrow, ref_base, GROUPS, ref_digits, coefficients);
    for (int s = 0; s < SLOTS; ++s) {
        int64_t exact[LANES] = {0};
        for (int t = 0; t < TRANSFORMS; ++t) {
            const int16_t *x = xs + ((size_t)t * SLOTS + s) * 8;
            const int16_t *b = k->narrow + ((size_t)s * GROUPS + t/8) * 40 + (t%8 >= 4 ? 4 : 0);
            for (int lane = 0; lane < 8; ++lane)
                exact[2 * (t%4) + lane/4] += (int64_t)x[lane] * b[lane%4];
        }
        if (memcmp(exact, ref_base + s * 8, sizeof(exact))) fail("reference base vs scalar");
    }
    for (int route = A2; route <= HYBRID; ++route) {
        memset(base, 0, base_bytes);
        int status = sinks[route](xs, key_image(k, route), base, GROUPS, digits, coefficients);
        if (status != qc || memcmp(digits, ref_digits, digit_bytes)) fail("digit output or saturation flag");
        if (route == HYBRID) {
            const int32_t *lanes = (const int32_t *)(const void *)base;
            for (int i = 0; i < SLOTS * LANES; ++i) {
                int64_t v = lanes[2*i] + INT64_C(256) * lanes[2*i+1] + k->bias[i / LANES];
                if (centered(v) != centered(ref_base[i])) fail("hybrid base vs scalar");
            }
        } else if (memcmp(base, ref_base, base_bytes)) fail("control base vs scalar");
    }
    free(xs); free(base); free(ref_base); free(digits); free(ref_digits);
}

struct worker {
    unsigned index, cpu;
    int panels, sweeps, smoke, register_only;
    uint32_t seed;
    struct keys *keys;
    pthread_barrier_t *barrier;
    uint64_t times[MAX_PANELS][ROUTES];
};
static void sync_workers(struct worker *w) {
    int rc = pthread_barrier_wait(w->barrier);
    if (rc != PTHREAD_BARRIER_SERIAL_THREAD) check_pthread(rc);
}
// Five cyclic Williams rows and their reversals balance ten panels. Rotate the
// two extra rows by input seed. Three routes use the six order permutations.
static int order(int routes, int panel, int position, unsigned rotation) {
    static const int first5[] = {0, 1, 4, 2, 3};
    static const int first3[] = {0, 1, 2};
    const int *first = routes == 5 ? first5 : first3;
    int row = (panel + (int)(rotation % (unsigned)(2 * routes))) % (2 * routes);
    return (first[row % 2 ? routes - 1 - position : position] + row / 2) % routes;
}
// Refresh the 104-transform output outside timing, as the real forward kernel
// writes the sweep before each sink call. Each route starts with the same xs.
static void rewrite(int16_t *xs) {
    uint16x8_t mask = vdupq_n_u16(0x5a39);
    for (size_t i = 0; i < xs_count; i += 8)
        vst1q_s16(xs+i, vreinterpretq_s16_u16(veorq_u16(vreinterpretq_u16_s16(vld1q_s16(xs+i)), mask)));
}
static void *measure(void *arg) {
    struct worker *w = arg;
    cpu_set_t cpu;
    CPU_ZERO(&cpu); CPU_SET(w->cpu, &cpu);
    check_pthread(pthread_setaffinity_np(pthread_self(), sizeof(cpu), &cpu));
    if (w->register_only) {
        uint64_t iterations = w->smoke ? 64 : 250000;
        for (int p = 0; p < w->panels; ++p) for (int j = 0; j < REG_ROUTES; ++j) {
            int route = order(REG_ROUTES, p, j, w->seed);
            issue[route](iterations / 4);
            sync_workers(w);
            uint64_t start = ticks();
            issue[route](iterations);
            w->times[p][route] = ticks() - start;
        }
        return NULL;
    }
    int16_t *xs = allocate(xs_count * sizeof(*xs)), *digits = allocate(digit_bytes);
    int64_t *base = allocate(base_bytes);
    fill_xs(xs, (w->seed + w->index * 0x9e3779b9u) | 1);
    memset(digits, 0, digit_bytes);
    for (int p = 0; p < w->panels; ++p) for (int j = 0; j < ROUTES; ++j) {
        int route = order(ROUTES, p, j, w->seed);
        sync_workers(w);  // previous route has released the shared key buffer
        if (!w->index) memcpy(w->keys->active, key_image(w->keys,route), key_bytes(route));
        sync_workers(w);
        memset(base, 0, base_bytes);
        sink_fn run = sinks[route];
        run(xs, w->keys->active, base, GROUPS, digits, coefficients);
        memset(base, 0, base_bytes);
        uint64_t elapsed = 0;
        for (int s = 0; s < w->sweeps; ++s) {
            rewrite(xs);
            sync_workers(w);
            uint64_t start = ticks();
            run(xs, w->keys->active, base, GROUPS, digits, coefficients);
            elapsed += ticks() - start;
        }
        w->times[p][route] = elapsed;
    }
    free(xs); free(digits); free(base);
    return NULL;
}
static int compare(const void *x, const void *y) {
    double a = *(const double *)x, b = *(const double *)y;
    return (a > b) - (a < b);
}
static double median(double *v, int n) {
    qsort(v, n, sizeof(*v), compare);
    return 0.5 * (v[(n-1)/2] + v[n/2]);
}
static double panel_set(struct keys *k, uint32_t seed, int n, int panels, int smoke, int reg) {
    cpu_set_t allowed;
    if (sched_getaffinity(0, sizeof(allowed), &allowed) || CPU_COUNT(&allowed) < n) fail("CPU allocation");
    struct worker w[MAX_WORKERS] = {0};
    pthread_t threads[MAX_WORKERS];
    pthread_barrier_t barrier;
    check_pthread(pthread_barrier_init(&barrier, NULL, n));
    int cpu = 0;
    for (int i = 0; i < n; ++i, ++cpu) {
        while (!CPU_ISSET(cpu, &allowed)) ++cpu;
        w[i] = (struct worker){.index=i, .cpu=cpu, .panels=panels, .sweeps=smoke ? 2 : SWEEPS,
                                .smoke=smoke, .register_only=reg, .seed=seed, .keys=k, .barrier=&barrier};
        check_pthread(pthread_create(&threads[i], NULL, measure, &w[i]));
    }
    for (int i = 0; i < n; ++i) check_pthread(pthread_join(threads[i], NULL));
    check_pthread(pthread_barrier_destroy(&barrier));
    double ratios[MAX_PANELS];
    for (int p = 0; p < panels; ++p) {
        uint64_t slowest[ROUTES] = {0};
        int routes = reg ? REG_ROUTES : ROUTES;
        for (int i = 0; i < n; ++i) for (int r = 0; r < routes; ++r)
            if (w[i].times[p][r] > slowest[r]) slowest[r] = w[i].times[p][r];
        ratios[p] = (double)slowest[routes-1] / slowest[reg ? 1 : 0];
        if (!smoke) {
            fprintf(stderr, "sinkdiag v1 %s workers=%d panels=%d panel=%d sweeps=%d ns=",
                    reg ? "register" : "sink", n, panels, p, reg ? 250000 : w[0].sweeps);
            for (int r = 0; r < routes; ++r) fprintf(stderr, "%s%" PRIu64, r ? "," : "", slowest[r]);
            fputc('\n', stderr);
        }
    }
    return median(ratios, panels);
}
static void run_diagnostic(uint32_t seed, int smoke) {
    struct keys k = {0};
    build_keys(&k, seed | 1);
    verify(&k, seed | 1);
    cpu_set_t allowed;
    if (sched_getaffinity(0, sizeof(allowed), &allowed)) fail("sched_getaffinity");
    for (int n = 1; n <= MAX_WORKERS; n *= MAX_WORKERS) {
        if (CPU_COUNT(&allowed) < n) break;
        double mechanism = panel_set(&k, seed, n, smoke ? 2 : 12, smoke, 1);
        double ratio = panel_set(&k, seed, n, smoke ? 2 : 12, smoke, 0);
        if (!smoke && n == 8 && ratio > 0.93 && ratio < 0.97 && mechanism < 0.95)
            panel_set(&k, seed, n, 24, 0, 0);
    }
    fprintf(stderr, "sinkdiag v1 check=pass slots=%d columns=%d groups=%d\n", SLOTS, LANES, GROUPS);
    free(k.narrow); free(k.wide); free(k.hybrid); free(k.active);
}
void lab_sink_diagnostic(uint32_t seed) { run_diagnostic(seed, 0); }
#ifdef DIAG_STANDALONE
int main(int argc, char **argv) {
    if (argc != 2 || (strcmp(argv[1], "--check") && strcmp(argv[1], "--bench"))) return 2;
    run_diagnostic(0x947b16a3u, !strcmp(argv[1], "--check"));
    return 0;
}
#endif
