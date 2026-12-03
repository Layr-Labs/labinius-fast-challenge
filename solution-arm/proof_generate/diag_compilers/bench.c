#define _GNU_SOURCE
#include <errno.h>
#include <inttypes.h>
#include <pthread.h>
#include <sched.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

enum { N = 648*8, BATCHES = 16, CALLS = 32, PANELS = 6, MAX_THREADS = 8 };
static const int64_t bound = INT64_C(4860)*32768*4096 + 4860;
typedef void (*kernel)(const int64_t *, int16_t *);
#define ROUTE(fn) extern void fn(const int64_t *, int16_t *);
#include "routes.inc"
#undef ROUTE
struct route { const char *name; kernel f; };
static const struct route routes[] = {
#define ROUTE(fn) { #fn, fn },
#include "routes.inc"
#undef ROUTE
};
enum { NR = sizeof(routes)/sizeof(*routes) };

static void fail(const char *msg) { fprintf(stderr,"compdiag error: %s\n",msg); abort(); }
static void checked(int rc) { if (rc) fail(strerror(rc)); }
static void *buffer(size_t size) {
    void *p=NULL;
    if (posix_memalign(&p,4096,size)) fail("allocation");
    return p;
}
static uint64_t now(void) {
    struct timespec t;
    if (clock_gettime(CLOCK_MONOTONIC_RAW,&t)) fail("clock");
    return (uint64_t)t.tv_sec*UINT64_C(1000000000)+(uint64_t)t.tv_nsec;
}
static uint64_t next64(uint64_t *s) {
    *s ^= *s << 13; *s ^= *s >> 7; *s ^= *s << 17; return *s;
}
static int64_t input(uint64_t *state, size_t i) {
    static const int offsets[] = {-4861,-4860,-1,0,1,4860,4861};
    int64_t x=(int64_t)(next64(state) % (uint64_t)(2*bound+1))-bound;
    switch (i % 6) {
    case 0: return (x/9721)*9721 + offsets[(i/6)%7];
    case 1: return ((i/6)&1 ? -1 : 1)*(bound-(int64_t)(i%9721));
    case 2: return (int64_t)(i%19443)-9721;
    default: return x;
    }
}
static void fill(int64_t *src, size_t count, uint64_t state) {
    state |= 1;
    for (size_t i=0;i<count;++i) {
        int64_t x=input(&state,i);
        src[i] = x < -bound ? -bound : x > bound ? bound : x;
    }
}
static void verify(uint32_t seed) {
    int64_t *src=buffer(N*sizeof(*src));
    int16_t *dst=buffer(N*sizeof(*dst));
    for (int batch=0;batch<16;++batch) {
        fill(src,N,((uint64_t)seed<<32) + 17041u*(unsigned)batch);
        src[0]=bound; src[1]=-bound; src[2]=0; src[3]=-4861; src[4]=4861;
        for (int r=0;r<NR;++r) {
            memset(dst,0x55,N*sizeof(*dst));
            routes[r].f(src,dst);
            for (int i=0;i<N;++i)
                if (dst[i]<-4860 || dst[i]>4860 || (src[i]-dst[i])%9721!=0) {
                    fprintf(stderr,"compdiag mismatch %s x=%" PRId64 " got=%d\n",routes[r].name,src[i],dst[i]);
                    abort();
                }
        }
    }
    free(src);free(dst);
}
struct worker {
    int id, cpu;
    uint32_t seed;
    pthread_barrier_t *barrier;
    uint64_t ns[PANELS][NR][4];
    uint64_t wrap[PANELS][3][4];
};
static void meet(struct worker *w) {
    int rc=pthread_barrier_wait(w->barrier);
    if (rc!=PTHREAD_BARRIER_SERIAL_THREAD) checked(rc);
}
typedef unsigned (*sink)(const int16_t *,const int16_t *,int64_t *,int16_t *);
extern unsigned diag_promoted_sink(const int16_t *,const int16_t *,int64_t *,int16_t *);
extern unsigned diag_rust_sink_wrap(const int16_t *,const int16_t *,int64_t *,int16_t *);
__attribute__((noinline)) unsigned diag_c_sink_wrap(const int16_t *x,const int16_t *k,int64_t *a,int16_t *d) {
    return diag_promoted_sink(x,k,a,d);
}
static void measure_wrappers(struct worker *w) {
    static const sink candidates[] = {diag_promoted_sink,diag_c_sink_wrap,diag_rust_sink_wrap};
    int16_t *xs=buffer(104*N*sizeof(*xs)),*keys=buffer(648*13*40*sizeof(*keys));
    int64_t *base=buffer(N*sizeof(*base)),*expected=buffer(N*sizeof(*base));
    int16_t *digits=buffer(4*N*sizeof(*digits)),*expected_digits=buffer(4*N*sizeof(*digits));
    uint64_t state=(((uint64_t)w->seed<<32)+(unsigned)w->id)|1;
    for (int i=0;i<104*N;++i) xs[i]=(int)(next64(&state)&65535)-32768;
    for (int i=0;i<648*13*40;++i) keys[i]=(int)(next64(&state)%9721)-4860;
    memset(expected,0,N*sizeof(*expected));
    unsigned qc=diag_promoted_sink(xs,keys,expected,expected_digits);
    for (int r=0;r<3;++r) {
        memset(base,0,N*sizeof(*base));
        if (candidates[r](xs,keys,base,digits)!=qc ||
            memcmp(expected,base,N*sizeof(*base)) || memcmp(expected_digits,digits,4*N*sizeof(*digits)))
            fail("wrapper output or saturation");
    }
    for (int p=0;p<PANELS;++p) for (int j=0;j<3;++j) {
        int r=(p+j)%3;
        for (int k=0;k<4;++k) {
            int cand=(k==1 || k==2) ^ ((p+r)&1);
            sink run=cand ? candidates[r] : diag_promoted_sink;
            memset(base,0,N*sizeof(*base));
            meet(w);
            uint64_t start=now();
            for (int batch=0;batch<8;++batch) run(xs,keys,base,digits);
            w->wrap[p][r][k]=now()-start;
        }
    }
    free(xs);free(keys);free(base);free(expected);free(digits);free(expected_digits);
}
static void *work(void *arg) {
    struct worker *w=arg;
    cpu_set_t cpu;
    CPU_ZERO(&cpu); CPU_SET(w->cpu,&cpu);
    checked(pthread_setaffinity_np(pthread_self(),sizeof(cpu),&cpu));
    int64_t *src=buffer(BATCHES*N*sizeof(*src));
    int16_t *dst=buffer(BATCHES*N*sizeof(*dst));
    fill(src,BATCHES*N,((uint64_t)w->seed<<32)+(unsigned)w->id);
    memset(dst,0,BATCHES*N*sizeof(*dst));
    for (int r=0;r<NR;++r) routes[r].f(src,dst);
    for (int p=0;p<PANELS;++p) for (int j=0;j<NR;++j) {
        int r=(int)((w->seed%NR + p*7 + (p%2 ? NR-1-j : j))%NR);
        for (int k=0;k<4;++k) {
            int cand=(k==1 || k==2) ^ ((p+r)&1);
            kernel run=cand ? routes[r].f : diag_promoted_narrow;
            meet(w);
            uint64_t start=now();
            for (int i=0;i<CALLS;++i) {
                int off=(i % BATCHES)*N;
                run(src+off,dst+off);
            }
            w->ns[p][r][k]=now()-start;
        }
    }
    free(src);free(dst);
    measure_wrappers(w);
    return NULL;
}
static void collect(uint32_t seed,int n,cpu_set_t allowed) {
    struct worker *workers=calloc((size_t)n,sizeof(*workers));
    if (!workers) fail("workers");
    pthread_t threads[MAX_THREADS];
    pthread_barrier_t barrier;
    checked(pthread_barrier_init(&barrier,NULL,n));
    int cpu=0;
    for (int i=0;i<n;++i,++cpu) {
        while (!CPU_ISSET(cpu,&allowed)) ++cpu;
        workers[i].id=i; workers[i].cpu=cpu; workers[i].seed=seed; workers[i].barrier=&barrier;
        checked(pthread_create(&threads[i],NULL,work,&workers[i]));
    }
    for (int i=0;i<n;++i) checked(pthread_join(threads[i],NULL));
    checked(pthread_barrier_destroy(&barrier));
    for (int p=0;p<PANELS;++p) for (int r=0;r<NR;++r) {
        uint64_t total[2]={0};
        for (int k=0;k<4;++k) {
            uint64_t mx=0;
            for (int i=0;i<n;++i) if (workers[i].ns[p][r][k]>mx) mx=workers[i].ns[p][r][k];
            int cand=(k==1 || k==2) ^ ((p+r)&1);
            total[cand]+=mx;
        }
        fprintf(stderr,"compdiag v1 n=%d p=%d route=%s calls=%d ref=%" PRIu64 " cand=%" PRIu64 "\n",
                n,p,routes[r].name,2*CALLS,total[0],total[1]);
    }
    static const char *const labels[]={"direct","c","rust"};
    for (int p=0;p<PANELS;++p) for (int r=0;r<3;++r) {
        uint64_t total[2]={0};
        for (int k=0;k<4;++k) {
            uint64_t mx=0;
            for (int i=0;i<n;++i) if (workers[i].wrap[p][r][k]>mx) mx=workers[i].wrap[p][r][k];
            total[(k==1 || k==2) ^ ((p+r)&1)]+=mx;
        }
        fprintf(stderr,"compwrap v1 n=%d p=%d route=%s calls=16 ref=%" PRIu64 " cand=%" PRIu64 "\n",
                n,p,labels[r],total[0],total[1]);
    }
    free(workers);
}
void lab_compiler_diagnostic(uint32_t seed) {
    verify(seed);
    cpu_set_t allowed;
    if (sched_getaffinity(0,sizeof(allowed),&allowed)) fail("CPU allocation");
    collect(seed,1,allowed);
    if (CPU_COUNT(&allowed)>=8) collect(seed,8,allowed);
    fprintf(stderr,"compdiag v1 check=pass routes=%d checked_per_route=%d\n",NR,16*N);
}
