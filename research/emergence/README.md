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

## Test 2 — Selecting the growth rate with the hidden biases

Recorded before evaluating seeds 210001 through 210512. Keep the same draws, scaling, model and full-batch training rule as Test 1, with fresh samples and step 4. Every intervention has exactly zero initial predictions. Measure the first gain of 1/√n. Use sizes 2^10, 2^14, 2^18 and 2^22, horizon 240, and code a missed crossing as 241. Split the negative gradient h of the readout at the unperturbed start into its mean vector and its centered part u.

1. **Zero.** Keep the original initialization. Predict with the centered part and the fast rate from Test 1.
2. **Suppress.** Set the bias vector to 16u. This should cancel the growing projection on the three contrast directions to first order. Use the constant direction alone for the forecast, with second moment 3/16 replacing 5/48, and the squared norm of the mean vector replacing that of u.
3. **Reinforce.** Set biases to −16u. This has the same norm as the suppression intervention and should double the amplitude in the fastest directions. Use four times the squared projected force in the original forecast.
4. **Cancel all.** Set biases to 16h. The entire first-order force should cancel. Near the saddle, the empirical gradient should then be of order 1/n. Measure its norm and the first crossing. Do not use the baseline forecast for this case.
5. **Exact cancellation.** For each unit divide its negative initial readout gradient by minus the empirical mean of the label times that unit's activation indicator divided by 2. If a denominator is zero or a gate would change or land at a kink, record failure, with no replacement. For valid solutions measure the largest absolute initial derivative. Exact arithmetic predicts no motion. Do not iterate an unstable equilibrium rounded to machine precision as a test of that claim.

Compare paired delays, miss counts, capped absolute timing errors and mean squared gradient norms over the full grid. Count failures of exact cancellation separately. The primary test is whether suppression delays the first gain relative to reinforcement on more than 90% of the largest samples. At large n, the predicted leading coefficients of log n in steps are 1/(4 log ρ) for zero and reinforcement, 1/(4 log ρ₀) for suppression with the slower growth factor ρ₀, and 3/(4 log ρ) for canceling all first-order forces if a second-order perturbation reaches the contrast directions. Test the latter separately. The wiki reproduction uses the first 64 seeds at 2^14 and 2^18.

### Reproducing Test 2

```sh
cargo run --release --locked -- reproduce parity-bias-intervention
cargo run --release --locked --manifest-path research/emergence/Cargo.toml --bin bias > bias.csv
```

Each seed and size has four rows. For the primary comparison count paired seeds with `time` in the suppress row strictly larger than in the reinforce row. Use 241 in mean and error calculations when an arm is censored. The last two fields repeat the separate exact cancellation check on each row for the sample. Count it once. A zero in `valid` means the affine solution was unavailable. It leaves `max_derivative` empty. Otherwise the last field is the maximum absolute gradient component at the constructed start.

The fields `bias_squared` and `gradient_squared` are the squared Euclidean norms of the chosen biases and the actual full initial gradient. The field `contrast_squared` is the squared norm of the centered part of its four readout components. The column `forecast` is empty for `cancel_all`. The second-order forecast for this case was derived after the run. To evaluate it separately, use the zero-bias forecast of Test 1 with squared projected norm equal to `contrast_squared` times the readout share 1/(1 + (16κ)⁻²), where κ = (√61 − 5)/96. Use the actual gradient at the changed start even when a gate changes. The theorem uses an unchanged-sign formula on an event whose probability tends to one.

## Test 3 — Forecasting from the training sample

Recorded before evaluating seeds 220001 through 220512. Use the same four bias choices as Test 2 excluding exact cancellation, the same sizes, coupled draws, step, horizon and censoring. The intervention still uses the known constant 16. The predictor is given only the realized start, the zero-bias reference, empirical gradient and Hessian at the realized start, learning rate and absolute level. It is never told the name of the intervention, signal strength, population Hessian, projected force or any population losses.

With initial negative training gradient v and training Hessian H, start z at zero and iterate z ← z + 4(v − Hz). The three forecasts compare the first integer crossing of each level by

- the anchored drop −zᵀHz/2 − dᵀHz with d the realized displacement from the reference,
- the unanchored drop −zᵀHz/2, and
- the training loss drop vᵀz − zᵀHz/2.

At both 1/(8√n) and 1/(8n) in half mean squared error, compare each forecast with the first crossing by the true population risk during ordinary full-batch training. No fitting. Use mean absolute timing error, exact counts, counts within one and separate censoring counts for each method and the actual trajectory. Use 241 for all censored times, including ties. Also report correct exact times excluding double censoring from the numerator.

The primary comparison at 2^22 is whether the anchored predictor has mean absolute error below one update in **each** intervention at 1/(8√n). At 1/(8n) predict lower pooled error for the anchored forecast than for either alternative on the three changed starts. The latter is a test of the role of the offset when the desired drop is comparable to the squared size of the initialization change. Treat results for smaller n separately. Use the first 64 seeds at 2^14 and 2^18 in the wiki reproduction.

### Reproducing Test 3

```sh
cargo run --release --locked -- reproduce parity-forecast-from-training
cargo run --release --locked --manifest-path research/emergence/Cargo.toml --bin data > data.csv
```

For each `n`, `intervention` and `scale`, average the absolute differences between `time` and each of the last three columns. The scale `root` denotes 1/(8√n) and `inverse` denotes 1/(8n). To pool changed starts leave out `zero` and weight each row equally. Count exact uncensored predictions as ties below 241. Count each field equal to 241 as a miss for its own method. Training and forecasting use the same prefixes. A row is paired with the other interventions on its seed and size.

The forecast iteration uses the exact reduction of the affine map in the wiki method. The numerical test `cargo test -p dlt-experiments onset::data` also computes directional derivatives in the full parameter space and checks the three crossing times.

## Test 4 — The sign of the error

The offset-aware quadratic forecast missed Test 3's primary criterion under suppression. At the largest size its errors were concentrated near two updates in either direction. This motivated a cubic correction. Record the following predictions before scoring any signs or corrected times. Use **new** seeds 230001 through 230512, the four initializations, sizes, sampling, training, horizon, censoring and absolute level 1/(8√n) from Test 3.

Use the training Hessian H, negative gradient v and third derivative T at the actual start. Set z to zero and iterate z ← z + 4(v − Hz). At each positive time estimate the growth factor ν by the larger of one and 1 − 4 zᵀHz/‖z‖², using one at zero displacement. Compare three scores on this same path.

1. The anchored quadratic score of Test 3.
2. The same score minus T[z,z,z]/6. This accounts for the cubic term of the risk on the forecast path.
3. The same quadratic score minus (1/6 + 1/(2ν)) T[z,z,z]. The extra coefficient accounts for the change in the path. No estimated coefficients or population derivatives.

Two primary comparisons, both at 2^22 under suppression.

- The signed difference between the first crossing of score 1 and the actual crossing has the sign of the **sum of the four initial negative readout derivatives at the zero-bias reference** in over 90% of the 512 cases. Count zero differences, zero sums and any misses as failures.
- The mean absolute timing error of score 3 is below one update and less than half the error of **each** other score. Include every seed, coding a miss as 241.

Report all three mean absolute errors, exact uncensored counts and censoring counts by size and intervention. Also score the *continuous* drop at the first quadratic crossing when it occurs. Record the actual risk drop, all three forecasts, the forecast displacement norm and the estimated growth factor. Use a separate missing value for this diagnostic if score 1 never crosses. Keep the smaller sizes and the other starts as secondary comparisons. The wiki reproduction uses the first 64 seeds at 2^14 and 2^18.

### Sign audit and Test 4B — Preserving a crossing

Test 4's sign comparison counts zero forces as failures. At the reference the sum of scaled activations is √3/2 at every vertex. Compute the sum of the four negative readout derivatives as √3/2 times the sample mean label. Summing four separately scaled derivatives first led to nonzero roundoff on two balanced samples at 2^22. Recomputing this statistic left every other CSV field unchanged.

After seeing Test 4, the cubic timing forecast has a problem away from the origin. Along a fixed growing direction with a negative cubic term it turns down and can miss the level entirely. Test this change on fresh seeds 231001 through 231512 with all other settings as in Test 4. Let q be the **unanchored** quadratic drop and h the extra cubic term of score 3. When q is positive replace q + h by √(q² + h²) + h, keeping the same offset term outside the square root. For nonpositive q keep the anchored quadratic forecast. This is a new comparison, separate from all the original scores and with no fitted constants.

Primary test under suppression at both 2^18 and 2^22. Require zero misses of this fourth forecast and mean absolute timing error at most three quarters of the anchored quadratic error at **each** size. Report misses and mean absolute errors for all sizes and interventions, using the same cap and seeds within each comparison. The wiki reproduction uses the first 64 fresh seeds at 2^18. Treat smaller sizes and other initializations as secondary.

### Reproducing Tests 4 and 4B

```sh
cargo run --release --locked -- reproduce parity-cubic-correction
cargo run --release --locked --manifest-path research/emergence/Cargo.toml --bin cubic > cubic.csv
cargo run --release --locked --manifest-path research/emergence/Cargo.toml --bin cubic -- --positive > positive.csv
```

Each row gives the sum of the initial negative readout derivatives before any bias change, the true crossing and the crossings of scores 1, 2 and 3. In Test 4B the final column is the fourth crossing. The intervening fields are the diagnostic values at the first crossing by score 1. These are empty if that crossing did not occur. The two binaries share all computations except for the seed ranges and whether the fourth crossing is written.

Compute the sign test on the `suppress` rows as the fraction with positive `reference_force_sum * (quadratic - time)` and both times at most 240. Compare sums of absolute differences from `time` on the same rows, counting any 241 as a miss for that column and leaving all such values in the sums. All columns are paired within each seed and size.

## Test 5 — Selecting an initialization on a rotated cube

**Pilot only.** Use task seeds 240001 through 240004. Keep the coordinate rotation, label convention, normal initialization and bit packing of the hidden-feature experiment in `research/condensation`. Use only degree-three products. There are 56 triples before choosing a sign. For each task seed s, choose a uniform signed triple with seed s+10000. For training examples use seeds s+20000 and s+30000 for inputs and label flips. Use the same orthogonal rotation, generated with s+40000, for the training and scoring vertices. Scale the label expectation by β = 1/2. Use nested samples of sizes 2^14, 2^18 and 2^22.

For each task draw four independent initializations using the normal generator at s+100000, s+110000, s+120000 and s+130000. Each is shared across the activations, sizes and widths 8 and 32, reusing weight prefixes. Every trainable readout and hidden bias starts at zero. Scale incoming inner products by 1/√8, add the bias, and divide the output sum by √width. Use ReLU and the smooth function (z+√(z²+1/4))/2. Train all parameters by full-batch gradient descent, with a fixed step for each run of 4/(1 + mean squared incoming weight coordinate at initialization). The step is independent of examples and labels.

Use the first drop 1/(8√n) in population half mean squared error. Forecast the time from the quadratic, positive continuation and training scores of Tests 3 and 4B. For comparison include a quadratic forecast that replaces the Hessian alone by its population value, keeping the same sample force. Also measure first recovery of 10% of predictable loss and recovery at the end of the budget. Score the true population on all 256 vertices. Record the first change of any preactivation sign on this support and the fraction of changed signs at the first small drop or at the horizon if missed.

Use 4096 updates in the pilot. Code a miss as one beyond the horizon. Use the pilot only to measure cost, identify degeneracy and choose the budget and primary comparisons for an independent test. Keep its rows separate. In the selection task, choose **one of four** candidate starts for a training sample. The selection rule will be fixed before evaluating the new seeds.

### Confirmatory comparison

The pilot showed preactivation sign changes even before the small crossing and some runs did not reach 10% within 4096 steps. Freeze the horizon at 4096 and use **new** task seeds 240101 through 240356. For β = 1/2 take sample sizes 2^10, 2^14, 2^18 and 2^22. For β = 1/4 and 3/4 take 2^18 and 2^22. Use the same uniform flip variates across β, with a flip for a draw at least (1+β)/2. Keep all four starts and both activations and widths from the pilot. Use 4097 for all missed times, without dropping any case.

For each task, at a fixed β, size, width and activation, choose the start with the earliest **positive continuation** forecast of the small drop, breaking ties by the lowest start index. This rule uses no population information. Compare with choosing a start uniformly at random from those four, evaluated by averaging the four observed times on each task. Also compare with the largest initial negative gradient norm, earliest training score, earliest quadratic score, earliest population-Hessian forecast, and the retrospectively fastest start for the outcome being scored. Maximize the norm itself without multiplying by the learning rate. Use the same tie break for all methods.

Primary comparison at β = 1/2, 2^18 examples and width 8, separately for both activations.

- Require the mean capped time to **10% recovery** under the chosen rule to be at most 80% of the random mean and smaller than the largest-gradient mean in each activation.
- Require the selected start to be a fastest actual start for the small drop on more than half the tasks in each activation. A tie is accepted only at an uncensored time.

Report both drop times, misses, actual final recovery and the sign-change diagnostic. Report the count of selected times within a factor 1.25 of their forecasts, excluding misses from the numerator. All other settings are secondary tests. Keep the 256 task seeds as the units of comparison. Use paired resampling of these seeds 10000 times, each replicate with 256 draws with replacement, RNG seed 710001 restarted for each cell, for descriptive 2.5% and 97.5% quantiles of the ratio of mean capped tenth times to random (sorted zero-based indices 249 and 9749). No claim of exact coverage. A comparison in steps excludes the cost of forecasting, which is charged separately from the training of the chosen model.

The wiki reproduction uses the first four confirmatory task seeds in the primary setting, both activations. It can stop training once both actual times have been observed. The larger CSVs also record the fixed-budget outcomes.

### Reproducing Test 5

```sh
cargo run --release --locked -- reproduce rotated-parity-selection
cargo run --release --locked --manifest-path research/emergence/Cargo.toml --bin rotated -- pilot > pilot.csv
cargo run --release --locked --manifest-path research/emergence/Cargo.toml --bin rotated -- confirmation > rotation.csv
cargo run --release --locked --manifest-path research/emergence/Cargo.toml --bin selection < rotation.csv > selection.csv
cargo run --release --locked --manifest-path research/emergence/Cargo.toml --bin cost < rotation.csv > cost.csv
```

The full sweep runs 16 Rust threads per task. Each run uses a compressed sample of the distinct observed inputs and their counts and signed label totals. The last six columns give the oracle time, observed small and tenth times, final recovery, first sign-change time and the fraction of changed preactivation signs at the small time (or the horizon on a miss). The first sign-change time uses the complete input support and the margin column is the smallest initial absolute preactivation on the training support. For the smooth activation a change of sign is a geometric diagnostic only.

The selection summary requires all 32768 rows, rejects duplicate keys, and includes both retrospective best choices. The `Random` rows give counts over 1024 individual starts. Other rows give counts over 256 selections. The field `positive_within_1.25` compares the positive forecast of the selected run with that run's actual small time regardless of the rule selecting it. The last two columns give the paired resampling interval only for `Positive`. A capped time can enter a mean but cannot count as a fastest hit.

The optional timing replay is a separate, machine-dependent diagnostic of the primary comparison. Run it on an otherwise idle machine for more stable estimates. It uses one CPU thread, first warms both activations on a pilot seed and then times all four training-only forecasts together. It checks the selected index against the earlier file. It separately times training each start for the observed number of steps to ten percent, using 4096 updates for misses, rotating the order by seed. Data generation, compression and all population evaluations are outside the timers. The replay is an estimate of computational work to a known milestone. The learner would need a separate stopping rule. Compare the sum of `forecast_ns` and `chosen_ns` to the sum of `random_ns` by activation. Each random cost is the average of the four measured training costs. The selected model is initialized again before timing its training. Time fields are wall-clock nanoseconds and do not enter the wiki assertions.

## Test 6 — Choosing the width and intervening on the labels

The [protocol](width.md) fixes the forecast, controls, comparisons and failure criteria. It uses Test 5 for development and 256 fresh tasks for scoring. See [results and limitations](width-results.md). The small wiki replay takes the first ReLU task and both primary endpoint sizes.

Run from the repository root. The score command is the long step. It trains 13 networks per cell and task with at most 16 worker threads. Run timing separately when the scoring workers have finished.

```sh
cargo run --release --locked -- reproduce rotated-parity-width
cargo run --release --locked --manifest-path research/emergence/Cargo.toml --bin widen -- forecast > width-forecast.csv
cargo run --release --locked --manifest-path research/emergence/Cargo.toml --bin widen -- clones > width-clones.csv
cargo run --release --locked --manifest-path research/emergence/Cargo.toml --bin widen -- score > width-score.csv
cargo run --release --locked --manifest-path research/emergence/Cargo.toml --bin widen_summary -- width-forecast.csv width-score.csv width-clones.csv > width-summary.csv
cargo run --release --locked --manifest-path research/emergence/Cargo.toml --bin widen -- timing > width-timing.csv
```

The 5120 forecasts were computed before running `score`. The score file has 332800 data rows, one per task, setting, schedule, label intervention and checkpoint. A noisy A row contains paired sensitivity and alignment statistics when the schedule also has a B run. A blank in those columns means that the pair has no second record to report there. A time beyond the checkpoint means no crossing yet and is capped at one plus that checkpoint.

The summary checks completeness, pairing, identities and agreement before the label switch. It reports arm means and signal quantiles, paired effects, forecasts, tests, pooled selection scores and clone controls. The time columns in the benchmark are nanoseconds for both forecasts together and for each separate training run. The benchmark uses start zero on the first 32 tasks at the primary endpoints. Task construction is outside the timer.
