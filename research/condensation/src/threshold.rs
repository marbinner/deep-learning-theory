//! Sweep the sample threshold with exactly the same packed bits on CPU and CUDA.
pub mod dense;
#[cfg(feature = "cuda")]
mod gpu;
use dlt_experiments::learnability::{bounds, draw, products, sample_count, scan, score, threshold};
const MULTIPLES: [f64; 8] = [0.25, 0.5, 0.75, 1., 1.25, 1.5, 2., 3.];

pub fn sweep(d: usize, begin: u64, end: u64) {
    assert!(begin <= end && end - begin < 4096);
    let features = products(d);
    let modes = features.len();
    println!("d,beta,multiple,n,nstar,modes,seed,target,target_sign,winner,coefficient,ties,strict,identified,gain,success,lower,upper");
    for beta in [0.25, 0.5, 0.75] {
        let center = threshold(modes, beta);
        for alpha in MULTIPLES {
            let n = sample_count(modes, beta, alpha);
            let (lo, hi) = bounds(modes, n, beta);
            let mut packed = Vec::new();
            let mut truth = Vec::new();
            for seed in begin..=end {
                let (words, key) = draw(d, &features, n, beta, seed);
                packed.extend(words);
                truth.push(key);
            }
            let stride = n.div_ceil(32) * (d + 1);
            #[cfg(feature = "cuda")]
            let peaks = gpu::scan(&features, d, n, &packed);
            #[cfg(not(feature = "cuda"))]
            let peaks: Vec<_> = packed.chunks_exact(stride).map(|v| scan(v, d, n, &features)).collect();
            assert_eq!(truth.len(), peaks.len());
            for (i, (key, peak)) in truth.iter().zip(peaks).enumerate() {
                let words = &packed[stride * i..stride * (i + 1)];
                #[cfg(feature = "cuda")]
                if i == 0 {
                    assert_eq!(peak, scan(words, d, n, &features));
                }
                let outcome = score(peak, words, d, n, &features, *key);
                println!(
                    "{d},{beta},{alpha},{n},{center},{modes},{},{},{},{},{},{},{},{},{},{},{lo},{hi}",
                    begin + i as u64,
                    key.index,
                    key.sign,
                    peak.index,
                    outcome.coefficient,
                    peak.ties,
                    outcome.strict as u8,
                    outcome.identified as u8,
                    outcome.gain,
                    (outcome.gain > 0.5) as u8
                );
            }
        }
    }
}
