// Scalar oracle. Consume the candidate's entire board at every tested generation.
#include <algorithm>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <vector>
using B=std::vector<unsigned char>;
using U=std::uint64_t;
static U rand64(U& n){ n^=n<<13; n^=n>>7; n^=n<<17; return n; }
static B start(int w,int k,U seed) {
  B a(w*w,0);
  if(k==101){a[(w-1)*w]=1;a[1]=1;a[2*w-1]=1;a[w]=1;a[w+1]=1;}
  else if(k==103)for(int i=0;i<3;i++){a[(i+1)*w-1]=1; a[i*w+256%w]=1;}
  else for(int y=0;y<w;y++)for(int x=0;x<w;x++) {
    if(k==102){ if((x%256)<32 && (y%256)<32) a[y*w+x]=rand64(seed)>>63; }
    else a[y*w+x]=rand64(seed)%100<(U)k;
  }
  return a;
}
static void step(const B& a,B& b,int w){
  for(int y=0;y<w;y++)for(int x=0;x<w;x++){
    int count=0;
    for(int j=-1;j<=1;j++)for(int i=-1;i<=1;i++)if(i||j)
        count+=a[((y+j+w)%w)*w+(x+i+w)%w]==1;
    b[y*w+x]=(count==3)||(count==2 && a[y*w+x]==1);
  }
}
int main(int argc,char**argv){
  if(argc!=5)return 2;
  int w=atoi(argv[1]),t=atoi(argv[2]),k=atoi(argv[3]);U s=strtoull(argv[4],nullptr,10);
  if((w!=256&&w!=1024)||t<0||t>96)return 3;
  B a=start(w,k,s),b(w*w),seen(w*w);
  for(int g=0;g<=t;g++){
    if(fread(seen.data(),1,w*w,stdin)!=seen.size())return 4;
    if(seen!=a){
      auto j=std::mismatch(seen.begin(),seen.end(),a.begin()).first-seen.begin();
      fprintf(stderr,"w=%d t=%d k=%d seed=%llu x=%d y=%d actual=%u expected=%u\n",w,g,k,(unsigned long long)s,int(j%w),int(j/w),seen[j],a[j]);
      return 5;
    }
    U h=14695981039346656037ULL;unsigned pop=0;
    for(auto v:a){h=(h^v)*1099511628211ULL;pop+=v;}
    printf("%d,%d,%llu,%d,%u,%llu\n",w,k,(unsigned long long)s,g,pop,(unsigned long long)h);
    if(g!=t){step(a,b,w);a.swap(b);}
  }
  return getchar()!=EOF?6:0;
}
