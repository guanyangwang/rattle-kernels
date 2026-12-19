// Independent streaming checker. The caller writes outputs in ascending x-bit
// order, exactly 2^24 little-endian float32 words. No approximate thresholds.
#include <bit>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cmath>
#include <algorithm>
#include <string>
using U=uint32_t;
using Wide=__uint128_t;
constexpr U base=0x3f800000, count=1<<24, frac=(1<<23)-1;
constexpr Wide one=Wide(1)<<73;
std::string decimal(Wide n){
    std::string s;
    do{ s.push_back(char('0'+n%10)); n/=10; }while(n!=0);
    std::reverse(s.begin(),s.end());
    return s;
}
static U scale(U v,U biased_exponent){return ((v&frac)|(1<<23))<<((v>>23)-biased_exponent);}
struct Bound { Wide p; U x,y; };
static long double rel(Wide p){return sqrtl((long double)p/(long double)one)-1;}
static bool within(Wide lo,Wide hi,uint64_t d) {
    return one*(d-1)*(d-1)<=lo*d*d && hi*d*d<=one*(d+1)*(d+1);
}
int main(int argc,char**argv){
    if(argc!=2 && argc!=3) return 1;
    FILE* misses=nullptr;
    if(argc==3) {
        misses=fopen(argv[2],"a");
        if(!misses) return 7;
    }
    Bound lo{~Wide(0),0,0},hi{0,0,0};
    uint64_t hash=14695981039346656037ULL;
    U exact=0,ulp=0,miss=0;
    U bytes[8192];
    for(U j=0;j<count;j+=8192){
        if(fread(bytes,sizeof(U),8192,stdin)!=8192){fprintf(stderr,"short stream at %u\n",j);return 2;}
        for(U k=0;k<8192;k++){
            U x=base+j+k,y=bytes[k];
            if(y<0x3e800000 || y>=0x40000000){fprintf(stderr,"invalid y at %08x: %08x\n",x,y);return 3;}
            U m=scale(x,127);  // x = m / 2^23
            U q=scale(y,125);  // y = q / 2^25
            Wide p=Wide(m)*q*q; // x*y*y = p / 2^73
            if(p<lo.p)lo={p,x,y};
            if(p>hi.p)hi={p,x,y};
            hash=(hash^y)*1099511628211ULL;
            // The double result is just a guess. Validate BOTH exact integer
            // half-ULP inequalities. The interval [0.5,1] includes both endpoints.
            U r=std::bit_cast<U>(float(1.0/std::sqrt(double(std::bit_cast<float>(x)))));
            if(r<0x3f000000 || r>0x3f800000)return 4;
            U t=(r-0x3e800000)*2;
            if(!(Wide(m)*(t-1)*(t-1)<one && one<Wide(m)*(t+1)*(t+1))) {
                fprintf(stderr,"oracle not certified at x=%08x\n",x); return 5;
            }
            U distance=y>r?y-r:r-y;
            if(!distance) exact++;
            else if(misses && j+k-exact < 1024)
                fprintf(misses,"%s,%08x,%08x,%08x,%u\n",argv[1],x,y,r,distance);
            if(distance>ulp){ulp=distance;miss=x;}
        }
    }
    if(misses && fclose(misses)) return 8;
    if(getchar()!=EOF)return 6;
    printf("%s,%u,%llu,%s,%s,%08x,%08x,%08x,%08x,%.13Le,%.13Le,%.13Le,%u,%u,%08x",
       argv[1],count,(unsigned long long)hash,decimal(lo.p).c_str(),decimal(hi.p).c_str(),
       lo.x,lo.y,hi.x,hi.y,rel(lo.p),rel(hi.p),std::max(fabsl(rel(lo.p)),fabsl(rel(hi.p))),exact,ulp,miss);
    for(uint64_t d:{100u,1000u,100000u,10000000u,1u<<24})printf(",%d",int(within(lo.p,hi.p,d)));
    puts("");
}
