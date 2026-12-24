/* Build with -DDYNAMIC for on-demand loading, otherwise link the static archive. */
#include "topolayout.h"
#include <stdio.h>
#include <stdlib.h>
#ifdef DYNAMIC
#include <dlfcn.h>
#endif

typedef uint32_t (*version_fn)(void);
typedef uint32_t (*compute_fn)(const uint8_t *, size_t, topolayout_buffer *);
typedef void (*release_fn)(topolayout_buffer *);

static int run(const uint8_t *data, size_t n, int print) {
#ifdef DYNAMIC
    const char *path = getenv("TOPOLAYOUT_LIB");
    if (!path) return 1;
    void *handle = dlopen(path, RTLD_NOW | RTLD_LOCAL);
    if (!handle) { fprintf(stderr,"%s\n",dlerror()); return 1; }
    version_fn version = (version_fn)dlsym(handle,"topolayout_abi_version");
    compute_fn compute = (compute_fn)dlsym(handle,"topolayout_compute");
    release_fn release = (release_fn)dlsym(handle,"topolayout_free");
#else
    version_fn version = topolayout_abi_version;
    compute_fn compute = topolayout_compute;
    release_fn release = topolayout_free;
#endif
    int rc = 1;
    if (!version || version()!=TOPOLAYOUT_ABI_VERSION || !compute || !release) goto done;
    topolayout_buffer out = {0};
    if (compute(NULL,0,&out)!=TOPOLAYOUT_BAD_ARGUMENT) goto done;
    if (compute((const uint8_t *)"{}",2,&out)!=TOPOLAYOUT_BAD_INPUT || !out.len) goto cleanup;
    release(&out);
    release(&out);
    if (compute(data,n,&out)!=TOPOLAYOUT_OK) goto cleanup;
    if (compute(data,n,&out)!=TOPOLAYOUT_BAD_ARGUMENT) goto cleanup;
    if (print) { fwrite(out.data,1,out.len,stdout); putchar('\n'); }
    rc = 0;
cleanup:
    release(&out);
    if (out.data || out.len) rc = 1;
done:
#ifdef DYNAMIC
    if (dlclose(handle)!=0) rc = 1;
#endif
    return rc;
}

int main(void) {
    static uint8_t data[1024*1024];
    size_t n=fread(data,1,sizeof(data),stdin);
    if (ferror(stdin) || !feof(stdin)) return 1;
    for (int i=0;i<10;i++) if (run(data,n,i==0)) return 1;
    return 0;
}
