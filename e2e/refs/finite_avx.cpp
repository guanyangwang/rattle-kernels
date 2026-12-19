// GCC AVX2 reference with domain mask. Binary64 sqrt, division, binary32 cast.
#include <immintrin.h>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <chrono>
#include <vector>
#include <string>
#include <algorithm>
using U=uint32_t;
static inline __m128 direct(__m128 x){
    return _mm256_cvtpd_ps(_mm256_div_pd(_mm256_set1_pd(1.),_mm256_sqrt_pd(_mm256_cvtps_pd(x))));
}
__attribute__((noinline)) static void pass(const U* __restrict src,U* __restrict dst,U n){
    U i=0;
    const auto inf=_mm256_set1_epi32(0x7f800000);
    for(;i+7<n;i+=8){
        auto x=_mm256_loadu_si256((const __m256i*)(src+i));
        auto ok=_mm256_and_si256(_mm256_cmpgt_epi32(x,_mm256_setzero_si256()),_mm256_cmpgt_epi32(inf,x));
        auto v=_mm256_castsi256_ps(_mm256_blendv_epi8(_mm256_set1_epi32(0x3f800000),x,ok));
        auto lo=direct(_mm256_castps256_ps128(v));
        auto hi=direct(_mm256_extractf128_ps(v,1));
        auto y=_mm256_castps_si256(_mm256_insertf128_ps(_mm256_castps128_ps256(lo),hi,1));
        _mm256_storeu_si256((__m256i*)(dst+i),_mm256_and_si256(y,ok));
    }
    if(i<n){
        U a[8]{},b[8]{};
        std::copy_n(src+i,n-i,a);
        pass(a,b,8);
        std::copy_n(b,n-i,dst+i);
    }
}
int main(int argc,char**argv){
    if(argc==2&&std::string(argv[1])=="raw"){
        std::vector<U>a(65536),b(65536);
        while(U n=fread(a.data(),4,a.size(),stdin)){
            pass(a.data(),b.data(),n);
            if(fwrite(b.data(),4,n,stdout)!=n)return 3;
        }
        return 0;
    }
    if(argc!=5)return 2;
    U mode=std::stoul(argv[1]),n=std::stoul(argv[2]),reps=std::stoul(argv[3]);
    std::vector<U>a(n),b(n);
    for(U i=0;i<n;i++){
        U x=i*0x9e3779b1u+0x51c123u;
        switch(mode){
            case 0:a[i]=0x3f800000+(x&0xffffff);break;
            case 1:a[i]=0x800000+x%0x7f000000;break;
            case 2:a[i]=1+x%0x7fffff;break;
            case 3:a[i]=x;break;
            case 4:a[i]=1+x%0x7f7fffff;break;
            default:return 4;
        }
    }
    pass(a.data(),b.data(),n);
    auto start=std::chrono::steady_clock::now();
    for(U rep=0;rep<reps;rep++){
        pass(a.data(),b.data(),n);
        asm volatile("" : : "r"(b.data()) : "memory");
    }
    auto ns=std::chrono::duration_cast<std::chrono::nanoseconds>(std::chrono::steady_clock::now()-start).count();
    uint64_t h=14695981039346656037ULL;
    for(U x:b)h=(h^x)*1099511628211ULL;
    printf("%u,%u,%u,%lld,%llu\n",mode,n,reps,(long long)ns,(unsigned long long)h);
}
