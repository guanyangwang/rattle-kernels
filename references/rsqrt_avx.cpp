// Independent SIMD controls. Use exactly one 8-wide hardware seed per vector;
// no fast-math and no implicit contraction. Ranges are multiples of eight.
#include <immintrin.h>
#include <bit>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstdint>
#include <chrono>
#include <vector>
#include <string>
#include <algorithm>
using Clock=std::chrono::steady_clock;
using U=uint32_t;
static constexpr U base=0x3f800000u, n=1u<<24;
template<int M>
__attribute__((noinline)) void kernel(const float* __restrict a,float* __restrict b,U len){
    for(U i=0;i<len;i+=8){
        __m256 x=_mm256_loadu_ps(a+i);
        __m256 y=_mm256_rsqrt_ps(x);
        if constexpr (M==91) {
            __m256 xy=_mm256_mul_ps(x,y);
            y=_mm256_mul_ps(y,_mm256_sub_ps(_mm256_set1_ps(1.5f),_mm256_mul_ps(_mm256_mul_ps(_mm256_set1_ps(0.5f),xy),y)));
        }
        if constexpr (M==92 || M==93){
            for(int k=0;k<M-91;k++){
                __m256 xy=_mm256_mul_ps(x,y);
                __m256 res=_mm256_fnmadd_ps(xy,y,_mm256_set1_ps(1.f));
                y=_mm256_fmadd_ps(_mm256_mul_ps(_mm256_set1_ps(.5f),y),res,y);
            }
        }
        if constexpr (M==94) y=_mm256_div_ps(_mm256_set1_ps(1.0f),_mm256_sqrt_ps(x));
        if constexpr (M==95) {
            __m256 y2=_mm256_mul_ps(y,y);
            __m256 e=_mm256_fnmadd_ps(x,y2,_mm256_set1_ps(1.f));
            __m256 lo=_mm256_fmsub_ps(y,y,y2);
            e=_mm256_fnmadd_ps(x,lo,e);
            y=_mm256_fmadd_ps(_mm256_mul_ps(_mm256_set1_ps(.5f),y),e,y);
        }
        if constexpr (M==96) {
            __m256 xy=_mm256_mul_ps(x,y);
            __m256 e=_mm256_fnmadd_ps(xy,y,_mm256_set1_ps(1.f));
            __m256 lo=_mm256_fmsub_ps(x,y,xy);
            e=_mm256_fnmadd_ps(lo,y,e);
            // Third order update: (1-e)^(-1/2) = 1 + e/2 + 3e^2/8 + ...
            __m256 adj=_mm256_fmadd_ps(_mm256_set1_ps(.375f),e,_mm256_set1_ps(.5f));
            y=_mm256_fmadd_ps(_mm256_mul_ps(y,adj),e,y);
        }
        if constexpr (M==97 || M==98) {
            __m256 xy=_mm256_mul_ps(x,y);
            __m256 e=_mm256_fnmadd_ps(xy,y,_mm256_set1_ps(1.f));
            y=_mm256_fmadd_ps(_mm256_mul_ps(_mm256_set1_ps(.5f),y),e,y);
            if constexpr(M==97) {
                __m256 t=_mm256_mul_ps(x,y);
                __m256 lo=_mm256_fmsub_ps(x,y,t);
                __m256 u=_mm256_fnmadd_ps(t,y,_mm256_set1_ps(1.f));
                u=_mm256_fnmadd_ps(lo,y,u);
                __m256 adj=_mm256_fmadd_ps(_mm256_mul_ps(_mm256_set1_ps(.75f),u),u,u);
                y=_mm256_fmadd_ps(_mm256_mul_ps(_mm256_set1_ps(.5f),y),adj,y);
            } else {
                auto refine=[](__m128 fx,__m128 fy){
                    __m256d dx=_mm256_cvtps_pd(fx),dy=_mm256_cvtps_pd(fy);
                    __m256d r=_mm256_fnmadd_pd(_mm256_mul_pd(dx,dy),dy,_mm256_set1_pd(1.));
                    __m256d t=_mm256_fmadd_pd(_mm256_mul_pd(_mm256_set1_pd(.75),r),r,r);
                    return _mm256_cvtpd_ps(_mm256_fmadd_pd(_mm256_mul_pd(_mm256_set1_pd(.5),dy),t,dy));
                };
                __m128 low=refine(_mm256_castps256_ps128(x),_mm256_castps256_ps128(y));
                __m128 high=refine(_mm256_extractf128_ps(x,1),_mm256_extractf128_ps(y,1));
                y=_mm256_insertf128_ps(_mm256_castps128_ps256(low),high,1);
            }
        }
        // 100,101: Walczyk, Moroz & Cieslinski, arXiv:1802.06302, InvSqrt1/2.
        // 102,103: Borges, arXiv:2112.14321, algorithms 2/3.
        // 104-110: identical AVX2 backend for the lab and Quake baselines.
        if constexpr(M==102 || M==103){
            const auto r=_mm256_div_ps(_mm256_set1_ps(1),x);
            y=_mm256_sqrt_ps(r);
            const auto z=_mm256_mul_ps(_mm256_set1_ps(-.5f),x);
            const auto a=_mm256_fmadd_ps(z,r,_mm256_set1_ps(.5f));
            const auto b2=_mm256_fmsub_ps(y,y,r);
            auto d=_mm256_fmadd_ps(z,b2,a);
            if constexpr(M==103)
                d=_mm256_fmadd_ps(_mm256_mul_ps(_mm256_set1_ps(1.5f),d),d,d);
            y=_mm256_fmadd_ps(y,d,y);
        }
        if constexpr(M==100 || M==101 || (M>=104 && M<=110)){
            constexpr U k=(M==100 ? 0x5f375a86u : M==101 ? 0x5f376908u :
                            M==104 || M==105 ? 0x5f3759dfu : 0x5f376907u);
            auto u=_mm256_sub_epi32(_mm256_set1_epi32(k),_mm256_srli_epi32(_mm256_castps_si256(x),1));
            y=_mm256_castsi256_ps(u);
            const auto h=_mm256_mul_ps(_mm256_set1_ps(M==100 ? 0.50043818f : .5f),x);
            auto iteration=[](__m256 a,__m256 b,float c) {
                return _mm256_mul_ps(b,_mm256_sub_ps(_mm256_set1_ps(c),_mm256_mul_ps(_mm256_mul_ps(a,b),b)));
            };
            constexpr float c1=(M==100 ? 1.5013145f : M==101 ? 1.5008789f :
                               M==104 || M==105 ? 1.5f : std::bit_cast<float>(0x3fc01ccdu));
            y=iteration(h,y,c1);
            if constexpr(M!=104 && M!=106){
                constexpr float c2=(M==100 ? 1.5000008f : M==101 ? 1.5000006f :
                                    M==105 ? 1.5f : std::bit_cast<float>(0x3fc00005u));
                y=iteration(M==100?_mm256_mul_ps(h,_mm256_set1_ps(0.99912498f)):h,y,c2);
            }
            if constexpr(M==108||M==109||M==110){
                if constexpr(M==108) {
                    auto e=_mm256_fnmadd_ps(_mm256_mul_ps(x,y),y,_mm256_set1_ps(1));
                    y=_mm256_fmadd_ps(_mm256_mul_ps(_mm256_set1_ps(.5f),y),e,y);
                }
                if constexpr(M==109) y=_mm256_div_ps(_mm256_set1_ps(1),_mm256_sqrt_ps(x));
                auto p=_mm256_mul_ps(x,y);
                auto q=_mm256_fmsub_ps(x,y,p);
                auto d=_mm256_fnmadd_ps(p,y,_mm256_set1_ps(1));
                d=_mm256_fnmadd_ps(q,y,d);
                d=_mm256_fmadd_ps(_mm256_mul_ps(d,_mm256_set1_ps(.75f)),d,d);
                y=_mm256_fmadd_ps(_mm256_mul_ps(y,_mm256_set1_ps(.5f)),d,y);
            }
        }
        _mm256_storeu_ps(b+i,y);
    }
}
using Func=void(*)(const float*,float*,U);
int main(int argc,char**argv) {
    if(argc!=5) return 2;
    const int method=std::stoi(argv[1]);
    const U len=std::stoul(argv[2]), reps=std::stoul(argv[3]);
    const bool dump=std::string(argv[4])=="dump";
    if(method<90||method>110||method==99||!len||len>n||len%8||!reps|| (dump && (reps!=1||len!=n)))return 3;
    Func fs[]={kernel<90>,kernel<91>,kernel<92>,kernel<93>,kernel<94>,kernel<95>,kernel<96>,kernel<97>,kernel<98>,nullptr,kernel<100>,kernel<101>,kernel<102>,kernel<103>,kernel<104>,kernel<105>,kernel<106>,kernel<107>,kernel<108>,kernel<109>,kernel<110>};
    std::vector<float> a(len),b(len);
    for(U i=0;i<len;i++)a[i]=std::bit_cast<float>(base+(dump?i:((i*0x9e3779b1u+0x51c123u)&(n-1))));
    auto run=fs[method-90];
    run(a.data(),b.data(),len);
    auto t=Clock::now();
    for(U j=0;j<reps;j++){
        run(a.data(),b.data(),len);
        asm volatile("" : : "r"(b.data()) : "memory");
    }
    auto ns=std::chrono::duration_cast<std::chrono::nanoseconds>(Clock::now()-t).count();
    if(dump) return fwrite(b.data(),sizeof(float),len,stdout)==len?0:4;
    uint64_t h=14695981039346656037ULL;
    for(float x:b) h=(h^std::bit_cast<U>(x))*1099511628211ULL;
    printf("%d,%u,%u,%lld,%llu\n",method,len,reps,(long long)ns,(unsigned long long)h);
}
