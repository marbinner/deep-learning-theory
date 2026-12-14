//! One growth-time integral per CUDA thread. Only the optional width sweep uses this path.
use cubecl::{cuda::CudaRuntime, prelude::*};
use dlt_experiments::neuron_growth::{Unit, integral, quadrature};

#[cube(launch)]
fn integrate(params: &Array<f64>, rule: &Array<f64>, result: &mut Array<f64>) {
    let i = ABSOLUTE_POS;
    if i < result.len() {
        let mut left = params[5 * i];
        let a = params[5 * i + 1];
        let b = params[5 * i + 2];
        let c = params[5 * i + 3];
        let end = params[5 * i + 4];
        let mut sum = 0.0f64;
        while left < end {
            #[unroll]
            for j in 0..8usize {
                let y = left * rule[2 * j];
                let u = y - a / y;
                sum += rule[2 * j + 1] / f64::sqrt((u * u + b) * (u * u + c));
            }
            left *= 1.5;
        }
        result[i] = sum * f64::sqrt(3.0) / 2.0;
    }
}

pub fn times(units: &[Unit]) -> Vec<f64> {
    let n = units.len();
    assert!(n > 0 && n <= u32::MAX as usize / 5);
    let client = CudaRuntime::client(&Default::default());
    let params: Vec<_> = units.iter().copied().flat_map(integral).collect();
    let rule = quadrature().map(|(x, w)| [x, w]);
    let input = client.create_from_slice(f64::as_bytes(&params));
    let weights = client.create_from_slice(f64::as_bytes(rule.as_flattened()));
    let output = client.empty(n * size_of::<f64>());
    // SAFETY: each handle has exactly the stated number of contiguous f64s.
    // The checked kernel bounds the last partial workgroup by the output length.
    unsafe {
        integrate::launch::<CudaRuntime>(
            &client,
            CubeCount::Static((n as u32).div_ceil(128), 1, 1),
            CubeDim::new_1d(128),
            ArrayArg::from_raw_parts::<f64>(&input, params.len(), 1),
            ArrayArg::from_raw_parts::<f64>(&weights, rule.as_flattened().len(), 1),
            ArrayArg::from_raw_parts::<f64>(&output, n, 1),
        )
        .expect("launch the growth time kernel");
    }
    f64::from_bytes(&client.read_one(output)).to_vec()
}

#[test]
fn cuda_agrees_with_cpu_including_a_partial_workgroup() {
    use dlt_experiments::neuron_growth::{gaussian, growth_time};
    let units = gaussian(7, 4097);
    let gpu = times(&units);
    assert_eq!(gpu.len(), units.len());
    for (u, actual) in units.into_iter().zip(gpu) {
        let expected = growth_time(u);
        assert!((actual / expected - 1.).abs() < 1e-11, "{actual} vs {expected}");
    }
}
