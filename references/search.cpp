// Offline coefficient search. This program proposes candidates only. The
// independent integer audit operates on the actual benchmark executables.
#include <bit>
#include <cstdint>
#include <cstdio>
#include <cmath>
#include <algorithm>
#include <vector>
#include <limits>
using U=uint32_t;
float val(U a){return std::bit_cast<float>(a);}
struct Point{float x; double root;};
std::vector<Point> points;
struct Trial{
    U magic,c1,c2;
    double low=0,high=0;
    double score()const{return std::max(-low,high);}
};
static constexpr U base=0x3f800000,unit=0x3fc00000,quake=0x5f3759df;
void populate(U size) {
    points.clear();
    for(U j=0;j<size;j++){
        float x=val(base+j*((1<<24)/size)); points.push_back({x,std::sqrt(double(x))});
    }
}
Trial score(U magic,U c1,U c2,bool second){
    Trial t{magic,c1,c2};
    auto add=[&](float x,double root){
        auto y=val(magic-(std::bit_cast<U>(x)>>1));
        float half=0.5f*x;
        y=y*(val(c1)-(half*y)*y);
        if(second) y=y*(val(c2)-(half*y)*y);
        double e=root*y-1.0;
        t.low=std::min(t.low,e);
        t.high=std::max(t.high,e);
    };
    for(auto p:points)add(p.x,p.root);
    // Sample around the exponent transition and the endpoints.
    for(int j=-24;j<=24;j++) {
        U r=(magic-0x3f000000)*2+j;
        if(r>=base && r<0x40800000) add(val(r),std::sqrt(double(val(r))));
        U k=j<0?0x40800000+j:base+j;
        add(val(k),std::sqrt(double(val(k))));
    }
    return t;
}
int iter=0;
void record(const char* phase,Trial t,bool best){
    printf("%d,%s,%zu,%08x,%08x,%08x,%.12g,%.12g,%.12g,%d\n",iter++,phase,points.size(),t.magic,t.c1,t.c2,t.low,t.high,t.score(),int(best));
}
int main(){
    puts("iteration,phase,points,magic,a_bits,b_bits,low,high,maximum,new_best");
    populate(8192);
    Trial baseline=score(quake,unit,unit,false);record("start",baseline,true);
    for(int phase=0;phase<2;phase++){
        Trial best=baseline;
        for(auto step:{4096,256,16,1}){
            populate(step>256?8192:step>16?32768:131072);
            U center=best.magic;
            best=score(best.magic,best.c1,unit,false);
            int span=step==4096?40:16;
            for(int delta=-span;delta<=span;delta++){
                U m=center+delta*step;
                U l=unit,r=phase==0?unit:unit+20000;
                // Both signed extrema increase with the correction coefficient.
                while(l<r){
                    U mid=(l+r)/2;
                    auto t=score(m,mid,unit,false);
                    if(t.low+t.high<0)l=mid+1;else r=mid;
                }
                for(U a=phase==0?l:l-1;a<=l;a++) {
                    auto t=score(m,a,unit,false);
                    record(phase==0?"magic":"bias",t,t.score()<best.score());
                    if(t.score()<best.score())best=t;
                }
            }
        }
        populate(1<<24);
        best=score(best.magic,best.c1,unit,false);
        record(phase==0?"full_magic":"full_bias",best,true);
        if(phase==1){
            auto best2=score(best.magic,best.c1,unit,true);
            for(U b=unit;b<=unit+10;b++) {
                auto t=score(best.magic,best.c1,b,true);
                record("full_second",t,t.score()<=best2.score());
                if(t.score()<best2.score())best2=t;
            }
            record("selected",best2,true);
        }
    }
}
