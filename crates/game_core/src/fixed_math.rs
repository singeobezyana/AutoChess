use fixed::types::I32F32;

/// Deterministic fixed-point scalar used across all combat math.
pub type Fixed = I32F32;

pub const TICK_RATE_HZ: u32 = 20;
pub const TICK_DURATION_MS: u32 = 50;

#[inline]
pub fn fx_int(v: i32) -> Fixed {
    Fixed::from_num(v)
}

#[inline]
pub fn fx_pct(pct: i32) -> Fixed {
    Fixed::from_num(pct) / Fixed::from_num(100)
}

#[inline]
pub fn fx_ratio(num: i32, den: i32) -> Fixed {
    Fixed::from_num(num) / Fixed::from_num(den)
}

/// War3 nonlinear armor multiplier in deterministic fixed-point arithmetic:
/// - For A >= 0: 1 / (1 + 0.06 * A)
/// - For A <  0: 2 - 0.94^|A|
///
/// Using exact iterative fixed-point exponentiation for integer part + linear
/// interpolation for fractional part so results are bit-identical across OSes.
pub fn war3_armor_multiplier(armor: Fixed) -> Fixed {
    let zero = Fixed::ZERO;
    let one = Fixed::ONE;
    let two = fx_int(2);

    if armor >= zero {
        let coeff = fx_ratio(6, 100); // 0.06
        one / (one + coeff * armor)
    } else {
        let abs_a = (-armor).min(fx_int(60));
        let int_part = abs_a.floor().to_num::<i32>().max(0) as u32;
        let frac_part = abs_a - abs_a.floor();

        let base = fx_ratio(94, 100); // 0.94
        let mut pow_val = one;
        let mut factor = base;
        let mut exp = int_part;
        while exp > 0 {
            if exp & 1 == 1 {
                pow_val *= factor;
            }
            factor *= factor;
            exp >>= 1;
        }

        // Linear interpolation between 0.94^n and 0.94^(n+1) for fractional armor
        if frac_part > zero {
            let next_pow = pow_val * base;
            pow_val = pow_val + (next_pow - pow_val) * frac_part;
        }

        (two - pow_val).clamp(one, two)
    }
}

/// Convert a positive Fixed value to rounded i32 damage/heal (minimum 1 if > 0).
#[inline]
pub fn fx_to_positive_i32(v: Fixed) -> i32 {
    if v <= Fixed::ZERO {
        0
    } else {
        v.round().to_num::<i32>().max(1)
    }
}
