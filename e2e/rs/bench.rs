// A single array pass is the measured unit. The integer checker takes no
// floating-point accuracy assumption. Its guesses are arbitrary u32s.
use std::time::Instant;
use std::hint::black_box;
use std::io::Write;

use super::rsqrt_bits;
const BASE: u32 = 0x3f800000;
const N: usize = 1<<24;
#[inline(never)]
fn pass(a: &[u32], b: &mut [u32]) {
    assert_eq!(a.len(),b.len());
    for j in 0..a.len() { b[j] = rsqrt_bits(a[j]); }
}

fn sanity() {
    for raw in [0u32,1,BASE-1,BASE+N as u32,0x7fc00000,0x80000000,u32::MAX] {
        assert_eq!(rsqrt_bits(raw),0);
    }
    assert_eq!(rsqrt_bits(BASE),BASE);
    println!("OK endpoints and domain sentinels");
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
    let mut a = vec![0u32;n];
    let mut b = vec![0u32;n];
    for j in 0..n {
        let k = if dump { j as u32 } else {
            (j as u32).wrapping_mul(0x9e3779b1).wrapping_add(0x51c123) & 0xffffff
        };
        a[j] = BASE+k;
    }
    if dump {
        assert!(n==N && repeats==1);
        pass(&a,&mut b);
        let mut dst = std::io::stdout();
        let mut buf = [0u8;16384];
        for chunk in b.chunks(4096) {
            for j in 0..chunk.len() {
                buf[j*4..j*4+4].copy_from_slice(&chunk[j].to_le_bytes());
            }
            dst.write_all(&buf[..chunk.len()*4]).unwrap();
        }
    } else {
        pass(&a,&mut b);
        let start=Instant::now();
        for _ in 0..repeats {
            pass(black_box(&a),&mut b);
            black_box(&b);
        }
        let ns=start.elapsed().as_nanos();
        let mut h=14695981039346656037u64;
        for v in b { h=(h^(v as u64)).wrapping_mul(1099511628211); }
        println!("{},{},{},{},{}",m,n,repeats,ns,h);
    }
}
