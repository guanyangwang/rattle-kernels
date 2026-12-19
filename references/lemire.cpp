// Adapter only. Calls the unmodified upstream AVX2 kernel. The refreshed
// ghost border makes the external implementation periodic on every step.
#include <immintrin.h>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <vector>
#include <string>
#include <chrono>
#include "basicautomata.h"
using Clock=std::chrono::steady_clock;
int main(int argc,char **argv) {
    if(argc!=7) return 1;
    size_t w=std::stoull(argv[2]),h=std::stoull(argv[3]),steps=std::stoull(argv[4]);
    unsigned kind=std::stoul(argv[5]);
    uint64_t seed=std::stoull(argv[6]),state=seed;
    if(w==0 || w>16384 || w%256!=0 || h<3 || h>16384 || kind>102) return 2;
    size_t s=w+2;
    std::vector<uint8_t>a(s*(h+2)),b(a.size());
    auto rnd=[&](){state^=state<<13;state^=state>>7;state^=state<<17;return state;};
    for(size_t y=0;y<h;y++) for(size_t x=0;x<w;x++){
        if(kind<=100) a[(y+1)*s+x+1]=rnd()%100<kind;
        if(kind==102 && y%256<32 && x%256<32) a[(y+1)*s+x+1]=rnd()>>63;
    }
    if(kind==101){a[h*s+1]=a[s+2]=a[2*s+w]=a[2*s+1]=a[2*s+2]=1;}
    auto start=Clock::now();
    for(size_t it=0;it<steps;it++){
        for(size_t j=s;j<=h*s;j+=s){a[j]=a[j+w];a[j+w+1]=a[j+1];}
        memcpy(a.data(),a.data()+s*h,s);
        memcpy(a.data()+(h+1)*s,a.data()+s,s);
        gameoflife8vec(b.data(),a.data(),w,h);
    }
    auto dt=std::chrono::duration_cast<std::chrono::nanoseconds>(Clock::now()-start).count();
    uint64_t hash=14695981039346656037ULL;
    for(size_t y=1;y<=h;y++)for(size_t x=1;x<=w;x++)hash=(hash^a[y*s+x])*1099511628211ULL;
    printf("99,%zu,%zu,%zu,%u,%llu,%lld,0,%llu\n",w,h,steps,kind,(unsigned long long)seed,(long long)dt,(unsigned long long)hash);
}
