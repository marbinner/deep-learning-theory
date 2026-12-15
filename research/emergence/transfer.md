# Test 7 — Predicting feature discovery across targets at fixed training work

Can a few measurements of a network at initialization predict when it first learns a useful feature, and whether to widen it? This study separates timing, final performance, label noise and the effect of changing the hidden step. The first question uses a fixed forecast with a mathematical small-drop limit. Ten percent recovery, the finite-time gain rule and all numerical thresholds below are extrapolations.

## Development and new evidence

Tests 5 and 6 are development data. In particular, in Test 6 at 65536 examples, giving the smooth 32-unit network four times the hidden step changed its average gain after 1024 steps from about 0.47 to 0.96. The 8-unit model averaged 0.90 after 4096 steps. [Test 6 results](width-results.md) give the full comparison.

On the same 256 archived triples I tried the ordinary quadratic forecast, centering, removing a linear control, diagonalizing the activation second moment, a cubic Taylor model of the full training loss, and models allowing just the initial bias sensitivity to change. I tried multipliers from 1/8 to 1 and centered and uncentered estimates of the change. The full cubic model could run away and predict far too early. A moving correlation helped the narrow network especially. The multiplier below is a calibration at widths 8 and 32. The conversion to final recovery uses the same development runs, including comparisons of powers 4, 5, 6 and 8. There is no fitted parameter specific to a new target.

Commit this protocol before running a forecast on the new seeds. Record the SHA-256 of all predictions before training on those seeds. Keep all failures, all targets and the original criteria in the report.

## Data

Use 256 new independent tasks indexed by seeds 970101 through 970356 inclusive. Within a seed use a common random rotation, a common Gaussian prefix of hidden weights, common input indices and common uniforms for the labels across settings. There is one start per seed. Sample sizes 1024, 8192 and 65536 are nested prefixes. Use the repository RNG. Offset the seed by 10000 for the target sign and phase, 20000 for the indices, 30000 and 50000 for independent label uniforms A and B, 40000 for the rotation and 100000 for the hidden weights. Draw the sign first and the phase second, uniformly on the two signs and on [0, 2π). Apply the sign to every target. Use the orthogonal rotation and Gaussian start generator of Test 5.

There are 256 equally likely inputs in eight dimensions. On the cube use the sign vectors, with set bits giving minus coordinates in order from the low bit. Write P with a string of indices for a product of those coordinates, counting from one. On the circle use angle θ equal to the index times 2π/256 and the pairs √2 cos(kθ), √2 sin(kθ) for k = 1, 11, 31 and 53 in order. Rotate all inputs before showing them to the model. These are two finite distributions. In either case the input second moment is the identity and the squared norm is eight.

| Target | Unit signal before the sign | Role |
| --- | --- | --- |
| Triple | P123 | Fresh replication in the development family |
| Disjoint | (P123 + P456)/√2 | Transfer to two components |
| Overlap | (P123 + P124)/√2 | Transfer with shared coordinates |
| Five | P12345 | Transfer to a higher order interaction |
| Circle3 | √2 cos(3θ + phase) | Transfer to a different input law |
| Circle5 | √2 cos(5θ + phase) | Transfer to a different frequency |
| Even | P12 | Outside the assumed odd symmetry |

Each unit signal u has population norm one. For the first six, u is odd and orthogonal to every linear function. For the circles this follows by summing the nonconstant Fourier modes over the 256 angles. None of the input frequencies is 3 or 5. Given an input, the sign label is positive with probability (1 + βu)/2 and negative otherwise, with β = 1/2 throughout. The conditional label variance can depend on the input. Replacing noisy labels with the regression function uses βu.

## Training

Use the Test 6 smooth activation φ(z) = (z + √(z² + 1/4))/2, zero readouts and biases, and simultaneous full-batch steps on half mean squared error. Each unit reads the rotated input divided by √8. Sum the products of readout times activation and divide by the square root of width m. All arms share the readout step η equal to 4/(1 + the mean squared coordinate of the first eight weight vectors). The first eight units are identical initially across all arms. The other 24 in both wider arms are fresh and shared.

| Arm | Width | Hidden and bias step | Updates at 32768 unit updates |
| --- | ---: | ---: | ---: |
| Narrow | 8 | η | 4096 |
| Common | 32 | η | 1024 |
| Matched | 32 | 4η | 1024 |
| Fast | 8 | 4η | 4096 |

Narrow and Matched keep the same hidden step divided by width. Common and Matched change only the step at the wider initialization. Fast is a control for giving the same larger step to the narrow model.

Train all four arms through 4096 updates with A and B separately on the same input sample. Also run A through 1024 updates followed by the exact conditional means on the same sample. Report at 256, 512, 1024, 2048 and 4096 updates. Evaluate on the entire population. Handle a nonfinite value by identifying the seed and setting and withholding claims about the affected comparisons. Do not trim, resample or replace unstable runs.

Let G = 1 − ‖f/β − u‖² with the uniform population norm. The discovery time is the first update with G ≥ 0.10, capped at 4097. A miss at an earlier checkpoint means the first crossing is later than that checkpoint. Report the signal coefficient ⟨f/β,u⟩, the remaining energy perpendicular to u and final G below 0.90 separately. For Disjoint and Overlap also record the coefficient along the normalized difference of their two components. For the circles record the corresponding sine coefficient.

## Forecast from initial measurements

Use only the observed A sample, the network initialization, the stated signal norm and the common structure of the first six tasks. Apply the same calculations blindly to Even. The forecast does not use the target identity, the hidden rotation, the sign, the phase, unobserved support points, B, the switch or a trained network.

Write X for an observed input divided by √8. Bars denote sample means. For each unit j evaluate φ and its derivatives at the initial preactivation, and put g = φ′ − 1/2. Measure the following quantities, with j and k indexing units.

    F_jk = mean(φ_j φ_k)/m
    h_j  = mean(y φ_j)/√m
    c_j  = [mean(y g_j) − 8(n mean(y X)ᵀmean(X g_j) − mean(y g_j))/(n−1)]/√m
    l_j² = (4/m) ‖mean(y φ″_j X)‖²/m

The control in c removes the fitted linear part of the centered derivative, excluding the same-example terms. It uses the known identity second moment of the unscaled inputs and their fixed norm. The factor 4/m in the last row squares the calibrated multiplier 2/√m. The norm measures how quickly the initial bias sensitivity can change when the incoming weight moves.

Start the readout a and bias b at zero, and the estimated sensitivity v at c. With hidden step η₁, iterate simultaneously using old values on every right-hand side.

    a ← a + η(h + b v − F a)
    b ← b + η₁ a v
    v ← v + η₁ l² a b

Products other than F a are entrywise. At each step score the displacement by the sum over j of a_j b_j v_j minus aᵀ F a/2. Predict the first step with score at least 0.1 β²/2, capped at 4097. Call this time T. Stop a forecast when it crosses. It need not approximate the trajectory afterwards.

Compare to the following baselines at the same steps, horizon and score threshold.

- **Raw** uses the full empirical Hessian in the quadratic forecast of Test 5, rescaling the hidden variables for the hidden step. It allows incoming directions excited by the sample.
- **Centered** uses fixed v = mean(y g)/√m and zero l.
- **Fixed** uses v = c and zero l.
- **Diagonal** uses Fixed and deletes off-diagonal entries of F.
- **Median** uses the archived Test 6 lower median for that schedule and size, with no per-task information. In increasing size order these are (485, 803, 1273) for Narrow, (479, 603, 788) for Common and (226, 292, 380) for Matched. For Fast use half the corresponding Narrow median rounded up.

The first three arms are the main decision set. Forecast G at 32768 unit updates using their respective update budgets t and the following calibrated rule.

    learned = 1 / (1 + (1.5 T/t)^8) if T ≤ 4096, and 0 otherwise
    forecast G = learned − K (1−β²)/(nβ²)

Take K = 90, 60 and 95 in order Narrow, Common and Matched. These are estimates of fitted noise from Test 6 at these budgets. Pick the largest forecast, breaking ties in that order. Compare to each constant arm, to Narrow at n = 1024 and Matched otherwise, and to picking the smallest T/t. Use the same tie order. Fast stays outside this decision and is compared separately as a retuning control.

## Falsification and summaries

All main tests use A. Average equally across the five transfer targets, excluding Triple and Even. A cell means one target, size and arm. The original means determine the following tests. Score each separately.

1. At 65536 examples expect at least 20% lower mean absolute timing error than Raw over the three decision arms, and lower error than Fixed and Median separately. At 1024 examples expect at least 15% lower error than Raw. Report the other baselines, all sizes, performance on Fast and errors for each target.
2. At 65536 examples and 32768 unit updates, expect switching Common to Matched to increase mean G and decrease the miss probability by at least 0.10 each, and to improve G in at least four of five target means. Separately expect Matched to beat Narrow on mean G in at least three target means and report the difference from Fast. Check the effect of changing the step on Fast versus Narrow, too.
3. At the same work budget across all three sizes, expect the mean absolute difference between predicted and measured cell miss rates to be at most 0.15. A predicted miss means T > t. Expect the signs of the predicted cell mean gain differences from Narrow to be right in at least 20 of the 30 comparisons of Common and Matched with Narrow. Zero matches only zero. Expect mean absolute error in these differences of at most 0.15. These tests can fail separately.
4. Across those sizes expect choosing by forecast G to improve mean G by at least 0.01 relative to the best of the three constant arms and to beat the size rule and the T/t rule. Include the gap from hindsight and the gain relative to Fast. Judge the rule without charging the prediction step, and measure its time cost separately. Equal unit updates are a proxy for work and do not mean identical wall times.
5. At **equal 4096 updates**, n = 1024, expect Matched to have lower mean G than Narrow and higher sensitivity to noise perpendicular to the target. Estimate the latter as half the squared norm of the difference of A and B predictions divided by β after projecting off u. Expect this excess variance to account for at least half the loss in G averaged over A and B. Replacing labels after the common prefix should remove at least half the disadvantage on A. Compare each statistic pooled over the five targets and individually.
6. For Even at the largest size expect the forecast to overestimate the mean capped discovery time by at least 50% of the actual mean across the three arms. This is a deliberate test of the importance of the assumptions.

Report the direction of a timing or gain effect separately from how often one member of a pair loses. Report misses, final G below 0.90 and the distribution of the signal coefficient. Use whole-seed paired resampling for the main pooled contrasts. Average settings within a seed first. For each interval restart the wiki RNG at 980001, draw 10000 resamples of 256 seed indices with replacement and report sorted entries 249 and 9749, indexing from zero. For a ratio take the ratio of the resampled means. These are descriptive intervals with no adjustment for the multiple related comparisons.

Time forecasting for the three decision arms and training each to its equal-work budget on the first 32 seeds in a separate single-threaded pass, excluding task generation, compression and evaluation of population risk. Report any extra baseline computations included in timing. A result averaged over tasks is distinct from a forecast for a particular training run.
