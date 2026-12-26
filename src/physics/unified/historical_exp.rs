//! C54 research-only deterministic FMA association of upstream Rust libm 0.2.15,
//! origin FreeBSD/Sun fdlibm. Full upstream MIT/attribution in
//! licenses/libm-0.2.15-LICENSE.txt; original Sun notice preserved below.
//! This is a bounded historical numerical cohort study, not universal replay.
/* origin: FreeBSD /usr/src/lib/msun/src/s_expm1.c */
/*
 * ====================================================
 * Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
 *
 * Developed at SunPro, a Sun Microsystems, Inc. business.
 * Permission to use, copy, modify, and distribute this
 * software is freely granted, provided that this notice
 * is preserved.
 * ====================================================
 */

use crate::portable_float::PortableFloat;

#[inline]
fn fm(a: f64, b: f64, c: f64) -> f64 {
    a.fused_add(b, c)
}

const O_THRESHOLD: f64 = f64::from_bits(0x40862e42fefa39ef); /* 0x40862E42, 0xFEFA39EF */
const LN2_HI: f64 = f64::from_bits(0x3fe62e42fee00000); /* 0x3fe62e42, 0xfee00000 */
const LN2_LO: f64 = f64::from_bits(0x3dea39ef35793c76); /* 0x3dea39ef, 0x35793c76 */
const INVLN2: f64 = f64::from_bits(0x3ff71547652b82fe); /* 0x3ff71547, 0x652b82fe */
/* Scaled Q's: Qn_here = 2**n * Qn_above, for R(2*z) where z = hxs = x*x/2: */
const Q1: f64 = f64::from_bits(0xbfa11111111110f4); /* BFA11111 111110F4 */
const Q2: f64 = f64::from_bits(0x3f5a01a019fe5585); /* 3F5A01A0 19FE5585 */
const Q3: f64 = f64::from_bits(0xbf14ce199eaadbb7); /* BF14CE19 9EAADBB7 */
const Q4: f64 = f64::from_bits(0x3ed0cfca86e65239); /* 3ED0CFCA 86E65239 */
const Q5: f64 = f64::from_bits(0xbe8afdb76e09c32d); /* BE8AFDB7 6E09C32D */

/// Exponential, base *e*, of x-1 (f64)
///
/// Calculates the exponential of `x` and subtract 1, that is, *e* raised
/// to the power `x` minus 1 (where *e* is the base of the natural
/// system of logarithms, approximately 2.71828).
/// The result is accurate even for small values of `x`,
/// where using `exp(x)-1` would lose many significant digits.
fn expm1_fused(mut x: f64) -> f64 {
    let hi: f64;
    let lo: f64;
    let k: i32;
    let c: f64;
    let mut t: f64;
    let mut y: f64;

    let mut ui = x.to_bits();
    let hx = ((ui >> 32) & 0x7fffffff) as u32;
    let sign = (ui >> 63) as i32;

    /* filter out huge and non-finite argument */
    if hx >= 0x4043687A {
        /* if |x|>=56*ln2 */
        if x.is_nan() {
            return x;
        }
        if sign != 0 {
            return -1.0;
        }
        if x > O_THRESHOLD {
            x *= f64::from_bits(0x7fe0000000000000);
            return x;
        }
    }

    /* argument reduction */
    if hx > 0x3fd62e42 {
        /* if  |x| > 0.5 ln2 */
        if hx < 0x3FF0A2B2 {
            /* and |x| < 1.5 ln2 */
            if sign == 0 {
                hi = x - LN2_HI;
                lo = LN2_LO;
                k = 1;
            } else {
                hi = x + LN2_HI;
                lo = -LN2_LO;
                k = -1;
            }
        } else {
            k = (INVLN2 * x + if sign != 0 { -0.5 } else { 0.5 }) as i32;
            t = k as f64;
            hi = x - t * LN2_HI; /* exact integer-scaled LN2_HI */
            lo = t * LN2_LO;
        }
        x = hi - lo;
        c = (hi - x) - lo;
    } else if hx < 0x3c900000 {
        /* |x| < 2**-54, return x */
        if hx < 0x00100000 {
            std::hint::black_box(x); // numerical value only; no fenv contract in bounded trial
        }
        return x;
    } else {
        c = 0.0;
        k = 0;
    }

    /* x is now in primary range */
    let hfx = 0.5 * x;
    let hxs = x * hfx;
    let h2 = hxs * hxs;
    let h4 = h2 * h2;
    let p1 = fm(hxs, Q1, 1.0);
    let p2 = fm(hxs, Q3, Q2);
    let p3 = fm(hxs, Q5, Q4);
    let r1 = fm(h4, p3, fm(h2, p2, p1));
    t = fm(-hfx, r1, 3.0);
    let mut e = hxs * ((r1 - t) / fm(-x, t, 6.0));
    if k == 0 {
        /* c is 0 */
        return x - fm(x, e, -hxs);
    }
    e = fm(x, e - c, -c);
    e -= hxs;
    /* exp(x) ~ 2^k (x_reduced - e + 1) */
    if k == -1 {
        return 0.5 * (x - e) - 0.5;
    }
    if k == 1 {
        if x < -0.25 {
            return -2.0 * (e - (x + 0.5));
        }
        return 2.0 * (x - e) + 1.0;
    }
    ui = ((0x3ff + k) as u64) << 52; /* 2^k */
    let twopk = f64::from_bits(ui);
    if !(0..=56).contains(&k) {
        /* suffice to return exp(x)-1 */
        y = x - e + 1.0;
        if k == 1024 {
            y = y * 2.0 * f64::from_bits(0x7fe0000000000000);
        } else {
            y *= twopk;
        }
        return y - 1.0;
    }
    ui = ((0x3ff - k) as u64) << 52; /* 2^-k */
    let uf = f64::from_bits(ui);
    if k < 20 {
        y = (x - e + (1.0 - uf)) * twopk;
    } else {
        y = (x - (e + uf) + 1.0) * twopk;
    }
    y
}

/// Isolated C54 H2 trial: canonical numerical recipe for recorded legacy
/// x86_64 glibc2.41 FMA history; <=1 observed ULP, not correctly-rounded proof.
/// NPN's original rounded voltage envelope remains in force. Division of
/// RN(bound * scale)/scale may reach one adjacent outward binary64 only.
/// Refuse anything further. No native fallback, no source/lock migration.
/// The linked research build is not a published/default arithmetic contract.
pub(super) fn legacy_expm1(x: f64) -> crate::Result<f64> {
    const LOWER: f64 = f64::from_bits(0xc069000000000001);
    const UPPER: f64 = f64::from_bits(0x4044000000000001);
    if !x.is_finite() || !(LOWER..=UPPER).contains(&x) {
        return Err(
            "P_BJT_DOMAIN portable legacy exponential outside original rounded voltage envelope"
                .into(),
        );
    }
    Ok(expm1_fused(x))
}
