// Precompute only the input sequence. Every algorithm step is in rsqrt_batch.
use std::time::Instant;
use std::hint::black_box;
use std::io::{Read,Write};

use super::{rsqrt_bits,rsqrt_batch};
const BASE: u32 = 0x3f800000;
const N: usize = 1<<24;
#[inline(never)]
fn pass(a: &[u32], b: &mut [u32]) {
    assert_eq!(a.len(),b.len());
    rsqrt_batch(a,b);
}

fn sanity() {
    for raw in [0u32,0x7f800000,0x7fc00000,0x80000000,u32::MAX] {
        assert_eq!(rsqrt_bits(raw),0);
    }
    assert_eq!(rsqrt_bits(BASE),BASE);
    assert_eq!(rsqrt_bits(0x00800000),0x5f000000);
    assert_eq!(rsqrt_bits(1),0x64b504f3);
    assert_eq!(rsqrt_bits(0x7f7fffff),0x1f800000);
    for n in 0..67usize {
        let mut src = vec![0u32;n];
        let mut dst = vec![123u32;n];
        for j in 0..n {
            src[j] = [BASE,0,BASE+7,0xff800001,BASE+N as u32-1,0xffffffff,0x40000000,BASE+123456][j%8];
        }
        rsqrt_batch(&src,&mut dst);
        for j in 0..n { assert_eq!(dst[j],rsqrt_bits(src[j])); }
    }
    println!("OK endpoints and domain sentinels, lengths 0..66");
}

pub fn run() {
    let args: Vec<String> = std::env::args().collect();
    if args.len()==1 { sanity(); return; }
    if args[1]=="raw" {
        let mut bytes=Vec::new();
        std::io::stdin().read_to_end(&mut bytes).unwrap();
        assert!(bytes.len()%4==0);
        let a:Vec<u32>=bytes.chunks_exact(4).map(|c|u32::from_le_bytes([c[0],c[1],c[2],c[3]])).collect();
        let mut b=vec![0xccccccccu32;a.len()];
        pass(&a,&mut b);
        for (v,c) in b.iter().zip(bytes.chunks_exact_mut(4)){ c.copy_from_slice(&v.to_le_bytes()); }
        std::io::stdout().write_all(&bytes).unwrap();
        return;
    }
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
        let v=(j as u32).wrapping_mul(0x9e3779b1).wrapping_add(0x51c123);
        a[j] = if dump { BASE+k } else { match m {
            0 => BASE+k, 1 => 0x800000+(v%0x7f000000),
            2 => 1+(v%0x7fffff), 3 => v, 4 => 1+(v%0x7f7fffff),
            _ => panic!(),
        }};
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
