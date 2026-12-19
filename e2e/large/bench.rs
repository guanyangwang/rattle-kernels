// Timing and test harness only. No step, row rearrangement or packing here.
use std::time::Instant;
use std::hint::black_box;
use std::io::{Read,Write};
use super::evolve;
const WIDTH: usize = 1024;
const N: usize = WIDTH * WIDTH;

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

fn hash(data: &[u8]) -> u64 {
    let mut h=14695981039346656037u64;
    for &c in data { h=(h^(c as u64)).wrapping_mul(1099511628211); }
    h
}

pub fn run() {
    let args: Vec<String> = std::env::args().collect();
    let mut dst = vec![165u8;N];
    let mut tmp = vec![90u8;N];
    let mut a = vec![0xa55a00ff1993abcd_u64;N/64];
    let mut b = vec![!0u64;N/64];
    if args.len()==1 {
        let start=initial(WIDTH,WIDTH,101,771919);
        evolve(&start,&mut dst,&mut tmp,&mut a,&mut b,0);
        assert_eq!(dst,start);
        evolve(&start,&mut dst,&mut tmp,&mut a,&mut b,4);
        for y in 0..WIDTH {
            for x in 0..WIDTH {
                assert_eq!(dst[y*WIDTH+x],start[((y+WIDTH-1)%WIDTH)*WIDTH+(x+WIDTH-1)%WIDTH]);
            }
        }
        println!("OK zero and translated glider");
        return;
    }
    assert_eq!(args.len(),6);
    let t: usize = args[2].parse().unwrap();
    let kind: usize = args[3].parse().unwrap();
    let seed: u64 = args[4].parse().unwrap();
    let reps: usize = args[5].parse().unwrap();
    assert!(t<=96 && reps>0);
    let mut start=initial(WIDTH,WIDTH,kind,seed);
    if args[1]=="input" || args[1]=="frames" {
        std::io::stdin().read_exact(&mut start).unwrap();
    }
    if args[1]=="sweep" || args[1]=="frames" {
        let mut stream=std::io::stdout();
        for i in 0..=t {
            evolve(&start,&mut dst,&mut tmp,&mut a,&mut b,i);
            stream.write_all(&dst).unwrap();
        }
        return;
    }
    evolve(&start,&mut dst,&mut tmp,&mut a,&mut b,t);
    if args[1]=="input" || args[1]=="dump" {
        std::io::stdout().write_all(&dst).unwrap();
        return;
    }
    assert_eq!(args[1],"bench");
    let clock=Instant::now();
    for _ in 0..reps {
        evolve(black_box(&start),black_box(&mut dst),black_box(&mut tmp),
               black_box(&mut a),black_box(&mut b),black_box(t));
        black_box(&dst);
    }
    let ns=clock.elapsed().as_nanos();
    println!("{},{},{},{},{},{},{}",WIDTH,t,kind,seed,reps,ns,hash(&dst));
}
