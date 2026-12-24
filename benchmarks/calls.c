/* Time JSON calls with identical byte buffers. The shared library is local to this test. */
#define _POSIX_C_SOURCE 200809L
#include <dlfcn.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include "topolayout.h"
static uint8_t input[65536], expected[65536];
static uint64_t now(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec*1000000000+ts.tv_nsec;
}
#ifdef DYNAMIC
static void *handle;
static uint32_t (*compute)(const uint8_t *,size_t,topolayout_buffer *);
static void (*release)(topolayout_buffer *);
static void load(void) {
    handle = dlopen(getenv("TOPOLAYOUT_LIB"),RTLD_NOW|RTLD_LOCAL);
    if(!handle) exit(2);
    compute=dlsym(handle,"topolayout_compute");
    release=dlsym(handle,"topolayout_free");
    uint32_t (*version)(void)=dlsym(handle,"topolayout_abi_version");
    if(!compute||!release||!version||version()!=1) exit(2);
}
static void unload(void) {if(dlclose(handle)) exit(2);}
#else
#define compute topolayout_compute
#define release topolayout_free
static void load(void) {}
static void unload(void) {}
#endif
int main(int argc,char **argv){
    if(argc!=3)return 2;
    FILE *ref=fopen(argv[1],"rb");
    if(!ref)return 2;
    size_t len=fread(expected,1,sizeof(expected),ref);
    fclose(ref);
    if(len&&expected[len-1]=='\n')len--;
    size_t n=fread(input,1,sizeof(input),stdin);
    int reload=!strcmp(argv[2],"reload");
    if(!reload) load();
    for(int i=-3;i<21;i++){
        topolayout_buffer out={0};
        uint64_t start=now();
        if(reload) load();
        if(compute(input,n,&out)||out.len!=len||memcmp(out.data,expected,len))return 3;
        release(&out);
        if(reload)unload();
        uint64_t elapsed=now()-start;
        if(i>=0)printf("%llu ",(unsigned long long)elapsed);
    }
    if(!reload)unload();
    return 0;
}
