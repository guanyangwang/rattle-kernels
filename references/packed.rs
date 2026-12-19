#![feature(portable_simd)]
use std::time::Instant;
use std::hint::black_box;
include!("../build/references/single.rs");
include!("../build/references/input.rs");
unsafe extern "C" { fn tick_simd(map:*mut u64); }
#[repr(align(32))]
struct Board([u64;1024]);

fn main(){
    let args:Vec<usize>=std::env::args().skip(1).map(|v|v.parse().unwrap()).collect();
    let (m,w,h,count,kind,seed)=(args[0],args[1],args[2],args[3],args[4],args[5]);
    assert!(w%256==0 && w>0 && h>=3 && w<=16384 && h<=16384 && count>0);
    let mut plain=initial(w,h,kind,seed as u64);
    let duration;
    if m==97 {
        assert_eq!((w,h),(256,256));
        let mut board=Board([0;1024]);
        for j in 0..w*h {board.0[j/64]|=(plain[j] as u64)<<(j%64);}
        let t=Instant::now();
        for _ in 0..count {
            // The external function expects 256 aligned rows of 256 bits.
            unsafe{tick_simd(board.0.as_mut_ptr());}
        }
        black_box(&board.0);
        duration=t.elapsed();
        for j in 0..w*h {plain[j]=((board.0[j/64]>>(j%64))&1) as u8;}
    } else {
        assert_eq!(m,98);
        let stride=w/64+2;
        let mut a=vec![0u64;(h+2)*stride];let mut b=a.clone();
        for y in 0..h {for x in 0..w {
            a[(y+1)*stride+1+x/64]|=(plain[y*w+x] as u64)<<(63-x%64);
        }}
        let t=Instant::now();
        for _ in 0..count {
            for y in 1..=h {
                let j=y*stride;
                a[j]=a[j+stride-2];a[j+stride-1]=a[j+1];
            }
            a.copy_within(h*stride..(h+1)*stride,0);
            a.copy_within(stride..2*stride,(h+1)*stride);
            Packed::<4>::serial(&a,&mut b[stride..(h+1)*stride],stride,h);
            std::mem::swap(&mut a,&mut b);
        }
        black_box(&a);
        duration=t.elapsed();
        for y in 0..h {for x in 0..w {
            plain[y*w+x]=((a[(y+1)*stride+1+x/64]>>(63-x%64))&1) as u8;
        }}
    }
    println!("{m},{w},{h},{count},{kind},{seed},{},0,{}",duration.as_nanos(),digest(&plain));
}
