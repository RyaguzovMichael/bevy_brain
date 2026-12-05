//! Activation helpers for use inside `BrainOutput::apply`.
//!
//! The last layer of `NeuroBrain` is always linear, so activations
//! are applied manually by the user to the raw output values.

#[inline]
pub fn sigmoid(x: f32) -> f32 {
    1.0 / (1.0 + (-x).exp())
}

#[inline]
pub fn tanh(x: f32) -> f32 {
    x.tanh()
}

#[inline]
pub fn relu(x: f32) -> f32 {
    x.max(0.0)
}

#[inline]
pub fn leaky_relu(x: f32) -> f32 {
    if x > 0.0 { x } else { 0.01 * x }
}

/// Turns a vector of logits into a probability distribution (sums to 1).
///
/// Convenient for output slices: `let buttons: &[f32; 4] = output[2..].try_into().unwrap();`
/// then `softmax(buttons)` — all on the stack.
pub fn softmax<const N: usize>(xs: &[f32; N]) -> [f32; N] {
    let max = xs.iter().copied().fold(f32::NEG_INFINITY, f32::max);

    let mut exps = [0.0; N];
    let mut sum = 0.0;
    for (i, x) in xs.iter().enumerate() {
        let e = (x - max).exp();
        exps[i] = e;
        sum += e;
    }
    for e in exps.iter_mut() {
        *e /= sum;
    }
    exps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sigmoid_zero_is_half() {
        assert_eq!(0.5, sigmoid(0.0));
    }

    #[test]
    fn relu_clips_negatives() {
        assert_eq!(0.0, relu(-1.0));
        assert_eq!(2.0, relu(2.0));
    }

    #[test]
    fn softmax_sums_to_one() {
        let probs = softmax(&[2.0, 1.0, 0.1]);
        let sum: f32 = probs.iter().sum();
        assert!((sum - 1.0).abs() < 1e-6);
    }

    #[test]
    fn softmax_largest_logit_wins() {
        let probs = softmax(&[2.0, 1.0, 0.1]);
        assert!(probs[0] > probs[1]);
        assert!(probs[1] > probs[2]);
    }

    #[test]
    fn softmax_huge_logits_are_finite() {
        let probs = softmax(&[1000.0, 1000.0, 1000.0]);
        for p in probs {
            assert!(p.is_finite());
        }
        assert!((probs.iter().sum::<f32>() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn softmax_is_shift_invariant() {
        let a = softmax(&[1.0, 2.0, 3.0]);
        let b = softmax(&[101.0, 102.0, 103.0]);
        for i in 0..3 {
            assert!((a[i] - b[i]).abs() < 1e-6);
        }
    }
}
