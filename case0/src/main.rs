#![no_std]
#![no_main]
#![allow(unused_variables)]

use axstd::*;
use axstd::boxed::Box;

#[unsafe(no_mangle)]
fn main() {
    { let b = Box::new("🎉"); println!("Case0 {b}"); }
    let v1 = thread::available_parallelism();
    let v2 = 60;
    let v3 = process::exit(v2);
    let v4 = -109;
    let v5 = process::exit(v4);
    let v6 = time::Instant::now();
    let mut v7 = io::stdin();
    let v8: &'_ time::Instant = &v6;
    let v9: &'_ mut io::Stdin = &mut v7;
    let v10 = <time::Instant as ops::Sub<time::Instant>>::sub(v6, v6);
    let mut v11 = <time::Instant as ops::Add<os::arceos::api::modules::axhal::time::Duration>>::add(v6, v10);
    drop(v9);
    let v13: &'_ mut io::Stdin = &mut v7;
    let v14 = time::Instant::duration_since(v8, v11);
    thread::yield_now();
    let v16 = [238, 40, 74];
    let mut v17 = Box::new(v16);
    let v18 = &mut v17[..];
    let v19 = <io::Stdin as io::prelude::Read>::read(v13, v18);
    thread::sleep(v14);
    let v21 = time::Instant::elapsed(v8);
    let v22 = -122;
    let v23 = thread::exit(v22);
    let v24: &'_ mut time::Instant = &mut v11;
    let v25 = time::Instant::checked_sub(v8, v10);
    let v26 = io::stdout();
    let v27 = <time::Instant as ops::Sub<time::Instant>>::sub(v11, v6);
    let v28: &'_ io::Stdout = &v26;
    <time::Instant as ops::SubAssign<os::arceos::api::modules::axhal::time::Duration>>::sub_assign(v24, v21);
    let v30 = time::Instant::checked_sub(v8, v10);
    let mut v31 = io::Stdout::lock(v28);
    let v32 = thread::available_parallelism();
    let v33 = time::Instant::now();
    let v34 = <time::Instant as ops::Sub<time::Instant>>::sub(v11, v33);
    let v35: &'_ mut io::StdoutLock::<'_> = &mut v31;
    let v36 = time::Instant::checked_sub(v8, v10);
    let mut v37 = <time::Instant as ops::Sub<os::arceos::api::modules::axhal::time::Duration>>::sub(v33, v14);
    let v38 = time::Instant::checked_add(v8, v27);
    let v39: &'_ io::Stdout = &v26;
    let v40: &'_ mut time::Instant = &mut v37;
    thread::sleep_until(v21);
    let v42 = io::stdout();
    let v43 = time::Instant::now();
    let v44 = <time::Instant as ops::Add<os::arceos::api::modules::axhal::time::Duration>>::add(v37, v34);
    let v45 = io::Stdout::lock(v28);
    let v46: &'_ io::Stdin = &v7;
    let v47 = [102, 103, 63];
    let v48 = Box::new(v47);
    let v49 = &v48[..];
    let v50 = <io::StdoutLock::<'_> as io::prelude::Write>::write(v35, v49);
    let v51 = <time::Instant as core::clone::Clone>::clone(v8);
    let v52 = time::Instant::duration_since(v8, v11);
    println!("v5: {:?}",v5);
    println!("v10: {:?}",v10);
    println!("v34: {:?}",v34);
    println!("v1: {:?}",v1);
    println!("v23: {:?}",v23);
    println!("v50: {:?}",v50);
    println!("v19: {:?}",v19);
    println!("v48: {:?}",v48);
    println!("v52: {:?}",v52);
    println!("v14: {:?}",v14);
    println!("v27: {:?}",v27);
    println!("v3: {:?}",v3);
    println!("v21: {:?}",v21);
    println!("v32: {:?}",v32);
}
