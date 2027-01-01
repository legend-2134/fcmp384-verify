#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(non_upper_case_globals)]
// Weierstrass curve support 
// Use python scripts to generate code for NIST256, or your own curve
//
// Mike Scott 4th September 2024
// TII
//
// code for 32/64-bit processor for NIST256 curve can be generated  by 
//
// python curve_rust.py 32/64 NIST256
//

// make sure decoration and generic are both set to False in monty_rust.py or pseudo_rust.py

/*** Insert automatically generated code for modulus field.rs here ***/


//Automatically generated modular arithmetic Rust code for pseudo-Mersenne primes
//Command line : python pseudo_rust.py 64 HELIOS383
//Python Script by Mike Scott (Technology Innovation Institute, UAE, 2025)

type SPINT = u64;
type SSPINT = i64;
type DPINT = u128;
type SDPINT = i128;
//propagate carries
#[allow(unused_variables)]
#[inline]
fn prop(n: &mut [SPINT;7]) -> SPINT {
	let mask=((1 as SPINT)<<55)-1;
	let mut carry=(n[0] as SSPINT)>>55;
	n[0]&=mask;
	for i in 1..6 {
		carry += n[i] as SSPINT;
		n[i] = (carry as SPINT) & mask;
		carry>>=55;
	}
	n[6]+=carry as SPINT;
	return ((n[6] as SSPINT)>>63) as SPINT;
}

//Montgomery final subtract
#[allow(unused_variables)]
#[inline]
fn modfsb(n: &mut[SPINT;7]) -> SPINT {
	n[0]+=187 as SPINT;
	n[6]-=0x20000000000000 as SPINT;
	let carry=prop(n);
	n[0]-=(187)&(carry as SPINT);
	n[6]+=(0x20000000000000 as SPINT)&(carry as SPINT);
 	prop(n);
	return carry&1;
}

// Modular multiplication by an integer, c=c*b mod 2p
#[inline]
fn modmli(b: usize,c: &mut [SPINT;7]) {
	let mut t=0 as DPINT;
	let mask=((1 as SPINT)<<55)-1;
	t+=(c[0] as DPINT)*(b as DPINT); let v0=(t as SPINT) & mask; t=t>>55;
	t+=(c[1] as DPINT)*(b as DPINT); let v1=(t as SPINT) & mask; t=t>>55;
	t+=(c[2] as DPINT)*(b as DPINT); let v2=(t as SPINT) & mask; t=t>>55;
	t+=(c[3] as DPINT)*(b as DPINT); let v3=(t as SPINT) & mask; t=t>>55;
	t+=(c[4] as DPINT)*(b as DPINT); let v4=(t as SPINT) & mask; t=t>>55;
	t+=(c[5] as DPINT)*(b as DPINT); let v5=(t as SPINT) & mask; t=t>>55;
	t+=(c[6] as DPINT)*(b as DPINT); let v6=(t as SPINT) & mask; t=t>>55;
// second reduction pass
	let mut nv=v6;
	let mut ut=t as DPINT;
	ut=(ut<<2)+((nv>>53) as DPINT); nv&=0x1fffffffffffff;
	ut*=187;
	let s=v0+((ut as SPINT)&mask);
	c[0]=(s&mask) as SPINT;
	let carry=(s>>55)+((ut>>55) as SPINT);
	c[1]=v1+carry;
	c[2]=v2;
	c[3]=v3;
	c[4]=v4;
	c[5]=v5;
	c[6]=nv;
	return;
}

//Modular addition - can be used in all cases - reduce less than 2p
#[allow(unused_variables)]
#[inline]
fn modadd(b: &[SPINT;7],n: &mut [SPINT;7]) {
	n[0]=n[0]+b[0];
	n[1]=n[1]+b[1];
	n[2]=n[2]+b[2];
	n[3]=n[3]+b[3];
	n[4]=n[4]+b[4];
	n[5]=n[5]+b[5];
	n[6]=n[6]+b[6];
	n[0]+=374 as SPINT;
	n[6]-=0x40000000000000 as SPINT;
	let carry=prop(n);
	n[0]-=(374)&(carry as SPINT);
	n[6]+=(0x40000000000000 as SPINT)&(carry as SPINT);
 	prop(n);
	return;
}

//Fast modular addition - can be used if output is consumed ONLY by multiplication or squaring
#[allow(unused_variables)]
#[inline]
fn modaddf(b: &[SPINT;7],n: &mut [SPINT;7]) {
	n[0]=n[0]+b[0];
	n[1]=n[1]+b[1];
	n[2]=n[2]+b[2];
	n[3]=n[3]+b[3];
	n[4]=n[4]+b[4];
	n[5]=n[5]+b[5];
	n[6]=n[6]+b[6];
	return;
}

//Modular subtraction - can be used in all cases - reduce less than 2p
#[allow(unused_variables)]
#[inline]
fn modsub(b: &[SPINT;7],n: &mut [SPINT;7]) {
	n[0]=n[0]-b[0];
	n[1]=n[1]-b[1];
	n[2]=n[2]-b[2];
	n[3]=n[3]-b[3];
	n[4]=n[4]-b[4];
	n[5]=n[5]-b[5];
	n[6]=n[6]-b[6];
	let carry=prop(n);
	n[0]-=(374)&(carry as SPINT);
	n[6]+=(0x40000000000000 as SPINT)&(carry as SPINT);
 	prop(n);
	return;
}

//Fast modular subtraction - can be used if output is ONLY consumed by multiplication or squaring
#[allow(unused_variables)]
#[inline]
fn modsubf(b: &[SPINT;7],n: &mut [SPINT;7]) {
	n[0]=n[0]-b[0];
	n[1]=n[1]-b[1];
	n[2]=n[2]-b[2];
	n[3]=n[3]-b[3];
	n[4]=n[4]-b[4];
	n[5]=n[5]-b[5];
	n[6]=n[6]-b[6];
	n[0]+=0x17ffffffffffdcf;
	n[1]+=0x17ffffffffffffd;
	n[2]+=0x17ffffffffffffd;
	n[3]+=0x17ffffffffffffd;
	n[4]+=0x17ffffffffffffd;
	n[5]+=0x17ffffffffffffd;
	n[6]+=0x5ffffffffffffd;
	return;
}

//Modular negation
#[allow(unused_variables)]
#[inline]
fn modneg(n: &mut [SPINT;7]) {
	n[0]=(0 as SPINT)-n[0];
	n[1]=(0 as SPINT)-n[1];
	n[2]=(0 as SPINT)-n[2];
	n[3]=(0 as SPINT)-n[3];
	n[4]=(0 as SPINT)-n[4];
	n[5]=(0 as SPINT)-n[5];
	n[6]=(0 as SPINT)-n[6];
	let carry=prop(n);
	n[0]-=(374)&(carry as SPINT);
	n[6]+=(0x40000000000000 as SPINT)&(carry as SPINT);
 	prop(n);
	return;
}

// Modular multiplication, c=c*b mod 2p
#[allow(unused_variables)]
#[inline]
fn modmul(b: &[SPINT;7],c: &mut [SPINT;7]) {
	let mut t=0 as DPINT;
	let mut tt:DPINT;
	let mask=((1 as SPINT)<<55)-1;
	tt=(c[1] as DPINT)*(b[6] as DPINT); tt+=(c[2] as DPINT)*(b[5] as DPINT); tt+=(c[3] as DPINT)*(b[4] as DPINT); tt+=(c[4] as DPINT)*(b[3] as DPINT); tt+=(c[5] as DPINT)*(b[2] as DPINT); tt+=(c[6] as DPINT)*(b[1] as DPINT); tt*=0x2ec; t+=tt; t+=(c[0] as DPINT)*(b[0] as DPINT); let v0=(t as SPINT) & mask; t=t>>55;
	tt=(c[2] as DPINT)*(b[6] as DPINT); tt+=(c[3] as DPINT)*(b[5] as DPINT); tt+=(c[4] as DPINT)*(b[4] as DPINT); tt+=(c[5] as DPINT)*(b[3] as DPINT); tt+=(c[6] as DPINT)*(b[2] as DPINT); tt*=0x2ec; t+=tt; t+=(c[0] as DPINT)*(b[1] as DPINT); t+=(c[1] as DPINT)*(b[0] as DPINT); let v1=(t as SPINT) & mask; t=t>>55;
	tt=(c[3] as DPINT)*(b[6] as DPINT); tt+=(c[4] as DPINT)*(b[5] as DPINT); tt+=(c[5] as DPINT)*(b[4] as DPINT); tt+=(c[6] as DPINT)*(b[3] as DPINT); tt*=0x2ec; t+=tt; t+=(c[0] as DPINT)*(b[2] as DPINT); t+=(c[1] as DPINT)*(b[1] as DPINT); t+=(c[2] as DPINT)*(b[0] as DPINT); let v2=(t as SPINT) & mask; t=t>>55;
	tt=(c[4] as DPINT)*(b[6] as DPINT); tt+=(c[5] as DPINT)*(b[5] as DPINT); tt+=(c[6] as DPINT)*(b[4] as DPINT); tt*=0x2ec; t+=tt; t+=(c[0] as DPINT)*(b[3] as DPINT); t+=(c[1] as DPINT)*(b[2] as DPINT); t+=(c[2] as DPINT)*(b[1] as DPINT); t+=(c[3] as DPINT)*(b[0] as DPINT); let v3=(t as SPINT) & mask; t=t>>55;
	tt=(c[5] as DPINT)*(b[6] as DPINT); tt+=(c[6] as DPINT)*(b[5] as DPINT); tt*=0x2ec; t+=tt; t+=(c[0] as DPINT)*(b[4] as DPINT); t+=(c[1] as DPINT)*(b[3] as DPINT); t+=(c[2] as DPINT)*(b[2] as DPINT); t+=(c[3] as DPINT)*(b[1] as DPINT); t+=(c[4] as DPINT)*(b[0] as DPINT); let v4=(t as SPINT) & mask; t=t>>55;
	tt=(c[6] as DPINT)*(b[6] as DPINT); tt*=0x2ec; t+=tt; t+=(c[0] as DPINT)*(b[5] as DPINT); t+=(c[1] as DPINT)*(b[4] as DPINT); t+=(c[2] as DPINT)*(b[3] as DPINT); t+=(c[3] as DPINT)*(b[2] as DPINT); t+=(c[4] as DPINT)*(b[1] as DPINT); t+=(c[5] as DPINT)*(b[0] as DPINT); let v5=(t as SPINT) & mask; t=t>>55;
	t+=(c[0] as DPINT)*(b[6] as DPINT); t+=(c[1] as DPINT)*(b[5] as DPINT); t+=(c[2] as DPINT)*(b[4] as DPINT); t+=(c[3] as DPINT)*(b[3] as DPINT); t+=(c[4] as DPINT)*(b[2] as DPINT); t+=(c[5] as DPINT)*(b[1] as DPINT); t+=(c[6] as DPINT)*(b[0] as DPINT); let v6=(t as SPINT) & mask; t=t>>55;
// second reduction pass
	let mut nv=v6;
	let mut ut=t as DPINT;
	ut=(ut<<2)+((nv>>53) as DPINT); nv&=0x1fffffffffffff;
	ut*=187;
	let s=v0+((ut as SPINT)&mask);
	c[0]=(s&mask) as SPINT;
	let carry=(s>>55)+((ut>>55) as SPINT);
	c[1]=v1+carry;
	c[2]=v2;
	c[3]=v3;
	c[4]=v4;
	c[5]=v5;
	c[6]=nv;
	return;
}

// Modular squaring, c=c*c mod 2p
#[allow(unused_variables)]
#[inline]
fn modsqr(c: &mut [SPINT;7]) {
	let mut t=0 as DPINT;
	let mut tt:DPINT;
	let mut t2:DPINT;
	let mask=((1 as SPINT)<<55)-1;
	tt=(c[1] as DPINT)*(c[6] as DPINT); tt+=(c[2] as DPINT)*(c[5] as DPINT); tt+=(c[3] as DPINT)*(c[4] as DPINT); tt*=2; tt*=0x2ec; t+=tt; t2=(c[0] as DPINT)*(c[0] as DPINT); t+=t2; let v0=(t as SPINT) & mask; t=t>>55;
	tt=(c[2] as DPINT)*(c[6] as DPINT); tt+=(c[3] as DPINT)*(c[5] as DPINT); tt*=2; tt+=(c[4] as DPINT)*(c[4] as DPINT); tt*=0x2ec; t+=tt; t2=(c[0] as DPINT)*(c[1] as DPINT); t2*=2; t+=t2; let v1=(t as SPINT) & mask; t=t>>55;
	tt=(c[3] as DPINT)*(c[6] as DPINT); tt+=(c[4] as DPINT)*(c[5] as DPINT); tt*=2; tt*=0x2ec; t+=tt; t2=(c[0] as DPINT)*(c[2] as DPINT); t2*=2; t2+=(c[1] as DPINT)*(c[1] as DPINT); t+=t2; let v2=(t as SPINT) & mask; t=t>>55;
	tt=(c[4] as DPINT)*(c[6] as DPINT); tt*=2; tt+=(c[5] as DPINT)*(c[5] as DPINT); tt*=0x2ec; t+=tt; t2=(c[0] as DPINT)*(c[3] as DPINT); t2+=(c[1] as DPINT)*(c[2] as DPINT); t2*=2; t+=t2; let v3=(t as SPINT) & mask; t=t>>55;
	tt=(c[5] as DPINT)*(c[6] as DPINT); tt*=2; tt*=0x2ec; t+=tt; t2=(c[0] as DPINT)*(c[4] as DPINT); t2+=(c[1] as DPINT)*(c[3] as DPINT); t2*=2; t2+=(c[2] as DPINT)*(c[2] as DPINT); t+=t2; let v4=(t as SPINT) & mask; t=t>>55;
	tt=(c[6] as DPINT)*(c[6] as DPINT); tt*=0x2ec; t+=tt; t2=(c[0] as DPINT)*(c[5] as DPINT); t2+=(c[1] as DPINT)*(c[4] as DPINT); t2+=(c[2] as DPINT)*(c[3] as DPINT); t2*=2; t+=t2; let v5=(t as SPINT) & mask; t=t>>55;
	t2=(c[0] as DPINT)*(c[6] as DPINT); t2+=(c[1] as DPINT)*(c[5] as DPINT); t2+=(c[2] as DPINT)*(c[4] as DPINT); t2*=2; t2+=(c[3] as DPINT)*(c[3] as DPINT); t+=t2; let v6=(t as SPINT) & mask; t=t>>55;
// second reduction pass
	let mut nv=v6;
	let mut ut=t as DPINT;
	ut=(ut<<2)+((nv>>53) as DPINT); nv&=0x1fffffffffffff;
	ut*=187;
	let s=v0+((ut as SPINT)&mask);
	c[0]=(s&mask) as SPINT;
	let carry=(s>>55)+((ut>>55) as SPINT);
	c[1]=v1+carry;
	c[2]=v2;
	c[3]=v3;
	c[4]=v4;
	c[5]=v5;
	c[6]=nv;
	return;
}

//copy
#[inline]
fn modcpy(a: &[SPINT;7],c: &mut [SPINT;7]) {
	for i in 0..7 {
		c[i]=a[i];
	}
	return;
}

//square n times
fn modnsqr(a:&mut [SPINT;7],n: isize) {
	for _i in 0..n {
		modsqr(a);
	}
}

//Calculate progenitor - use optimal addition chain
fn modpro(w: &[SPINT;7],r: &mut [SPINT;7]) {
	let mut x: [SPINT; 7] = [0; 7];
	let mut z: [SPINT; 7] = [0; 7];
	let mut t0: [SPINT; 7] = [0; 7];
	let mut t1: [SPINT; 7] = [0; 7];
	modcpy(w,&mut x);
	modcpy(&x,&mut z);
	modsqr(&mut z);
	modcpy(&x,&mut t0);
	modmul(&z,&mut t0);
	modcpy(&t0,&mut z);
	modnsqr(&mut z,2);
	modmul(&t0,&mut z);
	modnsqr(&mut z,2);
	modmul(&t0,&mut z);
	modsqr(&mut z);
	modmul(&x,&mut z);
	modcpy(&z,&mut t1);
	modnsqr(&mut t1,7);
	modmul(&z,&mut t1);
	modnsqr(&mut t1,7);
	modmul(&z,&mut t1);
	modnsqr(&mut t1,2);
	modmul(&t1,&mut t0);
	modcpy(&t0,&mut t1);
	modnsqr(&mut t1,23);
	modmul(&t1,&mut t0);
	modcpy(&t0,&mut t1);
	modnsqr(&mut t1,46);
	modmul(&t1,&mut t0);
	modcpy(&t0,&mut t1);
	modnsqr(&mut t1,92);
	modmul(&t1,&mut t0);
	modcpy(&t0,&mut t1);
	modnsqr(&mut t1,184);
	modmul(&t1,&mut t0);
	modnsqr(&mut t0,7);
	modmul(&t0,&mut z);
	modnsqr(&mut z,2);
	modmul(&x,&mut z);
	modnsqr(&mut z,3);
	modcpy(&z,r);
	return;
}

//calculate inverse, provide progenitor h if available
fn modinv(h: Option<&[SPINT;7]>,z: &mut[SPINT;7]) {
	let mut s: [SPINT; 7] = [0; 7];
	let mut t: [SPINT; 7] = [0; 7];
	if let Some(hint) = h {
		modcpy(&hint,&mut t);
	} else {
		modpro(&z,&mut t);
	}
	modcpy(&z,&mut s);
	for _i in 0..2-1 {
		modsqr(&mut s);
		modmul(&z,&mut s);
	}
	modnsqr(&mut t,3);
	modcpy(&t,z);
	modmul(&s,z);
	return;
}

//Convert n to n-residue form, n=nres(m) 
fn nres(_n: &mut [SPINT;7]) {
	return;
}

//Convert m back to normal form, m=redc(n) 
fn redc(m: &mut [SPINT;7]) {
	modfsb(m);
	return;
}

//is unity?
fn modis1(a: &[SPINT;7]) -> bool {
	let mut c: [SPINT; 7] = [0; 7];
	let mut d=0 as SSPINT;
	modcpy(a,&mut c);
	redc(&mut c);
	for i in 1..7 {
		d|=c[i] as SSPINT;
	}
	let c0=c[0] as SSPINT;
	return (1 & ((d-1)>>55) & (((c0^1)-1)>>55)) != 0;
}

//is zero?
fn modis0(a: &[SPINT;7]) -> bool {
	let mut c: [SPINT; 7] = [0; 7];
	let mut d=0 as SSPINT;
	modcpy(a,&mut c);
	redc(&mut c);
	for i in 0..7 {
		d|=c[i] as SSPINT;
	}
	return (1 & ((d-1)>>55)) != 0;
}

//is lexically less than?
fn modltn(a: &[SPINT;7],b: &[SPINT;7]) -> bool {
	let mut c: [SPINT; 7] = [0; 7];
	let mut d: [SPINT; 7] = [0; 7];
	modcpy(a,&mut c);
	redc(&mut c);
	modcpy(b,&mut d);
	redc(&mut d);
	for i in 0..7 {
		c[i]-=d[i];
	}
	return (prop(&mut c)&1)!=0;
}

//set to zero
fn modzer(a: &mut[SPINT;7]) {
	for i in 0..7 {
		a[i]=0;
	}
	return;
}

//set to one
fn modone(a: &mut[SPINT;7]) {
	a[0]=1;
	for i in 1..7 {
		a[i]=0;
	}
	nres(a);
	return;
}

//set to integer
fn modint(x: usize,a: &mut[SPINT;7]) {
	a[0]=x as SPINT;
	for i in 1..7 {
		a[i]=0;
	}
	nres(a);
	return;
}

//Test for quadratic residue 
fn modqr(h: Option<&[SPINT;7]>,x: &[SPINT;7]) -> bool {
	let mut r: [SPINT; 7] = [0; 7];
	if let Some(hint) = h {
		modcpy(&hint,&mut r);
	} else {
		modpro(&x,&mut r);
	}
	modsqr(&mut r);
	modmul(&x,&mut r);
	modnsqr(&mut r,1);
	return modis1(&r) || modis0(x);
}

//conditional move g to f if d=1
#[inline(never)]
fn modcmv(b: usize,g: &[SPINT;7],f: &mut [SPINT;7]) {
	static mut R:SPINT=0;
	let w:SPINT;
	unsafe {
		R+=0x3cc3c33c5aa5a55a;
		w=R;
}
	let bb = b as SPINT;
		let c0=(!bb)&(w+1);
		let c1=bb+w;
	for i in 0..7 {
		let s=g[i];
		let t=f[i];
		unsafe{core::ptr::write_volatile(&mut f[i],c0*t+c1*s);}
		f[i]-=w*(t+s);
	}
	return;
}

//conditional swap g and f if d=1
#[inline(never)]
fn modcsw(b: usize,g: &mut [SPINT;7],f: &mut [SPINT;7]) {
	let bb = b as SPINT;
	static mut R:SPINT=0;
	let w:SPINT;
	unsafe {
		R+=0x3cc3c33c5aa5a55a;
		w=R;
}
		let c0=(!bb)&(w+1);
		let c1=bb+w;
	for i in 0..7 {
		let s=g[i];
		let t=f[i];
		let v=w*(t+s);
		unsafe{core::ptr::write_volatile(&mut f[i],c0*t+c1*s);}
		f[i]-=v;
		unsafe{core::ptr::write_volatile(&mut g[i],c0*s+c1*t);}
		g[i]-=v;
	}
	return;
}

//Modular square root, provide progenitor h if available, NULL if not
fn modsqrt(h: Option<&[SPINT;7]>,x: &mut[SPINT;7]) {
	let mut t: [SPINT; 7] = [0; 7];
	let mut b: [SPINT; 7] = [0; 7];
	let mut v: [SPINT; 7] = [0; 7];
	let mut z: [SPINT; 7] = [0x3bd5336eddd6da,0x6001970e65c1a8,0x4b7792c29368c2,0x2212e130719c58,0x5c9a4224711299,0x61e9012f9fb602,0x9185f7e57fd1c];
	let mut y: [SPINT; 7] = [0; 7];
	let mut s: [SPINT; 7] = [0; 7];
	if let Some(hint) = h {
		modcpy(&hint,&mut y);
	} else {
		modpro(&x,&mut y);
	}
	modcpy(&x,&mut s);
	modmul(&y,&mut s);
	modcpy(&s,&mut t);
	modmul(&y,&mut t);
	nres(&mut z);
	for k in (2..=2).rev() {
		modcpy(&t,&mut b);
		modnsqr(&mut b,k-2);
		let d= 1 - (modis1(&b) as usize);
		modcpy(&z,&mut v);
		modmul(&s,&mut v);
		modcmv(d,&v,&mut s);
		modsqr(&mut z);
		modcpy(&z,&mut v);
		modmul(&t,&mut v);
		modcmv(d,&v,&mut t);
	}
	modcpy(&s,x);
	return;
}

//shift left by less than a word
fn modshl(n: isize,a: &mut [SPINT;7]) {
	a[7-1]=((a[7-1]<<n)) + (a[7-2]>>(55-n));
	for i in (1..7-1).rev() {
		a[i]=((a[i]<<n)&0x7fffffffffffff) + (a[i-1]>>(55-n));
	}
	a[0]=(a[0]<<n)&0x7fffffffffffff;
	return;
}

//shift right by less than a word. Return shifted out part
fn modshr(n: isize,a: &mut [SPINT;7]) -> isize {
	let r=a[0]&((1<<n)-1);
	for i in 0..7-1 {
		a[i]=(a[i]>>n) + ((a[i+1]<<(55-n))&0x7fffffffffffff);
	}
	a[7-1]=a[7-1]>>n;
	return r as isize;
}

//divide by 2. Shift right 1 bit (or add p and shift right one bit)
fn modhaf(n: &mut [SPINT;7]) {
	let mut t: [SPINT; 7] = [0; 7];
	prop(n);
	modcpy(n,&mut t);
	let lsb=modshr(1,&mut t) as usize;
	n[0]-=187 as SPINT;
	n[6]+=0x20000000000000 as SPINT;
	prop(n);
	modshr(1,n);
	modcmv(1-lsb,&t,n);
}

//export to byte array
fn modexp(a: &[SPINT;7],b: &mut [u8]) {
	let mut c: [SPINT; 7] = [0; 7];
	modcpy(a,&mut c);
	redc(&mut c);
	for i in (0..48).rev() {
		b[i]=(c[0]&0xff) as u8;
		modshr(8,&mut c);
	}
	return;
}

//import from byte array
fn modimp(b: &[u8], a: &mut [SPINT;7]) -> bool {
	for i in 0..7 {
		a[i]=0;
	}
	for i in 0..48 {
		modshl(8,a);
		a[0]+=b[i] as SPINT;
	}
	let res=modfsb(a);
	nres(a);
	return res==1;
}

//determine sign
fn modsign(a: &[SPINT;7]) -> usize {
	let mut c:[SPINT;7]=[0;7];
	modcpy(a,&mut c);
	redc(&mut c);
	return (c[0]%2) as usize;
}

//return true if equal
fn modcmp(a: &[SPINT;7],b: &[SPINT;7]) -> bool {
	let mut c:[SPINT;7]=[0;7];
	let mut d:[SPINT;7]=[0;7];
	let mut eq=1;
	modcpy(a,&mut c); redc(&mut c);
	modcpy(b,&mut d); redc(&mut d);
	for i in 0..7 {
		eq&=(((c[i]^d[i])-1)>>55)&1;
	}
	return eq==1;
}

const NLIMBS: usize = 7;
const RADIX: usize = 55;
const NBITS: usize = 383;
const NBYTES: usize = 48;
const PMOD8: usize = 5;

const MERSENNE: bool = true;
const MONTGOMERY: bool = false;



/*** Insert automatically generated definition for curve curve.rs here ***/


const COF:usize = 0;
const CONSTANT_A: isize = -3;
const CONSTANT_B: isize = 0;
const constant_b: [SPINT;7]=[0x63d981197a258b,0x6da7133cac3f1d,0x42a40bbad7a832,0x66900d402f4ee,0x28285635d87cfc,0xb3adb62cf971f,0xc688a91ba0ad5];
const constant_b3: [SPINT;7]=[0x2b8c834c6e715c,0x48f539b604bd59,0x47ec233086f898,0x133b027c08decb,0x787902a18976f4,0x21b092286ec55d,0x5399fb52e207f];
const CONSTANT_X: usize = 1;
const constant_x: [SPINT;7]=[0,0,0,0,0,0,0];
const constant_y: [SPINT;7]=[0,0,0,0,0,0,0];



/*** End of automatically generated code ***/


/*** Insert automatically generated point definition point.rs here ***/

// elliptic curve point in projective coordinates
const WORDLENGTH: usize = 64;
pub const FBYTES: usize = 48;
#[derive(Clone)]
pub struct ECP {
	x: [u64;7],
	y: [u64;7],
	z: [u64;7],
}

#[allow(non_snake_case)]
impl ECP {
	pub fn new() -> ECP {
		ECP {
			x: [0;7],
			y: [0;7],
			z: [0;7],
		}
	}
}


/*** End of automatically generated code ***/

fn teq(b: usize,c: usize) -> usize {
    let mut x=b^c;
    x-=1;
    return (x>>(usize::BITS-1))&1;
}

pub fn ecncpy(Q: &ECP,P: &mut ECP) {
    modcpy(&Q.x,&mut P.x);
    modcpy(&Q.y,&mut P.y);
    modcpy(&Q.z,&mut P.z);
}

pub fn ecnran(r: usize,P: &mut ECP) {
    if r>1 {
        modmli(r,&mut P.x);
        modmli(r,&mut P.y);
        modmli(r,&mut P.z);
    }
}

pub fn ecnneg(P: &mut ECP) {
    modneg(&mut P.y);
}

// add Q to P
// standard projective method from EFD - https://www.hyperelliptic.org/EFD/
pub fn ecnadd(Q: &ECP,P: &mut ECP) {
    let mut b:[SPINT;NLIMBS]=[0;NLIMBS];   
    let mut t0:[SPINT;NLIMBS]=[0;NLIMBS];     
    let mut t1:[SPINT;NLIMBS]=[0;NLIMBS];   
    let mut t2:[SPINT;NLIMBS]=[0;NLIMBS];   
    let mut t3:[SPINT;NLIMBS]=[0;NLIMBS];   
    let mut t4:[SPINT;NLIMBS]=[0;NLIMBS];   

    modcpy(&P.x,&mut t0); modmul(&Q.x,&mut t0);
    modcpy(&P.y,&mut t1); modmul(&Q.y,&mut t1);
    modcpy(&P.z,&mut t2); modmul(&Q.z,&mut t2);
    
    modcpy(&P.x,&mut t3); modaddf(&P.y,&mut t3);
    modcpy(&Q.x,&mut t4); modaddf(&Q.y,&mut t4);
    modmul(&t4,&mut t3);

    modcpy(&t0,&mut t4); modadd(&t1,&mut t4);
    modsubf(&mut t4,&mut t3);
    modcpy(&P.y,&mut t4); modaddf(&P.z,&mut t4);

    modcpy(&Q.y,&mut b); modaddf(&Q.z,&mut b);
    modmul(&b,&mut t4);
    modcpy(&t1,&mut b); modadd(&t2,&mut b);
    
    modsubf(&b, &mut t4);
    modaddf(&P.z,&mut P.x);
    modcpy(&Q.z,&mut P.y); modaddf(&Q.x,&mut P.y);

    modmul(&P.y,&mut P.x);
    modcpy(&t0,&mut P.y); modadd(&t2,&mut P.y);
    modsub(&P.x,&mut P.y); modneg(&mut P.y);// P.y is negative!

    if CONSTANT_A==0 {
        modcpy(&t0,&mut P.x); modadd(&t0,&mut P.x);
        modaddf(&P.x,&mut t0);
        if CONSTANT_B>0 {
            modmli(3*CONSTANT_B as usize,&mut t2);
            modmli(3*CONSTANT_B as usize,&mut P.y);
        }
        if CONSTANT_B<0 {
            modmli((-3*CONSTANT_B) as usize,&mut t2); modneg(&mut t2);
            modmli((-3*CONSTANT_B) as usize,&mut P.y); modneg(&mut P.y);
        }
        if CONSTANT_B==0 {
            modcpy(&constant_b3,&mut b);
            modmul(&b, &mut t2);
            modmul(&b,&mut P.y); 
        }
        modcpy(&t1,&mut P.z); modaddf(&t2,&mut P.z);
        modsubf(&t2,&mut t1);

        modcpy(&P.y,&mut P.x); modmul(&t4,&mut P.x);
        modcpy(&t3,&mut t2); modmul(&t1,&mut t2);
        modsub(&t2,&mut P.x); modneg(&mut P.x);
        modmul(&t0,&mut P.y);
        modmul(&P.z,&mut t1);
        modadd(&t1,&mut P.y);
        modmul(&t3,&mut t0);
        modmul(&t4,&mut P.z);
        modadd(&t0,&mut P.z);
    } else {
        if CONSTANT_B>0 {
            modcpy(&t2,&mut P.z); modmli(CONSTANT_B as usize,&mut P.z);
            modcpy(&P.y,&mut P.x); modsub(&P.z,&mut P.x);
            modmli(CONSTANT_B as usize,&mut P.y);
        }
        if CONSTANT_B<0 {
            modcpy(&t2,&mut P.z); modmli((-CONSTANT_B) as usize,&mut P.z);
            modcpy(&P.y,&mut P.x); modadd(&P.z,&mut P.x);
            modmli((-CONSTANT_B) as usize,&mut P.y); modneg(&mut P.y);
        }
        if CONSTANT_B==0 {
            modcpy(&constant_b,&mut b);
            modcpy(&b,&mut P.z); modmul(&t2,&mut P.z);
            modcpy(&P.y,&mut P.x); modsub(&P.z,&mut P.x);
            modmul(&b,&mut P.y);
        }
        modcpy(&P.x,&mut P.z); modadd(&P.x,&mut P.z);

        modadd(&P.z,&mut P.x);
        modcpy(&t1,&mut P.z); modsubf(&P.x,&mut P.z);
        modaddf(&t1,&mut P.x);

        modcpy(&t2,&mut t1);  modadd(&t2,&mut t1);
        modadd(&t1,&mut t2);

        modsub(&t2,&mut P.y);
        modsub(&t0,&mut P.y);
        modcpy(&P.y,&mut t1); modadd(&P.y,&mut t1); 

        modaddf(&t1,&mut P.y);
        modcpy(&t0,&mut t1); modadd(&t0,&mut t1);
        modadd(&t1,&mut t0);

        modsubf(&t2,&mut t0);
        modcpy(&t4,&mut t1); modmul(&P.y,&mut t1);
        modcpy(&t0,&mut t2); modmul(&P.y,&mut t2);

        modcpy(&P.x,&mut P.y); modmul(&P.z,&mut P.y);
        modadd(&t2,&mut P.y);
        modmul(&t3,&mut P.x);

        modsub(&t1,&mut P.x);
        modmul(&t4,&mut P.z);
        modcpy(&t3,&mut t1); modmul(&t0,&mut t1);

        modadd(&t1,&mut P.z);
    }
}

pub fn ecnsub(Q: &ECP,P: &mut ECP) {
    let mut W = ECP::new();  
    ecncpy(Q,&mut W); ecnneg(&mut W);
    ecnadd(&W,P);
}

// double P
// standard projective method from EFD - https://www.hyperelliptic.org/EFD/
pub fn ecndbl(P: &mut ECP) {
    let mut b:[SPINT;NLIMBS]=[0;NLIMBS];   
    let mut t0:[SPINT;NLIMBS]=[0;NLIMBS];     
    let mut t1:[SPINT;NLIMBS]=[0;NLIMBS];   
    let mut t2:[SPINT;NLIMBS]=[0;NLIMBS];   
    let mut t3:[SPINT;NLIMBS]=[0;NLIMBS];   
    let mut t4:[SPINT;NLIMBS]=[0;NLIMBS]; 

    if CONSTANT_A==0 {
        modcpy(&P.y,&mut t0); modsqr(&mut t0);
        modcpy(&t0,&mut t3); modadd(&t0,&mut t3);
        modcpy(&t3,&mut t1); modadd(&t3,&mut t1);
        modcpy(&t1,&mut t3); modaddf(&t1,&mut t3);
        modcpy(&P.x,&mut t4); modmul(&P.y,&mut t4);
        modcpy(&P.y,&mut t1); modmul(&P.z,&mut t1);
        modcpy(&P.z,&mut t2); modsqr(&mut t2);
        if CONSTANT_B>0 {
            modmli(3*CONSTANT_B as usize,&mut t2);
        }
        if CONSTANT_B<0 {
            modmli((-3*CONSTANT_B) as usize,&mut t2); modneg(&mut t2);
        }
        if CONSTANT_B==0 {
            modcpy(&constant_b3,&mut b);
            modmul(&b,&mut t2);
        }
        modcpy(&t2,&mut P.x); modmul(&t3,&mut P.x);
        modcpy(&t0,&mut P.y); modaddf(&t2,&mut P.y);
        modcpy(&t3,&mut P.z); modmul(&t1,&mut P.z);

        modcpy(&t2,&mut t1); modadd(&t2,&mut t1);
        modadd(&t1,&mut t2);
        modsubf(&t2,&mut t0);
        modmul(&t0,&mut P.y);
        modadd(&P.x,&mut P.y);
        modcpy(&t0,&mut P.x); modmul(&t4,&mut P.x);
        modcpy(&P.x,&mut t0); modadd(&t0,&mut P.x);
    } else {
        modcpy(&P.x,&mut t0); modsqr(&mut t0);
        modcpy(&P.y,&mut t1); modsqr(&mut t1);
        modcpy(&P.z,&mut t2); modsqr(&mut t2);

        modcpy(&P.x,&mut t3); modmul(&P.y,&mut t3);
        modcpy(&P.y,&mut t4); modmul(&P.z,&mut t4);
        modcpy(&t3,&mut b); modaddf(&b,&mut t3);
        modmul(&P.x,&mut P.z);
        modcpy(&P.z,&mut b); modadd(&b,&mut P.z);
        if CONSTANT_B>0 {
            modcpy(&t2,&mut P.y); modmli(CONSTANT_B as usize,&mut P.y);
            modsub(&P.z,&mut P.y);
            modmli(CONSTANT_B as usize,&mut P.z);
        }
        if CONSTANT_B<0 {
            modcpy(&t2,&mut P.y); modmli((-CONSTANT_B) as usize,&mut P.y);  modneg(&mut P.y);
            modsub(&P.z,&mut P.y);
            modmli((-CONSTANT_B) as usize,&mut P.z); modneg(&mut P.z);
        }
        if CONSTANT_B==0 {
            modcpy(&constant_b,&mut b);
            modcpy(&t2,&mut P.y); modmul(&b,&mut P.y);
            modsub(&P.z,&mut P.y);
            modmul(&b,&mut P.z);
        }
        modcpy(&P.y,&mut P.x); modadd(&P.y,&mut P.x);
        modadd(&P.x,&mut P.y);
        modcpy(&t1,&mut P.x); modsubf(&P.y,&mut P.x);

        modaddf(&t1,&mut P.y);
        modmul(&P.x,&mut P.y);
        modmul(&t3,&mut P.x);

        modcpy(&t2,&mut t3); modadd(&t2,&mut t3);
        modadd(&t3,&mut t2);

        modsub(&t2,&mut P.z);
        modsub(&t0,&mut P.z);
        modcpy(&P.z,&mut t3); modadd(&P.z,&mut t3);

        modaddf(&t3,&mut P.z);
        modcpy(&t0,&mut t3); modadd(&t0,&mut t3);
        modadd(&t3,&mut t0);

        modsubf(&t2,&mut t0);
        modmul(&P.z,&mut t0);
        modadd(&t0,&mut P.y);

        modcpy(&t4,&mut b); modaddf(&b,&mut t4);
        modmul(&t4,&mut P.z);

        modsub(&P.z,&mut P.x);
        modcpy(&t4,&mut P.z); modmul(&t1,&mut P.z);
        modcpy(&P.z,&mut b); modadd(&b,&mut P.z);
        modcpy(&P.z,&mut b); modadd(&b,&mut P.z);
    }
}

// set to infinity
pub fn ecninf(P: &mut ECP) {
    modzer(&mut P.x);
    modone(&mut P.y);
    modzer(&mut P.z);
}

// test for infinity
pub fn ecnisinf(P: &ECP) -> bool {
    return modis0(&P.x) && modis0(&P.z);
}

// set to affine
pub fn ecnaffine(P: &mut ECP) {
    let mut i:[SPINT;NLIMBS]=[0;NLIMBS]; 
    if modis0(&P.z) {
        modzer(&mut P.x);
        modone(&mut P.y);        
    }
    modcpy(&P.z,&mut i); modinv(None,&mut i);
    modone(&mut P.z);
    modmul(&i,&mut P.x);
    modmul(&i,&mut P.y);
}

// move Q to P if d=1
fn ecncmv(d: usize,Q: &ECP,P: &mut ECP) {
    modcmv(d,&Q.x,&mut P.x);
    modcmv(d,&Q.y,&mut P.y);
    modcmv(d,&Q.z,&mut P.z);
}

// return true if equal, else false
pub fn ecncmp(Q: &ECP,P: &ECP) -> bool {
    let mut a:[SPINT;NLIMBS]=[0;NLIMBS];   
    let mut b:[SPINT;NLIMBS]=[0;NLIMBS];  
    modcpy(&P.x,&mut a); modmul(&Q.z,&mut a);
    modcpy(&Q.x,&mut b); modmul(&P.z,&mut b);
    if !modcmp(&a,&b) {
        return false;
    }
    modcpy(&P.y,&mut a); modmul(&Q.z,&mut a);
    modcpy(&Q.y,&mut b); modmul(&P.z,&mut b);
    if !modcmp(&a,&b) {
        return false;
    }
    return true;
}

// extract (x,y) from point, if y is NULL compress and just return x and sign of y
pub fn ecnget(P: &mut ECP,x: &mut [u8],y: Option<&mut [u8]>) -> usize {
    let mut sx:[SPINT;NLIMBS]=[0;NLIMBS];  
    let mut sy:[SPINT;NLIMBS]=[0;NLIMBS]; 
    ecnaffine(P);
    modcpy(&P.x,&mut sx);
    modexp(&sx,x);
    if let Some(ry) = y {
        modcpy(&P.y,&mut sy);
        modexp(&sy,ry);
        return 0;
    } else {
        return modsign(&P.y); 
    }
}

// weierstrass set point function
// sets P=O if point not on curve
// if y!=NULL tries to set (x,y)
// if y==NULL calculates y (decompresses x) and selects sign from s=0/1

fn setxy(s: usize,x: &[SPINT;NLIMBS],y: Option<&[SPINT;NLIMBS]>,P: &mut ECP) {
    let mut t:[SPINT;NLIMBS]=[0;NLIMBS];     
    let mut v:[SPINT;NLIMBS]=[0;NLIMBS];   
    let mut h:[SPINT;NLIMBS]=[0;NLIMBS];    
    modcpy(x,&mut P.x);
    modcpy(x,&mut v); modsqr(&mut v);
    modmul(x,&mut v); // x^3
    if CONSTANT_A==-3 {
        modsub(x,&mut v);
        modsub(x,&mut v);
        modsub(x,&mut v); // x^3-3x
    }  
    if CONSTANT_B>0 {
        modint(CONSTANT_B as usize,&mut t);
        modadd(&t,&mut v); // V=1+dx^2
    }
    if CONSTANT_B<0 {
        modint((-CONSTANT_B) as usize,&mut t);
        modsub(&t,&mut v);
    }
    if CONSTANT_B==0 {
        modadd(&constant_b,&mut v);
    }
    if let Some(ry)=y {
        modcpy(&ry,&mut t); modsqr(&mut t);
        if modcmp(&t,&v) {
            modcpy(&ry,&mut P.y);
            modone(&mut P.z);
        } else {
            ecninf(P);
        }
        return;
    }
    modpro(&v,&mut h);
    if !modqr(Some(&h),&v)
    { // point not on curve
        ecninf(P);
        return;
    }
    modcpy(&v,&mut P.y); modsqrt(Some(&h),&mut P.y);
    let d=(modsign(&P.y)-s)&1;
    modcpy(&P.y,&mut t); modneg(&mut t);
    modcmv(d,&t,&mut P.y);
    modone(&mut P.z);
}

// multiply point by small curve cofactor (here assumed to be 4 or 8)
pub fn ecncof(_P: &mut ECP) {
}

// Is (x,y) of the right order? Must be checked by calling program!
// api visible version, x and y are big endian byte arrays
pub fn ecnset(s: usize,x: &[u8],y: Option<&[u8]>,P: &mut ECP) {
    let mut sx:[SPINT;NLIMBS]=[0;NLIMBS];     
    let mut sy:[SPINT;NLIMBS]=[0;NLIMBS];   
    modimp(&x,&mut sx);
    if let Some(ry)=y {
        modimp(&ry,&mut sy);
        setxy(s,&sx,Some(&sy),P);
        return;
    }        
    setxy(s,&sx,None,P);    
}

// set generator
pub fn ecngen(P: &mut ECP) {
    if CONSTANT_X!=0 {
        let mut sx:[SPINT;NLIMBS]=[0;NLIMBS];  
        modint(CONSTANT_X,&mut sx);
        setxy(0,&sx,None,P);
    } 
    if CONSTANT_X==0 {
        setxy(0,&constant_x,Some(&constant_y),P);
    }
}

// select point from precomputed array in constant time
fn select(b:isize,W: &[ECP],P: &mut ECP) {
    let mut MP=ECP::new();
    let m=b>>(isize::BITS-1);
    let babs=((b^m)-m) as usize;

    ecncmv(teq(babs,0),&W[0],P);
    ecncmv(teq(babs,1),&W[1],P);
    ecncmv(teq(babs,2),&W[2],P);
    ecncmv(teq(babs,3),&W[3],P);
    ecncmv(teq(babs,4),&W[4],P);
    ecncmv(teq(babs,5),&W[5],P);
    ecncmv(teq(babs,6),&W[6],P);
    ecncmv(teq(babs,7),&W[7],P);
    ecncmv(teq(babs,8),&W[8],P);
    
    ecncpy(P,&mut MP);
    ecnneg(&mut MP);
    ecncmv((m&1) as usize,&MP,P);
}

// convert to double naf form
fn dnaf(e: &[u8],f: &[u8],w: &mut [i8]) {
    let mut ce:u8=0;
    let mut cf:u8=0;
    for i in 0..NBYTES {
        let mut m=e[NBYTES-i-1];
        let mut n=m;
        let mut t=3*(n as usize)+(ce as usize);
        ce=(t>>8) as u8;
        n=(t&0xff) as u8;
        let mut p=f[NBYTES-i-1];
        let mut q=p;
        t=3*(q as usize)+(cf as usize);
        cf=(t>>8) as u8;
        q=(t&0xff) as u8;
        for j in 0..8 {
            w[8*i+j]=((n&1)-(m&1)+3*((q&1)-(p&1))) as i8;
            n>>=1; m>>=1; p>>=1; q>>=1;
        }
    }
    for j in 0..8 {
        w[8*NBYTES+j]=((ce&1)+3*(cf&1)) as i8;
        ce>>=1; cf>>=1;
    }
}

// point multiplication - constant time
pub fn ecnmul(e: &[u8],P: &mut ECP) {
    let mut Q=ECP::new();
    let mut W: [ECP; 9] = [
        ECP::new(),
        ECP::new(),
        ECP::new(),
        ECP::new(),
        ECP::new(),
        ECP::new(),
        ECP::new(),
        ECP::new(),
        ECP::new(),
    ];  
    let mut w: [i8; 2*NBYTES+1] = [0; 2*NBYTES+1];

    ecninf(&mut W[0]);                      // O
    ecncpy(P,&mut W[1]);                    // P
    ecncpy(P,&mut W[2]); ecndbl(&mut W[2]);         // 2P
    ecncpy(&W[2],&mut Q); ecncpy(&Q,&mut W[3]); ecnadd(P,&mut W[3]);  // 3P
    ecncpy(&Q,&mut W[4]); ecndbl(&mut W[4]); // 4P
    ecncpy(&W[4],&mut Q); ecncpy(&Q,&mut W[5]); ecnadd(P,&mut W[5]); // 5P
    ecncpy(&Q,&mut W[8]); ecndbl(&mut W[8]); // 8P
    ecncpy(&W[3],&mut Q); ecndbl(&mut Q); ecncpy(&Q,&mut W[6]); // 6P
    ecncpy(&Q,&mut W[7]); ecnadd(P,&mut W[7]); // 7P

    let mut j=0;
    for i in 0..NBYTES {
        let c=e[NBYTES-i-1] as i8;
        w[j]=c&0x0f;
        w[j+1]=(c>>4)&0xf;
        j+=2;
    }
    w[2*NBYTES]=0;
    for j in 0..2*NBYTES {
        let t=7-w[j];
        let m=(t>>4)&1;
        w[j]-=m<<4;
        w[j+1]+=m;
    }
    select(w[2*NBYTES] as isize,&W,P);
    for i in (0..2*NBYTES).rev() {
        select(w[i] as isize,&W,&mut Q);
        ecndbl(P);
        ecndbl(P);
        ecndbl(P);
        ecndbl(P);
        ecnadd(&Q,P);
    }
}

// double point multiplication R=eP+fQ
// not constant time
pub fn ecnmul2(e: &[u8],P: &ECP,f: &[u8],Q: &ECP) -> ECP {
    let mut R=ECP::new();
    let mut W: [ECP; 5] = [
        ECP::new(),
        ECP::new(),
        ECP::new(),
        ECP::new(),
        ECP::new(),
    ]; 
    let mut w: [i8; 8*NBYTES+8] = [0; 8*NBYTES+8]; 
    ecninf(&mut W[0]);      // O
    ecncpy(P,&mut W[1]);    // P
    ecncpy(Q,&mut W[3]);    // Q
    ecncpy(Q,&mut W[2]); ecnsub(P,&mut W[2]);    // Q-P
    ecncpy(Q,&mut W[4]); ecnadd(P,&mut W[4]);    // Q+P

    dnaf(&e,&f,&mut w);
    let mut i=8*NBYTES+7;
    while w[i]==0 {  // ignore leading zeros
        i-=1;
    }
    ecninf(&mut R);
    while i>=1 {
        ecndbl(&mut R);
        let j=w[i];
        if j>0 {
            ecnadd(&W[j as usize],&mut R);
        }
        if j<0 {
            ecnsub(&W[(-j) as usize],&mut R);
        }
        i-=1;
    }
    return R;
}


