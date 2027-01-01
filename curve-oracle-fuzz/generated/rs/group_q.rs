
//Automatically generated modular arithmetic Rust code
//Command line : python monty_rust.py 64 0019701003098197239606139520050071806902539869635232723333972338253220733033033748376612768470393804324624333250107663
//Python Script by Mike Scott (Technology Innovation Institute, UAE, 2025)

type SPINT = u64;
type SSPINT = i64;
type DPINT = u128;
type SDPINT = i128;
//propagate carries
#[allow(unused_variables)]
#[inline]
fn prop(n: &mut [SPINT;7]) -> SPINT{
	let mask=((1 as SPINT)<<56)-1;
	let mut carry=(n[0] as SSPINT)>>56;
	n[0]&=mask;
	for i in 1..6 {
		carry += n[i] as SSPINT;
		n[i] = (carry as SPINT) & mask;
		carry>>=56;
	}
	n[6]+=carry as SPINT;
	return ((n[6] as SSPINT)>>63) as SPINT;
}

//Montgomery final subtract
#[allow(unused_variables)]
#[inline]
fn modfsb(n: &mut[SPINT;7]) -> SPINT {
	n[0]-=0x71b8078482190f as SPINT;
	n[1]-=0x13bf422c184108 as SPINT;
	n[2]-=0x9829cad5ad95c4 as SPINT;
	n[3]-=0xffffffffb63ee9 as SPINT;
	n[4]+=1;
	n[6]-=0x800000000000 as SPINT;
	let carry=prop(n);
	n[0]+=(0x71b8078482190f as SPINT)&(carry as SPINT);
	n[1]+=(0x13bf422c184108 as SPINT)&(carry as SPINT);
	n[2]+=(0x9829cad5ad95c4 as SPINT)&(carry as SPINT);
	n[3]+=(0xffffffffb63ee9 as SPINT)&(carry as SPINT);
	n[4]-=1&(carry as SPINT);
	n[6]+=(0x800000000000 as SPINT)&(carry as SPINT);
	prop(n);
	return carry&1;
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
	n[0]-=0xe3700f0904321e as SPINT;
	n[1]-=0x277e8458308210 as SPINT;
	n[2]-=0x1305395ab5b2b88 as SPINT;
	n[3]-=0x1ffffffff6c7dd2 as SPINT;
	n[4]+=2;
	n[6]-=0x1000000000000 as SPINT;
	let carry=prop(n);
	n[0]+=(0xe3700f0904321e as SPINT)&(carry as SPINT);
	n[1]+=(0x277e8458308210 as SPINT)&(carry as SPINT);
	n[2]+=(0x1305395ab5b2b88 as SPINT)&(carry as SPINT);
	n[3]+=(0x1ffffffff6c7dd2 as SPINT)&(carry as SPINT);
	n[4]-=2&(carry as SPINT);
	n[6]+=(0x1000000000000 as SPINT)&(carry as SPINT);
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
	n[0]+=(0xe3700f0904321e as SPINT)&(carry as SPINT);
	n[1]+=(0x277e8458308210 as SPINT)&(carry as SPINT);
	n[2]+=(0x1305395ab5b2b88 as SPINT)&(carry as SPINT);
	n[3]+=(0x1ffffffff6c7dd2 as SPINT)&(carry as SPINT);
	n[4]-=2&(carry as SPINT);
	n[6]+=(0x1000000000000 as SPINT)&(carry as SPINT);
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
	n[0]+=0x1e3700f0904321e;
	n[1]+=0x1277e845830820f;
	n[2]+=0x1305395ab5b2b87;
	n[3]+=0x1ffffffff6c7dd2;
	n[4]+=0x1fffffffffffffe;
	n[5]+=0x1fffffffffffffe;
	n[6]+=0xfffffffffffe;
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
	n[0]+=(0xe3700f0904321e as SPINT)&(carry as SPINT);
	n[1]+=(0x277e8458308210 as SPINT)&(carry as SPINT);
	n[2]+=(0x1305395ab5b2b88 as SPINT)&(carry as SPINT);
	n[3]+=(0x1ffffffff6c7dd2 as SPINT)&(carry as SPINT);
	n[4]-=2&(carry as SPINT);
	n[6]+=(0x1000000000000 as SPINT)&(carry as SPINT);
	prop(n);
	return;
}

// Modular multiplication by an integer, c=c*b mod 2p
#[allow(dead_code)]
#[inline]
fn modmli(b: usize,c: &mut [SPINT;7]) {
	let p0=0x71b8078482190f as SPINT;
	let p1=0x13bf422c184108 as SPINT;
	let p2=0x9829cad5ad95c4 as SPINT;
	let p3=0xffffffffb63ee9 as SPINT;
	let mask=((1 as SPINT)<<56)-1;
	let mut t=0 as DPINT;
	let r=0x100000000000000 as SPINT;
	t+=(c[0] as DPINT)*(b as DPINT); c[0]=(t as SPINT) & mask; t=t>>56;
	t+=(c[1] as DPINT)*(b as DPINT); c[1]=(t as SPINT) & mask; t=t>>56;
	t+=(c[2] as DPINT)*(b as DPINT); c[2]=(t as SPINT) & mask; t=t>>56;
	t+=(c[3] as DPINT)*(b as DPINT); c[3]=(t as SPINT) & mask; t=t>>56;
	t+=(c[4] as DPINT)*(b as DPINT); c[4]=(t as SPINT) & mask; t=t>>56;
	t+=(c[5] as DPINT)*(b as DPINT); c[5]=(t as SPINT) & mask; t=t>>56;
	t+=(c[6] as DPINT)*(b as DPINT); c[6]=t as SPINT;
	
//Barrett-Dhem reduction
	let h = (t>>39) as SPINT;
	let q=(((h as DPINT)*(r as DPINT))>>64) as SPINT;
	t=(q as DPINT)*(p0 as DPINT); c[0]-=(t as SPINT)&mask; c[1]-=(t>>56) as SPINT;
	t=(q as DPINT)*(p1 as DPINT); c[1]-=(t as SPINT)&mask; c[2]-=(t>>56) as SPINT;
	t=(q as DPINT)*(p2 as DPINT); c[2]-=(t as SPINT)&mask; c[3]-=(t>>56) as SPINT;
	t=(q as DPINT)*(p3 as DPINT); c[3]-=(t as SPINT)&mask; c[4]-=(t>>56) as SPINT;
	c[4]+=q;
	c[6]-=q<<47;
	prop(c);
	return;
}

// Overflow limit   = 340282366920938463463374607431768211456
// maximum possible = 47341764895978364965583575884878146
// Modular multiplication, c=c*b mod 2p
#[allow(unused_variables)]
#[inline]
fn modmul(b: &[SPINT;7],c: &mut [SPINT;7]) {
	let mut t = 0 as DPINT;
	let mut s:SPINT;
	let p0=0x71b8078482190f as SPINT;
	let p1=0x13bf422c184108 as SPINT;
	let p2=0x9829cad5ad95c4 as SPINT;
	let p3=0xffffffffb63ee9 as SPINT;
	let q=(1 as SPINT)<<56; // q is unsaturated radix 
	let mask=(q-1) as SPINT;
	let ndash=0xfb156f3a024a11 as SPINT;
	t+=(c[0] as DPINT)*(b[0] as DPINT); let v0=(((t as SPINT)*ndash)&mask) as SPINT; t+=(v0 as DPINT) * (p0 as DPINT); t>>=56;
	t+=(c[0] as DPINT)*(b[1] as DPINT); t+=(c[1] as DPINT)*(b[0] as DPINT); t+=(v0 as DPINT)*(p1 as DPINT);  let v1=(((t as SPINT)*ndash) & mask) as SPINT;  t+=(v1 as DPINT)*(p0 as DPINT);  t>>=56;
	t+=(c[0] as DPINT)*(b[2] as DPINT); t+=(c[1] as DPINT)*(b[1] as DPINT); t+=(c[2] as DPINT)*(b[0] as DPINT); t+=(v0 as DPINT)*(p2 as DPINT);  t+=(v1 as DPINT)*(p1 as DPINT);  let v2=(((t as SPINT)*ndash) & mask) as SPINT;  t+=(v2 as DPINT)*(p0 as DPINT);  t>>=56;
	t+=(c[0] as DPINT)*(b[3] as DPINT); t+=(c[1] as DPINT)*(b[2] as DPINT); t+=(c[2] as DPINT)*(b[1] as DPINT); t+=(c[3] as DPINT)*(b[0] as DPINT); t+=(v0 as DPINT)*(p3 as DPINT);  t+=(v1 as DPINT)*(p2 as DPINT);  t+=(v2 as DPINT)*(p1 as DPINT);  let v3=(((t as SPINT)*ndash) & mask) as SPINT;  t+=(v3 as DPINT)*(p0 as DPINT);  t>>=56;
	t+=(c[0] as DPINT)*(b[4] as DPINT); t+=(c[1] as DPINT)*(b[3] as DPINT); t+=(c[2] as DPINT)*(b[2] as DPINT); t+=(c[3] as DPINT)*(b[1] as DPINT); t+=(c[4] as DPINT)*(b[0] as DPINT); t+=(q-v0) as DPINT; t+=(v1 as DPINT)*(p3 as DPINT);  t+=(v2 as DPINT)*(p2 as DPINT);  t+=(v3 as DPINT)*(p1 as DPINT);  let v4=(((t as SPINT)*ndash) & mask) as SPINT;  t+=(v4 as DPINT)*(p0 as DPINT);  t>>=56;
	t+=(c[0] as DPINT)*(b[5] as DPINT); t+=(c[1] as DPINT)*(b[4] as DPINT); t+=(c[2] as DPINT)*(b[3] as DPINT); t+=(c[3] as DPINT)*(b[2] as DPINT); t+=(c[4] as DPINT)*(b[1] as DPINT); t+=(c[5] as DPINT)*(b[0] as DPINT); s=mask as SPINT; s-=v1;  t+=(v2 as DPINT)*(p3 as DPINT);  t+=(v3 as DPINT)*(p2 as DPINT);  t+=(v4 as DPINT)*(p1 as DPINT);  t+=s as DPINT; let v5=(((t as SPINT)*ndash) & mask) as SPINT;  t+=(v5 as DPINT)*(p0 as DPINT);  t>>=56;
	t+=(c[0] as DPINT)*(b[6] as DPINT); t+=(c[1] as DPINT)*(b[5] as DPINT); t+=(c[2] as DPINT)*(b[4] as DPINT); t+=(c[3] as DPINT)*(b[3] as DPINT); t+=(c[4] as DPINT)*(b[2] as DPINT); t+=(c[5] as DPINT)*(b[1] as DPINT); t+=(c[6] as DPINT)*(b[0] as DPINT); s=mask as SPINT; t+=(v0 as DPINT)<<47;  s-=v2;  t+=(v3 as DPINT)*(p3 as DPINT);  t+=(v4 as DPINT)*(p2 as DPINT);  t+=(v5 as DPINT)*(p1 as DPINT);  t+=s as DPINT; let v6=(((t as SPINT)*ndash) & mask) as SPINT;  t+=(v6 as DPINT)*(p0 as DPINT);  t>>=56;
	t+=(c[1] as DPINT)*(b[6] as DPINT); t+=(c[2] as DPINT)*(b[5] as DPINT); t+=(c[3] as DPINT)*(b[4] as DPINT); t+=(c[4] as DPINT)*(b[3] as DPINT); t+=(c[5] as DPINT)*(b[2] as DPINT); t+=(c[6] as DPINT)*(b[1] as DPINT); s=mask as SPINT; t+=(v1 as DPINT)<<47;  s-=v3;  t+=(v4 as DPINT)*(p3 as DPINT);  t+=(v5 as DPINT)*(p2 as DPINT);  t+=(v6 as DPINT)*(p1 as DPINT);  t+=s as DPINT; c[0]=((t as SPINT) & mask) as SPINT;  t>>=56;
	t+=(c[2] as DPINT)*(b[6] as DPINT); t+=(c[3] as DPINT)*(b[5] as DPINT); t+=(c[4] as DPINT)*(b[4] as DPINT); t+=(c[5] as DPINT)*(b[3] as DPINT); t+=(c[6] as DPINT)*(b[2] as DPINT); s=mask as SPINT; t+=(v2 as DPINT)<<47;  s-=v4;  t+=(v5 as DPINT)*(p3 as DPINT);  t+=(v6 as DPINT)*(p2 as DPINT);  t+=s as DPINT; c[1]=((t as SPINT) & mask) as SPINT;  t>>=56;
	t+=(c[3] as DPINT)*(b[6] as DPINT); t+=(c[4] as DPINT)*(b[5] as DPINT); t+=(c[5] as DPINT)*(b[4] as DPINT); t+=(c[6] as DPINT)*(b[3] as DPINT); s=mask as SPINT; t+=(v3 as DPINT)<<47;  s-=v5;  t+=(v6 as DPINT)*(p3 as DPINT);  t+=s as DPINT; c[2]=((t as SPINT) & mask) as SPINT;  t>>=56;
	t+=(c[4] as DPINT)*(b[6] as DPINT); t+=(c[5] as DPINT)*(b[5] as DPINT); t+=(c[6] as DPINT)*(b[4] as DPINT); s=mask as SPINT; t+=(v4 as DPINT)<<47;  s-=v6;  t+=s as DPINT; c[3]=((t as SPINT) & mask) as SPINT;  t>>=56;
	t+=(c[5] as DPINT)*(b[6] as DPINT); t+=(c[6] as DPINT)*(b[5] as DPINT); s=mask as SPINT; t+=(v5 as DPINT)<<47;  t+=s as DPINT; c[4]=((t as SPINT) & mask) as SPINT;  t>>=56;
	t+=(c[6] as DPINT)*(b[6] as DPINT); s=mask as SPINT; t+=(v6 as DPINT)<<47;  t+=s as DPINT; c[5]=((t as SPINT) & mask) as SPINT;  t>>=56;
	t-=1;	c[6] = t as SPINT;
	return;
}

// Modular squaring, c=a*a  mod 2p
#[allow(unused_variables)]
#[inline]
fn modsqr(c: &mut [SPINT;7]) {
	let mut t:DPINT;
	let mut tot:DPINT;
	let mut s:SPINT;
	let p0=0x71b8078482190f as SPINT;
	let p1=0x13bf422c184108 as SPINT;
	let p2=0x9829cad5ad95c4 as SPINT;
	let p3=0xffffffffb63ee9 as SPINT;
	let q=(1 as SPINT)<<56; // q is unsaturated radix 
	let mask=(q-1) as SPINT;
	let ndash=0xfb156f3a024a11 as SPINT;
	tot=(c[0] as DPINT)*(c[0] as DPINT); t=tot; let v0=(((t as SPINT)*ndash)& mask) as SPINT; t+=(v0 as DPINT) * (p0 as DPINT); t>>=56;
	tot=(c[0] as DPINT)*(c[1] as DPINT); tot*=2; t+=tot;  t+=(v0 as DPINT)*(p1 as DPINT);  let v1=(((t as SPINT)*ndash) & mask) as SPINT;  t+=(v1 as DPINT)*(p0 as DPINT);  t>>=56;
	tot=(c[0] as DPINT)*(c[2] as DPINT); tot*=2; tot+=(c[1] as DPINT)*(c[1] as DPINT); t+=tot;  t+=(v0 as DPINT)*(p2 as DPINT);  t+=(v1 as DPINT)*(p1 as DPINT);  let v2=(((t as SPINT)*ndash) & mask) as SPINT;  t+=(v2 as DPINT)*(p0 as DPINT);  t>>=56;
	tot=(c[0] as DPINT)*(c[3] as DPINT); tot+=(c[1] as DPINT)*(c[2] as DPINT); tot*=2; t+=tot;  t+=(v0 as DPINT)*(p3 as DPINT);  t+=(v1 as DPINT)*(p2 as DPINT);  t+=(v2 as DPINT)*(p1 as DPINT);  let v3=(((t as SPINT)*ndash) & mask) as SPINT;  t+=(v3 as DPINT)*(p0 as DPINT);  t>>=56;
	tot=(c[0] as DPINT)*(c[4] as DPINT); tot+=(c[1] as DPINT)*(c[3] as DPINT); tot*=2; tot+=(c[2] as DPINT)*(c[2] as DPINT); t+=tot;  t+=(q-v0) as DPINT; t+=(v1 as DPINT)*(p3 as DPINT);  t+=(v2 as DPINT)*(p2 as DPINT);  t+=(v3 as DPINT)*(p1 as DPINT);  let v4=(((t as SPINT)*ndash) & mask) as SPINT;  t+=(v4 as DPINT)*(p0 as DPINT);  t>>=56;
	tot=(c[0] as DPINT)*(c[5] as DPINT); tot+=(c[1] as DPINT)*(c[4] as DPINT); tot+=(c[2] as DPINT)*(c[3] as DPINT); tot*=2; t+=tot;  s=mask as SPINT; s-=v1;  t+=(v2 as DPINT)*(p3 as DPINT);  t+=(v3 as DPINT)*(p2 as DPINT);  t+=(v4 as DPINT)*(p1 as DPINT);  t+=s as DPINT; let v5=(((t as SPINT)*ndash) & mask) as SPINT;  t+=(v5 as DPINT)*(p0 as DPINT);  t>>=56;
	tot=(c[0] as DPINT)*(c[6] as DPINT); tot+=(c[1] as DPINT)*(c[5] as DPINT); tot+=(c[2] as DPINT)*(c[4] as DPINT); tot*=2; tot+=(c[3] as DPINT)*(c[3] as DPINT); t+=tot;  s=mask as SPINT; t+=(v0 as DPINT)<<47;  s-=v2;  t+=(v3 as DPINT)*(p3 as DPINT);  t+=(v4 as DPINT)*(p2 as DPINT);  t+=(v5 as DPINT)*(p1 as DPINT);  t+=s as DPINT; let v6=(((t as SPINT)*ndash) & mask) as SPINT;  t+=(v6 as DPINT)*(p0 as DPINT);  t>>=56;
	tot=(c[1] as DPINT)*(c[6] as DPINT); tot+=(c[2] as DPINT)*(c[5] as DPINT); tot+=(c[3] as DPINT)*(c[4] as DPINT); tot*=2; t+=tot;  s=mask as SPINT; t+=(v1 as DPINT)<<47;  s-=v3;  t+=(v4 as DPINT)*(p3 as DPINT);  t+=(v5 as DPINT)*(p2 as DPINT);  t+=(v6 as DPINT)*(p1 as DPINT);  t+=s as DPINT; c[0]=((t as SPINT) & mask) as SPINT;  t>>=56;
	tot=(c[2] as DPINT)*(c[6] as DPINT); tot+=(c[3] as DPINT)*(c[5] as DPINT); tot*=2; tot+=(c[4] as DPINT)*(c[4] as DPINT); t+=tot; s=mask as SPINT; t+=(v2 as DPINT)<<47;  s-=v4;  t+=(v5 as DPINT)*(p3 as DPINT);  t+=(v6 as DPINT)*(p2 as DPINT);  t+=s as DPINT; c[1]=((t as SPINT) & mask) as SPINT;  t>>=56;
	tot=(c[3] as DPINT)*(c[6] as DPINT); tot+=(c[4] as DPINT)*(c[5] as DPINT); tot*=2; t+=tot; s=mask as SPINT; t+=(v3 as DPINT)<<47;  s-=v5;  t+=(v6 as DPINT)*(p3 as DPINT);  t+=s as DPINT; c[2]=((t as SPINT) & mask) as SPINT;  t>>=56;
	tot=(c[4] as DPINT)*(c[6] as DPINT); tot*=2; tot+=(c[5] as DPINT)*(c[5] as DPINT); t+=tot; s=mask as SPINT; t+=(v4 as DPINT)<<47;  s-=v6;  t+=s as DPINT; c[3]=((t as SPINT) & mask) as SPINT;  t>>=56;
	tot=(c[5] as DPINT)*(c[6] as DPINT); tot*=2; t+=tot; s=mask as SPINT; t+=(v5 as DPINT)<<47;  t+=s as DPINT; c[4]=((t as SPINT) & mask) as SPINT;  t>>=56;
	tot=(c[6] as DPINT)*(c[6] as DPINT); t+=tot; s=mask as SPINT; t+=(v6 as DPINT)<<47;  t+=s as DPINT; c[5]=((t as SPINT) & mask) as SPINT;  t>>=56;
	t-=1;	c[6] = t as SPINT;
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

//Calculate progenitor
fn modpro(w: &[SPINT;7],r: &mut [SPINT;7]) {
	let mut x: [SPINT; 7] = [0; 7];
	let mut z: [SPINT; 7] = [0; 7];
	let mut t0: [SPINT; 7] = [0; 7];
	let mut t1: [SPINT; 7] = [0; 7];
	let mut t2: [SPINT; 7] = [0; 7];
	let mut t3: [SPINT; 7] = [0; 7];
	let mut t4: [SPINT; 7] = [0; 7];
	let mut t5: [SPINT; 7] = [0; 7];
	let mut t6: [SPINT; 7] = [0; 7];
	let mut t7: [SPINT; 7] = [0; 7];
	let mut t8: [SPINT; 7] = [0; 7];
	let mut t9: [SPINT; 7] = [0; 7];
	let mut t10: [SPINT; 7] = [0; 7];
	let mut t11: [SPINT; 7] = [0; 7];
	let mut t12: [SPINT; 7] = [0; 7];
	let mut t13: [SPINT; 7] = [0; 7];
	let mut t14: [SPINT; 7] = [0; 7];
	let mut t15: [SPINT; 7] = [0; 7];
	let mut t16: [SPINT; 7] = [0; 7];
	let mut t17: [SPINT; 7] = [0; 7];
	let mut t18: [SPINT; 7] = [0; 7];
	modcpy(w,&mut x);
	modcpy(&x,&mut t11);
	modsqr(&mut t11);
	modcpy(&x,&mut z);
	modmul(&t11,&mut z);
	modcpy(&x,&mut t3);
	modmul(&z,&mut t3);
	modcpy(&z,&mut t4);
	modmul(&t3,&mut t4);
	modcpy(&x,&mut t6);
	modmul(&t4,&mut t6);
	modcpy(&x,&mut t0);
	modmul(&t6,&mut t0);
	modcpy(&t11,&mut t5);
	modmul(&t0,&mut t5);
	modcpy(&t3,&mut t2);
	modmul(&t5,&mut t2);
	modcpy(&t11,&mut t8);
	modmul(&t2,&mut t8);
	modcpy(&t6,&mut t12);
	modmul(&t8,&mut t12);
	modcpy(&t11,&mut t10);
	modmul(&t12,&mut t10);
	modcpy(&t11,&mut t15);
	modmul(&t10,&mut t15);
	modcpy(&t11,&mut t16);
	modmul(&t15,&mut t16);
	modcpy(&t11,&mut t1);
	modmul(&t16,&mut t1);
	modcpy(&t6,&mut t7);
	modmul(&t16,&mut t7);
	modcpy(&t11,&mut t13);
	modmul(&t7,&mut t13);
	modcpy(&t11,&mut t9);
	modmul(&t13,&mut t9);
	modmul(&t9,&mut t11);
	modcpy(&t6,&mut t14);
	modmul(&t9,&mut t14);
	modmul(&t14,&mut t3);
	modmul(&t3,&mut t6);
	modcpy(&t6,&mut t17);
	modnsqr(&mut t17,6);
	modmul(&t6,&mut t17);
	modcpy(&t17,&mut t18);
	modnsqr(&mut t18,12);
	modmul(&t18,&mut t17);
	modcpy(&t17,&mut t18);
	modnsqr(&mut t18,24);
	modmul(&t18,&mut t17);
	modcpy(&t17,&mut t18);
	modnsqr(&mut t18,48);
	modmul(&t18,&mut t17);
	modcpy(&t17,&mut t18);
	modnsqr(&mut t18,96);
	modmul(&t18,&mut t17);
	modnsqr(&mut t17,6);
	modmul(&t10,&mut t17);
	modnsqr(&mut t17,8);
	modmul(&t17,&mut t16);
	modnsqr(&mut t16,6);
	modmul(&t16,&mut t15);
	modnsqr(&mut t15,8);
	modmul(&t15,&mut t14);
	modnsqr(&mut t14,11);
	modmul(&t14,&mut t13);
	modnsqr(&mut t13,5);
	modmul(&t13,&mut t12);
	modnsqr(&mut t12,7);
	modmul(&t11,&mut t12);
	modnsqr(&mut t12,7);
	modmul(&t12,&mut t11);
	modnsqr(&mut t11,6);
	modmul(&t11,&mut t10);
	modnsqr(&mut t10,8);
	modmul(&t10,&mut t9);
	modnsqr(&mut t9,5);
	modmul(&t9,&mut t8);
	modnsqr(&mut t8,11);
	modmul(&t8,&mut t7);
	modnsqr(&mut t7,7);
	modmul(&t7,&mut t6);
	modnsqr(&mut t6,7);
	modmul(&t1,&mut t6);
	modnsqr(&mut t6,7);
	modmul(&t6,&mut t5);
	modnsqr(&mut t5,7);
	modmul(&z,&mut t5);
	modnsqr(&mut t5,5);
	modmul(&x,&mut t5);
	modnsqr(&mut t5,11);
	modmul(&t1,&mut t5);
	modnsqr(&mut t5,7);
	modmul(&t5,&mut t4);
	modnsqr(&mut t4,9);
	modmul(&t4,&mut t3);
	modnsqr(&mut t3,12);
	modmul(&t3,&mut t2);
	modnsqr(&mut t2,8);
	modmul(&t0,&mut t2);
	modnsqr(&mut t2,11);
	modmul(&t2,&mut t1);
	modnsqr(&mut t1,4);
	modmul(&t1,&mut t0);
	modnsqr(&mut t0,6);
	modmul(&t0,&mut z);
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
	modnsqr(&mut t,2);
	modcpy(&t,z);
	modmul(&s,z);
	return;
}

//Convert n to n-residue form, n=nres(m) 
fn nres(n: &mut [SPINT;7]) {
	let c: [SPINT; 7] = [0x3be0d7e466552d,0x25d2515b750500,0xf291fdb49e3701,0x2df16f155ddd0c,0x5dde9379b27f1a,0x189605dd15be86,0x41a80ac544f0];
	modmul(&c,n);
	return;
}

//Convert m back to normal form, m=redc(n) 
fn redc(m: &mut [SPINT;7]) {
	let mut c:[SPINT;7]=[0;7];
	c[0]=1;
	modmul(&c,m);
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
	return (1 & ((d-1)>>56) & (((c0^1)-1)>>56)) != 0;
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
	return (1 & ((d-1)>>56)) != 0;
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
	return modis1(&r) || modis0(x) ;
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
	let mut y: [SPINT; 7] = [0; 7];
	let mut s: [SPINT; 7] = [0; 7];
	if let Some(hint) = h {
		modcpy(&hint,&mut y);
	} else {
		modpro(&x,&mut y);
	}
	modcpy(&x,&mut s);
	modmul(&y,&mut s);
	modcpy(&s,x);
	return;
}

//shift left by less than a word
fn modshl(n: isize,a: &mut [SPINT;7]) {
	a[7-1]=((a[7-1]<<n)) + (a[7-2]>>(56-n));
	for i in (1..7-1).rev() {
		a[i]=((a[i]<<n)&0xffffffffffffff) + (a[i-1]>>(56-n));
	}
	a[0]=(a[0]<<n)&0xffffffffffffff;
	return;
}

//shift right by less than a word. Return shifted out part
fn modshr(n: isize,a: &mut [SPINT;7]) -> isize {
	let r=a[0]&((1<<n)-1);
	for i in 0..7-1 {
		a[i]=(a[i]>>n) + ((a[i+1]<<(56-n))&0xffffffffffffff);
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
	n[0]+=0x71b8078482190f as SPINT;
	n[1]+=0x13bf422c184108 as SPINT;
	n[2]+=0x9829cad5ad95c4 as SPINT;
	n[3]+=0xffffffffb63ee9 as SPINT;
	n[4]-=1;
	n[6]+=0x800000000000 as SPINT;
	prop(n);
	modshr(1,n);
	modcmv(1-lsb,&t,n);
}

//set a= 2^r
fn mod2r(r:usize, a: &mut [SPINT;7]) {
	let n=r/56;
	let m=r%56;
	modzer(a);
	if r>=48*8 {
		return;
	}
	a[n]=1;
	a[n] <<= m;
	nres(a);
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
		eq&=(((c[i]^d[i])-1)>>56)&1;
	}
	return eq==1;
}

const NLIMBS: usize = 7;
const RADIX: usize = 56;
const NBITS: usize = 383;
const NBYTES: usize = 48;
const MERSENNE: bool = false;
const PMOD8: usize = 7;

const MONTGOMERY: bool = true;

