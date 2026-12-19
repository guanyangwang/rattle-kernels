// Check positive inputs against both actual adjacent representable midpoints.
// This uses neither a reduced domain nor a floating point operation.
#include <cstdio>
#include <cstdint>
#include <cstdlib>
#include <string>
#include <vector>
#include <algorithm>
using U=uint32_t;
using H=uint64_t;
using W=__uint128_t;
struct Parts{U sig; int e;};  // value = sig * 2^e
static Parts decode(U r) {
    int exp=r>>23;
    if(!exp)return {r,-149};
    return {0x800000u|(r&0x7fffff),exp-150};
}
static inline int cmp(Parts a,Parts b,Parts c){
    const int e=std::min(b.e,c.e);
    const U z=(b.sig<<(b.e-e))+(c.sig<<(c.e-e));
    const W p=W(z)*z*a.sig;
    int shift=2-a.e-2*e;
    if(shift>=128)return -1;
    if(shift<0)return 1;
    W t=W(1)<<shift;
    return (p>t)-(p<t);
}
static bool correct(U x,U y){
    if(x==0||x>=0x7f800000)return !y;
    if(!y||y>=0x7f7fffff)return false;
    const Parts in=decode(x),out=decode(y);
    return cmp(in,decode(y-1),out)<0 && cmp(in,out,decode(y+1))>0;
}
int main(int argc,char**argv){
    if(argc!=6)return 2;
    bool check=std::string(argv[1])=="check";
    H start=strtoull(argv[2],nullptr,10),n=strtoull(argv[3],nullptr,10);
    U a=strtoul(argv[4],nullptr,10), b=strtoul(argv[5],nullptr,10);
    if(!(a&1)||start+n>(1ul<<32))return 3;
    H hash=14695981039346656037ull,legal=0;
    std::vector<U> block(16384);
    for(H i=start;i<start+n;){
        H len=std::min(H(block.size()),start+n-i);
        if(check&&fread(block.data(),sizeof(U),len,stdin)!=len)return 4;
        for(H k=0;k<len;++k){
            U v=a*U(i+k)+b;
            if(!check)block[k]=v;
            else{
                U got=block[k];
                if(!correct(v,got)){
                    fprintf(stderr,"at %lu, x=%08x, got %08x\n",i+k,v,got);
                    return 5;
                }
                legal+=(got!=0);
                hash=(hash^got)*1099511628211ull;
            }
        }
        if(!check && fwrite(block.data(),sizeof(U),len,stdout)!=len)return 6;
        i+=len;
    }
    if(check){
        if(getchar()!=EOF)return 7;
        printf("%lu,%lu,%lu\n",n,legal,hash);
    }
}
