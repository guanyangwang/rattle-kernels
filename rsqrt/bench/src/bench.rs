// A single array pass is the measured unit. The integer checker takes no
// floating-point accuracy assumption. Its guesses are arbitrary u32s.
use std::time::Instant;
use std::hint::black_box;
use std::io::Write;
use std::simd::{StdFloat, f32x8};
use super::result_bits;
const BASE: u32 = 0x3f800000;
const N: usize = 1<<24;
const Q: u32 = 0x5f3759df;
const BEST: u32 = 0x5f376907;

#[inline(always)]
fn seed(x: f32,k: u32) -> f32 { f32::from_bits(k.wrapping_sub(x.to_bits()>>1)) }
#[inline(always)]
fn correction(x: f32,y: f32,c: f32) -> f32 { y*(c-((0.5*x)*y)*y) }
#[inline(always)]
fn quake(x: f32) -> f32 { correction(x,seed(x,Q),1.5) }
#[inline(always)]
fn tuned(x: f32) -> f32 { correction(x,seed(x,BEST),f32::from_bits(0x3fc01ccd)) }
#[inline(always)]
fn tuned_twice(x: f32) -> f32 { correction(x,tuned(x),f32::from_bits(0x3fc00005)) }
#[inline(always)]
fn fused(x: f32,y: f32) -> f32 {
    let r = (-x*y).mul_add(y,1.0);
    (0.5*y).mul_add(r,y)
}
#[inline(always)]
fn compensated(x: f32,y: f32) -> f32 {
    let xy = x*y;
    let lo = x.mul_add(y,-xy);
    let r = (-xy).mul_add(y,1.0);
    let e = (-lo).mul_add(y,r);
    (0.5*y).mul_add(e,y)
}
#[inline(always)]
fn cubic(x: f32, y: f32) -> f32 {
    let xy = x*y;
    let lo = x.mul_add(y,-xy);
    let r = (-xy).mul_add(y,1.0);
    let e = (-lo).mul_add(y,r);
    let adj = (0.75*e).mul_add(e,e);
    (0.5*y).mul_add(adj,y)
}
#[inline(always)]
fn mixed(x: f32, y: f32) -> f32 {
    let z = y as f64;
    let r = (-(x as f64)*z).mul_add(z,1.0);
    (0.5*z).mul_add((0.75*r).mul_add(r,r),z) as f32
}
#[inline(always)]
fn fix(x: f32,y: f32) -> f32 {
    f32::from_bits(super::repaired_bits(x.to_bits(),y.to_bits().wrapping_sub(0x3e800000)))
}
#[inline(always)]
fn shared(x: f32,y: f32) -> f32 {
    f32::from_bits(super::shared_bits(x.to_bits(),y.to_bits().wrapping_sub(0x3e800000)))
}
#[inline(always)]
fn check_guess(x: f32,y: f32) -> f32 {
    f32::from_bits(result_bits(x.to_bits(),y.to_bits().wrapping_sub(0x3e800000)))
}
#[inline(always)]
fn fine(x: f32) -> f32 { (1.0f64/(x as f64).sqrt()) as f32 }

macro_rules! uniform {
    ($a:ident, $b:ident, $x:ident, $expr:expr) => {{
        for j in 0..$a.len() {
            let $x = $a[j];
            $b[j] = $expr;
        }
    }};
}

#[inline(never)]
fn pass(method: usize, a: &[f32], b: &mut [f32]) {
    assert_eq!(a.len(),b.len());
    match method {
        0 => uniform!(a,b,x,1.0f32/x.sqrt()),
        1 => uniform!(a,b,x,seed(x,Q)),
        2 => uniform!(a,b,x,quake(x)),
        3 => uniform!(a,b,x,correction(x,quake(x),1.5)),
        4 => uniform!(a,b,x,correction(x,seed(x,0x5f375a85),1.5)),
        5 => uniform!(a,b,x,tuned(x)),
        6 => uniform!(a,b,x,tuned_twice(x)),
        7 => uniform!(a,b,x,fused(x,tuned_twice(x))),
        8 => uniform!(a,b,x,compensated(x,tuned_twice(x))),
        9 => uniform!(a,b,x,fine(x)),
        10 => uniform!(a,b,x,f32::from_bits(result_bits(x.to_bits(),0))),
        11 => uniform!(a,b,x,check_guess(x,1.0f32/x.sqrt())),
        12 => uniform!(a,b,x,check_guess(x,fine(x))),
        13 => uniform!(a,b,x,check_guess(x,compensated(x,tuned_twice(x)))),
        14 => {
            let mut j=0usize;
            while j<a.len() {
                let v=f32x8::from_slice(&a[j..]);
                (f32x8::splat(1.0)/v.sqrt()).copy_to_slice(&mut b[j..]);
                j+=8;
            }
        }
        15 => uniform!(a,b,x,fix(x,1.0f32/x.sqrt())),
        16 => uniform!(a,b,x,fix(x,compensated(x,tuned_twice(x)))),
        17 => uniform!(a,b,x,cubic(x,tuned_twice(x))),
        18 => uniform!(a,b,x,mixed(x,tuned_twice(x))),
        19 => uniform!(a,b,x,compensated(x,fused(x,tuned_twice(x)))),
        20 => uniform!(a,b,x,cubic(x,fused(x,tuned_twice(x)))),
        21 => uniform!(a,b,x,cubic(x,compensated(x,tuned_twice(x)))),
        22 => uniform!(a,b,x,cubic(x,1.0f32/x.sqrt())),
        23 => uniform!(a,b,x,mixed(x,1.0f32/x.sqrt())),
        24 => uniform!(a,b,x,check_guess(x,mixed(x,tuned_twice(x)))),
        25 => uniform!(a,b,x,shared(x,fine(x))),
        26 => uniform!(a,b,x,shared(x,cubic(x,tuned_twice(x)))),
        27 => uniform!(a,b,x,shared(x,cubic(x,1.0f32/x.sqrt()))),
        28 => uniform!(a,b,x,check_guess(x,cubic(x,1.0f32/x.sqrt()))),
        _ => panic!("unknown method"),
    }
}

fn sanity() {
    for raw in [BASE,BASE+1,0x3fffffff,0x40000000,0x402af123,0x407fffff] {
        let x = f32::from_bits(raw);
        let r = fine(x).to_bits();
        for g in [0u32,1,8388607,8388608,8388609,16777215,16777216,16777217,u32::MAX] {
            assert_eq!(result_bits(raw,g),r);
            assert_eq!(super::shared_bits(raw,g),r);
            assert_eq!(super::repaired_bits(raw,g),r);
        }
    }
    assert_eq!(result_bits(BASE-1,0),0);
    assert_eq!(result_bits(BASE+N as u32,0),0);
    println!("OK endpoint and hostile-guess tests");
}

pub fn run() {
    let args: Vec<String> = std::env::args().collect();
    if args.len()==1 { sanity(); return; }
    assert_eq!(args.len(),5);
    let m: usize = args[1].parse().unwrap();
    let n: usize = args[2].parse().unwrap();
    let repeats: usize = args[3].parse().unwrap();
    let dump = args[4]=="dump";
    assert!(n<=N && n%8==0 && n>0 && repeats>0);
    let mut a = vec![0.0f32;n];
    let mut b = vec![0.0f32;n];
    for j in 0..n {
        let k = if dump { j as u32 } else {
            (j as u32).wrapping_mul(0x9e3779b1).wrapping_add(0x51c123) & 0xffffff
        };
        a[j] = f32::from_bits(BASE+k);
    }
    if dump {
        assert!(n==N && repeats==1);
        pass(m,&a,&mut b);
        let mut dst = std::io::stdout();
        let mut buf = [0u8;16384];
        for chunk in b.chunks(4096) {
            for j in 0..chunk.len() {
                buf[j*4..j*4+4].copy_from_slice(&chunk[j].to_bits().to_le_bytes());
            }
            dst.write_all(&buf[..chunk.len()*4]).unwrap();
        }
    } else {
        pass(m,&a,&mut b);
        let start=Instant::now();
        for _ in 0..repeats {
            pass(m,black_box(&a),&mut b);
            black_box(&b);
        }
        let ns=start.elapsed().as_nanos();
        let mut h=14695981039346656037u64;
        for v in b { h=(h^(v.to_bits() as u64)).wrapping_mul(1099511628211); }
        println!("{},{},{},{},{}",m,n,repeats,ns,h);
    }
}
