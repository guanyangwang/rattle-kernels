// Rattle's Rust dialect. The same code is compiled by rustc for comparison.
// Each kernel updates all cells synchronously on a torus. Each row has two
// horizontal guards. Packing, conversion and validation are outside the clock.
use std::time::Instant;
use std::hint::black_box;
use super::step;

fn random(x: &mut u64) -> u64 {
    let mut n = *x;
    n ^= n << 13;
    n ^= n >> 7;
    n ^= n << 17;
    *x = n;
    n
}
fn initial(w: usize, h: usize, kind: usize, seed: u64) -> Vec<u8> {
    let mut state = seed;
    let mut a = vec![0u8; w*h];
    if kind == 101 {
        // Deliberately cross both periodic seams.
        for (x,y) in [(1usize,0usize),(2,1),(0,2),(1,2),(2,2)] {
            a[((y+h-1)%h)*w + ((x+w-1)%w)] = 1;
        }
    } else if kind == 103 {
        // Birth into an empty 256-cell tile from either side.
        for y in 0..3 { a[y*w+w-1]=1; a[y*w+(256%w)]=1; }
    } else if kind == 102 {
        for j in 0..w*h {
            let x = j%w;
            let y = j/w;
            if (x%256)<32 && (y%256)<32 { a[j] = (random(&mut state) >> 63) as u8; }
        }
    } else {
        for v in &mut a { *v = ((random(&mut state) % 100) < kind as u64) as u8; }
    }
    a
}

// L0. Literal B3/S23. No padding or bit packing. Also our differential oracle.
fn direct(a: &[u8], b: &mut [u8], w: usize, h: usize) {
    for y in 0..h {
        let u = (if y == 0 { h-1 } else { y-1 }) * w;
        let v = y*w;
        let t = (if y+1 == h { 0 } else { y+1 }) * w;
        for x in 0..w {
            let l = if x == 0 { w-1 } else { x-1 };
            let r = if x+1 == w { 0 } else { x+1 };
            let n = a[u+l] + a[u+x] + a[u+r] + a[v+l] + a[v+r] + a[t+l] + a[t+x] + a[t+r];
            b[v+x] = (n == 3 || (n == 2 && a[v+x] == 1)) as u8;
        }
    }
}

// L1. A one-byte guard at either end of the row removes horizontal wrap tests.
fn byte_rows(a: &mut [u8], b: &mut [u8], w: usize, h: usize) {
    let s = w+2;
    for y in 0..h {
        let v = y*s;
        a[v] = a[v+w];
        a[v+w+1] = a[v+1];
    }
    for y in 0..h {
        let u = (if y == 0 { h-1 } else { y-1 }) * s;
        let v = y*s;
        let t = (if y+1 == h { 0 } else { y+1 }) * s;
        let top = &a[u..u+s];
        let mid = &a[v..v+s];
        let bot = &a[t..t+s];
        let dst = &mut b[v..v+s];
        for j in 1..w+1 {
            let n = top[j-1]+top[j]+top[j+1]+mid[j-1]+mid[j+1]+bot[j-1]+bot[j]+bot[j+1];
            dst[j] = ((n | mid[j]) == 3) as u8;
        }
    }
}

fn pack(a: &[u8], w: usize, h: usize) -> Vec<u64> {
    let s = w/64+2;
    let mut b = vec![0u64; s*h];
    for y in 0..h {
        for x in 0..w {
            b[y*s+1+x/64] |= (a[y*w+x] as u64) << (x%64);
        }
    }
    b
}

fn unpack(a: &[u64], w: usize, h: usize) -> Vec<u8> {
    let s = w/64+2;
    let mut b = vec![0u8; w*h];
    for y in 0..h {
        for x in 0..w { b[y*w+x] = ((a[y*s+1+x/64] >> (x%64)) & 1) as u8; }
    }
    b
}

// L2. Ripple counter, saturating overflow. For n>=4 the overflow bit stays set.
#[inline(always)]
fn ripple(a: u64,b: u64,c: u64,d: u64,e: u64,f: u64,g: u64,h: u64,i: u64) -> u64 {
    let mut low = 0u64;
    let mut high = 0u64;
    let mut over = 0u64;
    for bit in [a,b,c,d,f,g,h,i] {
        let carry = low & bit;
        over |= high & carry;
        high ^= carry;
        low ^= bit;
    }
    (low | e) & high & !over
}

#[inline(always)]
fn row(a: &[u64], j: usize) -> (u64,u64,u64) {
    (super::left(a[j-1],a[j]), a[j], super::right(a[j],a[j+1]))
}
fn guards(a: &mut [u64], s: usize, h: usize) {
    for y in 0..h {
        let j = y*s;
        a[j] = a[j+s-2];
        a[j+s-1] = a[j+1];
    }
}
fn bits(a: &mut [u64], b: &mut [u64], s: usize, h: usize, method: usize) {
    guards(a,s,h);
    if method==5 || method==7 { vector_rows(a,b,s,h,method==7); return; }
    if method==6 { vertical(a,b,s,h,h); return; }
    if method==8 || method==9 { vertical(a,b,s,h,32); return; }
    if method>=10 { vertical(a,b,s,h,1usize << (method-8)); return; }
    for y in 0..h {
        let u = (if y == 0 { h-1 } else { y-1 }) * s;
        let v = y*s;
        let t = (if y+1 == h { 0 } else { y+1 }) * s;
        for x in 1..s-1 {
            b[v+x] = if method == 2 {
                let (al,am,ar) = row(a,u+x);
                let (bl,bm,br) = row(a,v+x);
                let (cl,cm,cr) = row(a,t+x);
                ripple(al,am,ar,bl,bm,br,cl,cm,cr)
            } else {
                super::block(a[u+x-1],a[u+x],a[u+x+1],a[v+x-1],a[v+x],a[v+x+1],
                             a[t+x-1],a[t+x],a[t+x+1])
            };
        }
    }
}

fn bytes_in(a: &[u8], w: usize, h: usize) -> Vec<u8> {
    let s = w+2;
    let mut b = vec![0u8; s*h];
    for y in 0..h { b[y*s+1..y*s+1+w].copy_from_slice(&a[y*w..y*w+w]); }
    b
}
fn bytes_out(a: &[u8], w: usize, h: usize) -> Vec<u8> {
    let s = w+2;
    let mut b = vec![0u8; w*h];
    for y in 0..h { b[y*w..y*w+w].copy_from_slice(&a[y*s+1..y*s+1+w]); }
    b
}
use std::simd::{u64x4 as V, u8x32 as Bytes};
use std::simd::prelude::*;
// L9+. Convert only at the boundary. Two masks form one 64-cell word.
// The original scalar pack/unpack remain in the test oracle.
fn pack_vec(a: &[u8], w: usize, h: usize) -> Vec<u64> {
    let s = w/64+2;
    let mut b = vec![0u64;s*h];
    for y in 0..h {
        for x in 0..w/64 {
            let pos = y*w + 64*x;
            let low = Bytes::from_slice(&a[pos..]).simd_ne(Bytes::splat(0)).to_bitmask();
            let high = Bytes::from_slice(&a[pos+32..]).simd_ne(Bytes::splat(0)).to_bitmask();
            b[y*s+1+x] = low | (high<<32);
        }
    }
    b
}
fn unpack_vec(a: &[u64], w: usize, h: usize) -> Vec<u8> {
    let s = w/64+2;
    let mut b = vec![0u8;w*h];
    for y in 0..h {
        for x in 0..w/64 {
            let pos = y*w + 64*x;
            let bits = a[y*s+1+x];
            let low = Mask::<i8,32>::from_bitmask(bits & 0xffffffff);
            let high = Mask::<i8,32>::from_bitmask(bits>>32);
            low.select(Bytes::splat(1),Bytes::splat(0)).copy_to_slice(&mut b[pos..]);
            high.select(Bytes::splat(1),Bytes::splat(0)).copy_to_slice(&mut b[pos+32..]);
        }
    }
    b
}


// L4. 32 byte cells. The count is in [0,8]. For a number in [0,15]
// subtracting 1 modulo 256 sets bit 7 exactly when the number was 0.
fn byte_vec(a: &mut [u8], b: &mut [u8], w: usize, h: usize) {
    let s = w+2;
    for y in 0..h {
        let v = y*s;
        a[v] = a[v+w];
        a[v+w+1] = a[v+1];
    }
    for y in 0..h {
        let u = (if y == 0 { h-1 } else { y-1 }) * s;
        let v = y*s;
        let t = (if y+1 == h { 0 } else { y+1 }) * s;
        let mut x = 1usize;
        while x <= w {
            let top = Bytes::from_slice(&a[u+x-1..])+Bytes::from_slice(&a[u+x..])+Bytes::from_slice(&a[u+x+1..]);
            let bot = Bytes::from_slice(&a[t+x-1..])+Bytes::from_slice(&a[t+x..])+Bytes::from_slice(&a[t+x+1..]);
            let middle = Bytes::from_slice(&a[v+x..]);
            let sides = Bytes::from_slice(&a[v+x-1..])+Bytes::from_slice(&a[v+x+1..]);
            let diff = ((top+bot+sides)|middle) ^ Bytes::splat(3);
            let alive = (diff-Bytes::splat(1)) >> Bytes::splat(7);
            alive.copy_to_slice(&mut b[v+x..]);
            x += 32;
        }
    }
}

// L5. Four 64-bit words per vector. Load the neighbouring words as well
// so that bit 0/63 and the internal SIMD lane boundaries are all correct.
#[inline(always)]
fn horizontal(a: &[u64], j: usize) -> (V,V,V,V,V) {
    let c = V::from_slice(&a[j..]);
    let l = (c << V::splat(1)) | (V::from_slice(&a[j-1..]) >> V::splat(63));
    let r = (c >> V::splat(1)) | (V::from_slice(&a[j+1..]) << V::splat(63));
    let p = l ^ r;
    let q = l & r;
    (p ^ c, q | (p & c), p, q, c)
}

#[inline(always)]
fn combine(t: (V,V,V,V,V), m: (V,V,V,V,V), b: (V,V,V,V,V)) -> V {
    let pair = t.0 ^ b.0;
    let carry = (t.0 & b.0) | (pair & m.2);
    let odd = pair ^ m.2;
    let one = (t.1 ^ b.1) ^ (carry ^ m.3);
    let over = (t.1 & b.1) | (carry & m.3);
    (one & (odd | m.4)) & !over
}

fn vector_rows(a: &[u64], b: &mut [u64], s: usize, h: usize, skip: bool) {
    for y in 0..h {
        let u = (if y==0 { h-1 } else { y-1 }) * s;
        let v = y*s;
        let t = (if y+1==h { 0 } else { y+1 }) * s;
        let mut x = 1usize;
        while x<s-1 {
            // L7. If the whole 3x256 centre is empty, at most the two outer
            // cells can be born, each from a vertical line of three.
            if skip && (V::from_slice(&a[u+x..]) | V::from_slice(&a[v+x..]) |
                        V::from_slice(&a[t+x..])) == V::splat(0) {
                let left = (a[u+x-1] & a[v+x-1] & a[t+x-1]) >> 63;
                let right = (a[u+x+4] & a[v+x+4] & a[t+x+4]) << 63;
                V::from_array([left,0,0,right]).copy_to_slice(&mut b[v+x..]);
            } else {
                let result = combine(horizontal(a,u+x), horizontal(a,v+x), horizontal(a,t+x));
                result.copy_to_slice(&mut b[v+x..]);
            }
            x += 4;
        }
    }
}

// L6. Slide a three-row window vertically. It trades arithmetic for strided access.
fn vertical(a: &[u64], b: &mut [u64], s: usize, h: usize, tile: usize) {
    let mut start = 0usize;
    while start < h {
        let stop = (start+tile).min(h);
        let mut x = 1usize;
        while x<s-1 {
            let mut top = horizontal(a,(if start==0 {h-1} else {start-1})*s+x);
            let mut mid = horizontal(a,start*s+x);
            for y in start..stop {
                let down = if y+1==h { 0 } else { y+1 };
                let bot = horizontal(a,down*s+x);
                combine(top,mid,bot).copy_to_slice(&mut b[y*s+x..]);
                top = mid;
                mid = bot;
            }
            x += 4;
        }
        start = stop;
    }
}

// L16/17: one complete 256-cell row fits in a vector. Wrap lane 3 to
// lane 0 and vice versa, keeping the same Boolean network as L6.
#[inline(always)]
fn ring(c: V) -> (V,V,V,V,V) {
    let l = (c<<V::splat(1)) | (c.rotate_elements_right::<1>()>>V::splat(63));
    let r = (c>>V::splat(1)) | (c.rotate_elements_left::<1>()<<V::splat(63));
    let p = l ^ r;
    let q = l & r;
    (p ^ c,q | (p & c),p,q,c)
}
fn ring_pack(a: &[u8],h: usize) -> Vec<V> {
    let b=pack_vec(a,256,h);
    let mut out=vec![V::splat(0);h];
    for j in 0..h {out[j]=V::from_slice(&b[j*6+1..]);}
    out
}
fn ring_unpack(a: &[V]) -> Vec<u8> {
    let mut b=vec![0u64;a.len()*6];
    for j in 0..a.len(){a[j].copy_to_slice(&mut b[j*6+1..]);}
    unpack_vec(&b,256,a.len())
}
#[inline(never)]
fn ring_double(a:&[V], b:&mut [V]) {
    let n=a.len();
    assert!(n>=3 && n==b.len());
    let first=ring(a[0]);
    let mut upper=ring(a[n-1]);
    let mut mid=first;
    for j in 1..n {
        let lower=ring(a[j]);
        b[j-1]=combine(upper,mid,lower);
        upper=mid;
        mid=lower;
    }
    b[n-1]=combine(upper,mid,first);
}
#[inline(never)]
fn ring_in_place(a:&mut [V]) {
    let n=a.len();
    assert!(n>=3);
    let start=a[0];
    let mut upper=ring(a[n-1]);
    let mut mid=ring(start);
    let mut j=1;
    while j<n {
        let lower=ring(a[j]);
        a[j-1]=combine(upper,mid,lower);
        upper=mid;
        mid=lower;
        j+=1;
    }
    a[n-1]=combine(upper,mid,ring(start));
}
fn ring_check() {
    for h in [3usize,4,17,255,256,257] {
        for k in [0usize,1,37,50,99,100,101,102,103] {
            let mut a=initial(256,h,k,193307);
            let mut gold=a.clone();
            let mut x=ring_pack(&a,h);
            let mut y=x.clone();
            let mut z=x.clone();
            for _ in 0..17 {
                direct(&a,&mut gold,256,h);
                ring_double(&x,&mut y);
                ring_in_place(&mut z);
                assert!(y==z && ring_unpack(&y)==gold);
                std::mem::swap(&mut x,&mut y);
                std::mem::swap(&mut a,&mut gold);
            }
        }
    }
}

// L18/19. Assign a quarter of each row to each lane, then lay vectors
// out in vertical strips. Only the first and last strips rotate a lane.
// L18 uses two explicit guard strips; L19 loads the adjacent strips directly.
fn strips_in(a: &[u8], w:usize, h:usize) -> Vec<V> {
    let b=pack_vec(a,w,h);
    let n=w/256;
    let mut out=vec![V::splat(0);(n+2)*h];
    for x in 0..n {
        for y in 0..h {
            let j=y*(4*n+2)+x+1;
            out[(x+1)*h+y]=V::from_array([b[j],b[j+n],b[j+2*n],b[j+3*n]]);
        }
    }
    out
}
fn strips_out(a: &[V], w:usize, h:usize) -> Vec<u8> {
    let n=w/256;
    let mut b=vec![0u64;(4*n+2)*h];
    for x in 0..n {
        for y in 0..h {
            let j=y*(4*n+2)+x+1;
            let row=a[(x+1)*h+y].to_array();
            for i in 0..4 {b[j+i*n]=row[i];}
        }
    }
    unpack_vec(&b,w,h)
}
#[inline(always)]
fn strip_row(a:V,c:V,b:V,first:bool,last:bool)->(V,V,V,V,V) {
    let prev=if first {a.rotate_elements_right::<1>()} else {a};
    let next=if last {b.rotate_elements_left::<1>()} else {b};
    let l=(c<<V::splat(1)) | (prev>>V::splat(63));
    let r=(c>>V::splat(1)) | (next<<V::splat(63));
    let p=l^r;
    let q=l&r;
    (p^c,q|(p&c),p,q,c)
}
#[inline(always)]
fn strip_update(l:&[V],c:&[V],r:&[V],out:&mut[V],first:bool,last:bool) {
    let h=c.len();
    assert!(h>=3 && l.len()==h && r.len()==h && out.len()==h);
    let mut top=strip_row(l[h-1],c[h-1],r[h-1],first,last);
    let mut mid=strip_row(l[0],c[0],r[0],first,last);
    for y in 1..h {
        let bot=strip_row(l[y],c[y],r[y],first,last);
        out[y-1]=combine(top,mid,bot);
        top=mid;
        mid=bot;
    }
    out[h-1]=combine(top,mid,strip_row(l[0],c[0],r[0],first,last));
}
fn strips(a:&mut[V],b:&mut[V],n:usize,h:usize,guards:bool){
    if guards {
        for y in 0..h {
            a[y]=a[n*h+y].rotate_elements_right::<1>();
            a[(n+1)*h+y]=a[h+y].rotate_elements_left::<1>();
        }
    } else if n==1 {
        ring_double(&a[h..2*h],&mut b[h..2*h]);
        return;
    } else {
        strip_update(&a[n*h..(n+1)*h],&a[h..2*h],&a[2*h..3*h],&mut b[h..2*h],true,false);
        strip_update(&a[(n-1)*h..n*h],&a[n*h..(n+1)*h],&a[h..2*h],&mut b[n*h..(n+1)*h],false,true);
    }
    let start=if guards {1} else {2};
    let end=if guards {n+1} else {n};
    for x in start..end {
        strip_update(&a[(x-1)*h..x*h],&a[x*h..(x+1)*h],&a[(x+1)*h..(x+2)*h],
                     &mut b[x*h..(x+1)*h],false,false);
    }
}
// L20. Convert directly between bytes and aligned vertical strips. This
// avoids building a second, row-major packed board at either boundary.
#[inline(always)]
fn to_word(a:&[u8], k:usize) -> u64 {
    let lo=Bytes::from_slice(&a[k..]).simd_ne(Bytes::splat(0)).to_bitmask();
    let hi=Bytes::from_slice(&a[k+32..]).simd_ne(Bytes::splat(0)).to_bitmask();
    lo | (hi<<32)
}
#[inline(always)]
fn from_word(a:&mut [u8], k:usize, v:u64) {
    let ones=Bytes::splat(1);
    let zero=Bytes::splat(0);
    Mask::<i8,32>::from_bitmask(v & 0xffffffff).select(ones,zero).copy_to_slice(&mut a[k..]);
    Mask::<i8,32>::from_bitmask(v>>32).select(ones,zero).copy_to_slice(&mut a[k+32..]);
}
fn direct_in(a:&[u8], w:usize, h:usize) -> Vec<V> {
    let n=w/256;
    let lane=w/4;
    let mut v=vec![V::splat(0);(n+2)*h];
    for y in 0..h {
        for x in 0..n {
            let k=y*w+x*64;
            v[(x+1)*h+y]=V::from_array([to_word(a,k),to_word(a,k+lane),
                                        to_word(a,k+2*lane),to_word(a,k+3*lane)]);
        }
    }
    v
}
fn direct_out(v:&[V], w:usize, h:usize) -> Vec<u8> {
    let n=w/256;
    let lane=w/4;
    let mut a=vec![0u8;w*h];
    for y in 0..h {
        for x in 0..n {
            let k=y*w+x*64;
            let row=v[(x+1)*h+y].to_array();
            from_word(&mut a,k,row[0]);
            from_word(&mut a,k+lane,row[1]);
            from_word(&mut a,k+2*lane,row[2]);
            from_word(&mut a,k+3*lane,row[3]);
        }
    }
    a
}
fn strips_check() {
    for (w,h) in [(256usize,3usize),(512,5),(768,17),(1024,33),(1536,37),(4096,61)] {
        for k in [0usize,1,50,100,101,102,103] {
            let mut a=initial(w,h,k,771919);
            let mut gold=a.clone();
            let mut x=strips_in(&a,w,h);
            assert!(x==direct_in(&a,w,h) && a==direct_out(&x,w,h));
            let mut y=x.clone();
            let mut z=x.clone();
            let mut t=x.clone();
            for _ in 0..17 {
                direct(&a,&mut gold,w,h);
                strips(&mut x,&mut y,w/256,h,true);
                strips(&mut z,&mut t,w/256,h,false);
                assert!(strips_out(&y,w,h)==gold && strips_out(&t,w,h)==gold && direct_out(&t,w,h)==gold);
                std::mem::swap(&mut x,&mut y);
                std::mem::swap(&mut z,&mut t);
                std::mem::swap(&mut a,&mut gold);
            }
        }
    }
}

fn check() {
    strips_check();
    ring_check();
    for n in 0u64..512 {
        let mut q = [0u64;9];
        let mut k = 0usize;
        for j in 0..9 {
            q[j] = if (n>>j)&1 == 1 { u64::MAX } else { 0 };
            if j != 4 && q[j] != 0 { k += 1; }
        }
        let expected = if k == 3 || (q[4] != 0 && k == 2) { u64::MAX } else { 0 };
        assert_eq!(step(q[0],q[1],q[2],q[3],q[4],q[5],q[6],q[7],q[8]),expected);
        assert_eq!(ripple(q[0],q[1],q[2],q[3],q[4],q[5],q[6],q[7],q[8]),expected);
    }
    let mut count = 0usize;
    for (w,h) in [(256usize,3usize),(256,17),(512,33),(768,61),(1024,128)] {
        for kind in [0usize,1,11,37,50,83,100,101,102,103] {
            let start = initial(w,h,kind,710319+kind as u64);
            for method in 1..=15 {
                let mut reference = start.clone();
                let mut out = reference.clone();
                let mut a = pack(&start,w,h);
                let mut b = a.clone();
                let mut c = bytes_in(&start,w,h);
                let mut d = c.clone();
                assert_eq!(unpack(&a,w,h),start);
                assert_eq!(pack_vec(&start,w,h),a);
                assert_eq!(unpack_vec(&a,w,h),start);
                for t in 1..=33 {
                    direct(&reference,&mut out,w,h);
                    std::mem::swap(&mut reference,&mut out);
                    if method==1 || method==4 {
                        if method==1 { byte_rows(&mut c,&mut d,w,h); }
                        else { byte_vec(&mut c,&mut d,w,h); }
                        std::mem::swap(&mut c,&mut d);
                        assert!(bytes_out(&c,w,h)==reference);
                    } else {
                        bits(&mut a,&mut b,w/64+2,h,method);
                        std::mem::swap(&mut a,&mut b);
                        assert!(unpack(&a,w,h)==reference);
                    }
                    if kind==101 && t==4 && h>4 {
                        for y in 0..h { for x in 0..w {
                            assert_eq!(reference[((y+1)%h)*w+(x+1)%w],start[y*w+x]);
                        }}
                    }
                    count += 1;
                }
            }
        }
    }
    println!("OK local=512 strip_comparisons=1428 narrow_comparisons=1836 board_comparisons={}",count);
}

fn digest(a: &[u8]) -> u64 {
    let mut h = 14695981039346656037u64;
    for &c in a { h = (h ^ (c as u64)).wrapping_mul(1099511628211); }
    h
}

fn run_case(method: usize,w: usize,h: usize,steps: usize,kind: usize,seed: u64) {
    assert!(method<=20);
    assert!(w >= 256 && w%256==0 && h>=3 && steps>0);
    let original = initial(w,h,kind,seed);
    let dt;
    let mut io = 0u128;
    let final_state;
    if method>=18 {
        let t0=Instant::now();
        let mut a=if method==20 {direct_in(&original,w,h)} else {strips_in(&original,w,h)};
        io+=t0.elapsed().as_nanos();
        let mut b=a.clone();
        let t=Instant::now();
        for _ in 0..steps {
            strips(&mut a,&mut b,w/256,h,method==18);
            std::mem::swap(&mut a,&mut b);
        }
        black_box(&a);
        dt=t.elapsed().as_nanos();
        let t1=Instant::now();
        final_state=if method==20 {direct_out(&a,w,h)} else {strips_out(&a,w,h)};
        io+=t1.elapsed().as_nanos();
    } else if method>=16 {
        assert_eq!(w,256);
        let t0=Instant::now();
        let mut a=ring_pack(&original,h);
        io+=t0.elapsed().as_nanos();
        let mut b=a.clone();
        let t=Instant::now();
        if method==16 {
            for _ in 0..steps {
                ring_double(&a,&mut b);
                std::mem::swap(&mut a,&mut b);
            }
        } else {
            for _ in 0..steps {ring_in_place(&mut a);}
        }
        black_box(&a);
        dt=t.elapsed().as_nanos();
        let t1=Instant::now();
        final_state=ring_unpack(&a);
        io+=t1.elapsed().as_nanos();
    } else if method <= 1 || method==4 {
        let t0 = Instant::now();
        let mut a = if method==0 { original.clone() } else { bytes_in(&original,w,h) };
        io += t0.elapsed().as_nanos();
        let mut b = a.clone();
        let t = Instant::now();
        for _ in 0..steps {
            if method==0 { direct(&a,&mut b,w,h); }
            else if method==1 { byte_rows(&mut a,&mut b,w,h); }
            else { byte_vec(&mut a,&mut b,w,h); }
            std::mem::swap(&mut a,&mut b);
        }
        black_box(&a);
        dt = t.elapsed().as_nanos();
        let t1 = Instant::now();
        final_state = if method==0 { a } else { bytes_out(&a,w,h) };
        io += t1.elapsed().as_nanos();
    } else {
        let t0 = Instant::now();
        let mut a = if method>=9 { pack_vec(&original,w,h) } else { pack(&original,w,h) };
        io += t0.elapsed().as_nanos();
        let mut b = a.clone();
        let t = Instant::now();
        for _ in 0..steps {
            bits(&mut a,&mut b,w/64+2,h,method);
            std::mem::swap(&mut a,&mut b);
        }
        black_box(&a);
        dt = t.elapsed().as_nanos();
        let t1 = Instant::now();
        final_state = if method>=9 { unpack_vec(&a,w,h) } else { unpack(&a,w,h) };
        io += t1.elapsed().as_nanos();
    }
    println!("{},{},{},{},{},{},{},{},{}",method,w,h,steps,kind,seed,dt,io,digest(&final_state));
}

pub fn run() {
    let args: Vec<String> = std::env::args().collect();
    if args.len()==1 { check(); return; }
    assert_eq!(args.len(),7);
    run_case(args[1].parse().unwrap(),args[2].parse().unwrap(),args[3].parse().unwrap(),
        args[4].parse().unwrap(),args[5].parse().unwrap(),args[6].parse().unwrap());
}
