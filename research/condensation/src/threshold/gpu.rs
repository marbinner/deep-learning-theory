//! Each CUDA lane compares a strided subset of the unsigned supports for
//! one training sample. The host reduces exact integer counts and ties.
use cubecl::{cuda::CudaRuntime, prelude::*};
use dlt_experiments::learnability::{Peak, Product};

#[cube(launch)]
fn count(features: &Array<u32>, data: &Array<u32>, out: &mut Array<u32>, d: u32, n: u32, lanes: u32) {
    let id = ABSOLUTE_POS;
    if id < out.len() / 3 {
        let width = lanes as usize;
        let stride = d as usize + 1;
        let blocks = (n as usize - 1) / 32 + 1;
        let base = (id / width) * blocks * stride;
        let mut j = id % width;
        let mut max_hits = 0u32;
        let mut best = 0u32;
        let mut ties = 0u32;
        while j < features.len() / 3 {
            let a = features[3 * j] as usize;
            let b = features[3 * j + 1] as usize;
            let c = features[3 * j + 2] as usize;
            let mut dist = 0u32;
            for k in 0..blocks {
                let x = base + k * stride;
                dist += (data[x + a] ^ data[x + b] ^ data[x + c] ^ data[x + d as usize]).count_ones();
            }
            let hits = u32::max(dist, n - dist);
            if hits > max_hits {
                max_hits = hits;
                best = j as u32;
                ties = 1u32;
            } else if hits == max_hits {
                ties += 1u32;
            }
            j += width;
        }
        out[id * 3] = max_hits;
        out[id * 3 + 1] = best;
        out[id * 3 + 2] = ties;
    }
}

pub fn scan(features: &[Product], d: usize, n: usize, data: &[u32]) -> Vec<Peak> {
    assert!(n > 0 && n <= (u32::MAX - 31) as usize && !features.is_empty());
    let per = n.div_ceil(32) * (d + 1);
    assert!(data.len().is_multiple_of(per));
    let batch = data.len() / per;
    let lanes = features.len().min(1024);
    let threads = batch * lanes;
    let len = threads * 3;
    let table = features.as_flattened();
    assert!(threads > 0 && len <= u32::MAX as usize && table.len() <= u32::MAX as usize && data.len() <= u32::MAX as usize);
    let client = CudaRuntime::client(&Default::default());
    let lookup = client.create_from_slice(u32::as_bytes(table));
    let input = client.create_from_slice(u32::as_bytes(data));
    let output = client.empty(len * size_of::<u32>());
    // SAFETY: the three sizes are contiguous u32 element counts. The kernel
    // guards the last partial workgroup and receives whole samples only.
    unsafe {
        count::launch::<CudaRuntime>(
            &client,
            CubeCount::Static((threads as u32).div_ceil(128), 1, 1),
            CubeDim::new_1d(128),
            ArrayArg::from_raw_parts::<u32>(&lookup, table.len(), 1),
            ArrayArg::from_raw_parts::<u32>(&input, data.len(), 1),
            ArrayArg::from_raw_parts::<u32>(&output, len, 1),
            ScalarArg::new(d as u32),
            ScalarArg::new(n as u32),
            ScalarArg::new(lanes as u32),
        )
        .expect("launch Boolean correlation counts");
    }
    let bytes = client.read_one(output);
    u32::from_bytes(&bytes)
        .chunks_exact(lanes * 3)
        .map(|row| {
            let mut best = Peak::default();
            for v in row.chunks_exact(3) {
                best.merge(Peak {
                    matches: v[0],
                    index: v[1] as usize,
                    ties: v[2],
                });
            }
            best
        })
        .collect()
}

#[test]
fn exact_gpu_counts_on_ties_partial_words_and_strided_supports() {
    use dlt_experiments::learnability as cpu;
    for (d, n) in [(5, 1), (7, 32), (23, 33), (32, 128), (48, 301)] {
        let features = cpu::products(d);
        let samples: Vec<_> = (8960..8965).map(|s| cpu::draw(d, &features, n, 0.5, s).0).collect();
        let gpu = scan(&features, d, n, &samples.concat());
        for (got, s) in gpu.into_iter().zip(samples) {
            assert_eq!(got, cpu::scan(&s, d, n, &features));
        }
    }
}
