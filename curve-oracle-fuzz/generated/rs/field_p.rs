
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

