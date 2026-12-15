# Predicting the onset of feature learning

This folder records the larger experiments behind the original wiki notes. All experiments use Rust. The display of a threshold crossing always specifies which population quantity crossed which level.

## Test 1 — Finite samples at a stationary population start

Plan recorded before running seeds 200001 through 200512. Motivated by the trainable-bias ReLU comparison in the hidden signed feature study. Its output weights and hidden biases both started at zero. The new study uses a smaller controlled problem with exactly computable curvature.

**Prediction.** An odd target orthogonal to the inputs produces no population gradient at the start. The empirical gradient of one fixed sample supplies a persistent perturbation of order one over the square root of the sample count. Project it onto the most negative population Hessian eigenspace. The predicted gain is proportional to the squared norm of this projection times the square of the growth factor to the power of the update count. In particular, increasing the sample count delays the first small improvement for this initialization. The time for a gain of one over the square root of the sample count should grow as log(n) divided by four times the log growth factor.

**Protocol.** Use the uniform three-bit cube. The label is the product of the bits flipped independently with probability 1/4. Start four ReLU units with the four positive-product sign patterns as incoming weights in ascending negative-bit mask order, zero hidden biases and zero readout. Divide each inner product by √3 before adding the bias, and divide the summed readout by 2. Fit all parameters by full-batch gradient descent on half mean squared loss with step 4, derivative zero at the kink, reusing the same sample for 120 updates. Test against the conditional mean on all eight vertices. Use the fraction of predictable squared loss recovered, relative to predicting zero.

For each seed, sample prefixes of sizes 2^10, 2^12, 2^14, 2^16, 2^18, 2^20 and 2^22. Each draw uses two successive uniforms from the repository generator, the first to pick the integer mask by rounding eight times the uniform down and the second to flip for values below 1/4. Record the first update reaching each level, 1/√n and 1/256. Record 121 for any failure to cross. Count failures separately. Pair the comparisons within each seed.

**Forecasts fixed before scoring.**

1. Use only the most negative population eigenspace and the projected initial empirical gradient. For negative eigenvalue −κ and projection P, forecast G at update t as (1 + 4κ)^(2t) times the squared norm of the projected gradient divided by κ times the squared signal 1/4.
2. Use the same formula replacing the squared norm by its expectation over fresh samples. This forecast knows the sample count but no sample statistics.
3. Starting at zero displacement iterate the affine approximation with the full population Hessian and the constant empirical force. Use the quadratic population gain of that displacement. This includes the slower growing direction and the stable directions.

Compare mean absolute errors in updates with all times capped as above. Also report the fraction within one update, mean observed time, and crossing count. The primary comparison is whether forecast 1 beats forecast 2 for the shrinking level at the largest sample count. The fixed level tests extrapolation. The CI subset uses the first 64 seeds and sizes 2^10, 2^14 and 2^18 with the shrinking level. No tuning on these seeds. This setup supplies the target law to the forecaster. Predicting from data alone is a separate question.

### Correction before confirmation

The first implementation of the forecasts used the wrong diagonal of the population Gram matrix. Its errors grew with the sample count. A finite difference of the actual population gradient failed at the very first diagonal entry. At the vertex matching a unit, its preactivation is √3, so the diagonal is (3 + 3 × 1/3) / (8 × 4) = 1/8. Two distinct units activate together at two vertices giving an off-diagonal of 1/48. The common and contrast eigenvalues are therefore 3/16 and 5/48, replacing 1/8 and 1/24. The formulas in the plan and the training code are unchanged. Check every Hessian column against the training gradient. Preserve the original seeds for diagnosis and repeat *all* comparisons on an additional 512 previously unused seeds 201001 through 201512. Use this second group for confirmation.

### Reproducing Test 1

From the repository root, run

```sh
cargo run --release --locked -- reproduce parity-first-gain
cargo run --release --locked --manifest-path research/emergence/Cargo.toml --bin onset > onset.csv
```

The second command writes one row per seed, sample count and level. Group rows separately by seed cohort, `n` and `rule`. The field `level` is the required fraction of the available improvement. The last four fields are update counts for the trained network, the projection forecast, the sample count forecast and the full affine forecast, respectively. A value of 121 denotes no crossing by step 120. Include this value in all error calculations. The mean absolute error is the mean of the absolute difference from `observed`, and the fraction within one counts differences at most one. Each seed appears at all sizes and levels, so those rows are dependent.

The derivations are in the wiki results *How the initial empirical gradient sets the time to a drop in population risk* and *Finite samples start feature learning at a population saddle*. Population quantities are used for forecasting and scoring only.
