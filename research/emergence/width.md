# Test 6 — Predicting when widening helps on a noisy rotated triple

## Question and prior information

At a fixed number of full-batch updates, can we predict from the training sample which of two widths will give lower population error? Can we separate the risk of discovering a feature too late from learning the particular noise in a set of labels?

Test 5 is development data throughout. For example, over all its 1024 paired starts at β = 1/2 and n = 1024, increasing ReLU width from 8 to 32 reduced mean capped time to 10% recovery from about 561 to 316 updates. Mean recovery after 4096 updates fell from about 0.681 to 0.455. At n = 16384 the mean rose from about 0.910 to 0.975 despite 763 of the 1024 pairs losing recovery. These patterns suggested the hypotheses and the constants below. Neither these outcomes nor a refit on the new tasks counts as prospective evidence.

## Frozen prediction

Use the positive continuation forecast of Test 5 for reaching the small drop on each width's **observed sample**, with its own step, horizon 4096 and misses at 4097. Write these times as T8 and T32. They use no population information. Use the known label reliability β as a task parameter. In the following table read the column containing the corresponding T.

| Delay cost | T < 384 | 384 ≤ T < 1024 | 1024 ≤ T < 2048 | 2048 ≤ T |
| --- | ---: | ---: | ---: | ---: |
| Width 8, ReLU | 0.02 | 0.10 | 0.22 | 0.58 |
| Width 8, smooth | 0.005 | 0.010 | 0.020 | 0.55 |
| Width 32, either | 0 | 0 | 0.005 | 0.18 |

These are coarse estimates of the mean unrecovered fraction conditional on forecast bins in Test 5 at large n, informed by the β = 1/2 runs at n = 262144 and 4194304. Some wide bins were sparse. This is a heuristic, including pooling the wide activations. A separate term estimates the price of fitting more noisy directions. For a fixed orthogonal least-squares projection of rank k under a balanced design with homoscedastic errors, the fitted noise contributes k(1−β²)/(nβ²) to the expected unrecovered fraction, by the trace of the projection. Test 5 losses at n = 1024 among runs that reached 10% within 1024 updates suggested a difference of roughly 80 such directions. No fixed projection assumption is made about the actual dynamics.

Predict the gain difference, wide minus narrow, as

    delay8(T8) − delay32(T32) − 80(1−β²)/(nβ²).

Choose width 32 exactly when this is positive. Compare with always using 8, always using 32, choosing the earlier forecast (ties to 8) and the simple sample-size rule that uses 8 through n = 4096 and 32 above. Also compare with a sign decision using just the delay terms. Keep the formula, table, selection rules and horizon fixed across tasks.

## Tasks and controls

Use fresh independent task seeds 600101 through 600356 inclusive. Reuse the Test 5 generator, start index zero, nested inputs and prefix coupling between widths. There is one paired start per task. Use β = 1/2 and n = 1024, 2048, 4096, 8192, 16384 and 65536 for the primary study. Test transfer at β = 3/8 and 5/8, n = 2048 and 8192. Use both Test 5 activations. Keep the same draws of the target, rotation, inputs, base weights and flip uniforms at different β. Tasks are the independent units. All settings on a task stay paired.

For each cell train by simultaneous full-batch updates, with the Test 5 normalization and half mean squared loss. Use the following schedules.

- **8** and **32** use their own Test 5 step for every parameter. These are the two candidates for the prediction task.
- **Common** uses the independent width-32 initialization with the same first eight units, at the width-8 step for all parameters. Here and below, independent units beyond the prefix are new Gaussian draws.
- **Matched** uses the same width-32 initialization and width-8 readout step as Common, with four times that step on hidden weights and biases. In coordinates v = √m times the readout and f equal to the mean of v times the hidden activation, the two update multipliers are the readout step and the hidden step divided by m. This matches both multipliers to width 8.

Use independently flipped labels A (Test 5 offset 30000) and B (offset 50000) on the very same training inputs. Train 8, 32 and Matched with each. Also train each of these three on the same inputs with the exact conditional means β times the signed triple for labels, and from A through 1024 updates followed by those conditional means. The latter intervention keeps the entire early history fixed. These oracle controls never enter the forecast. Train Common on A. For each schedule and target keep the incoming weights and initial zero biases and readouts fixed.

As a numerical control on the first eight tasks at the primary endpoints n = 1024 and 65536, label set A, replace the width-32 initialization by four copies of each width-8 unit, dividing each readout by two. Use the Matched steps. Sum each group of four clone contributions first, then the eight subtotals in original order to avoid accumulating changes in floating-point summation order. Record maximum prediction differences from width 8 over the full support through the first 32 updates and over all 4096 updates. In exact arithmetic the functions should coincide at every update. Investigate early differences above 10⁻¹⁰ and report any later sensitivity to roundoff.

Score every arm after 256, 512, 1024, 2048 and 4096 updates, and record the first update reaching 10% of predictable loss recovered, capped at 4097. Record all numerical failures. Halt interpretation of any affected comparison if a nonfinite trajectory prevents scoring it. Do not exclude any seed.

## Separating signal and noise

Let u be the signed product on all 256 vertices, with equally weighted inner product. It has norm one. Score f by G = 1 − ‖f/β − u‖². Decompose the unrecovered fraction as

    1 − G = (1 − ⟨f/β,u⟩)² + ‖(I − uu*) f/β‖².

Use the first term to measure error in the signal coefficient and the second to measure energy orthogonal to it. With two label draws, half the squared difference of their normalized predictions estimates sensitivity to label noise in mean square. Also record its projections along u and perpendicular to u. Conditional on inputs and initialization the expectations are conditional variances. They include changes in the learned representation. To test whether sensitivity tracks the actual flip draws, measure

    sum_i (f_A(x_i) − f_B(x_i))(y_Ai − y_Bi) / (2(1−β²)).

For a fixed linear smoother on the sample, the expectation is its trace. In moving networks this is an alignment diagnostic. It is distinct from orthogonal energy. Use the switch at 1024 to test whether changing the labels after the early history suppresses the penalty.

## Predictions and ways they can fail

For the main evaluations use A, both activations separately, β = 1/2, width 32 versus width 8, after 4096 updates unless stated otherwise. Each of the following has its own score. Report failures as well as passes.

1. **Low sample size.** At n = 1024 expect a lower mean capped time to 10% for width 32 but a loss of at least 0.10 mean final gain. The increase in orthogonal label variance should account for at least half the loss in mean gain averaged over A and B, and flip alignment should increase. Switching A to the conditional means should eliminate at least half the original A disadvantage. Failure of either noise comparison counts against the noise explanation even if the gain sign is right.
2. **High sample size.** At n = 65536 expect at least 0.03 more mean final gain and at least 20% lower mean capped time for width 32. Expect at least half the gain difference to come from the decrease in squared signal coefficient error. Also expect pairs where width 8 has not reached 10% by 2048 updates to contribute at least half the gain difference, summing their signed differences and dividing by the full task count. These partitions can overlap.
3. **Asymmetric gains.** At n = 16384 expect a positive mean gain difference even though widening loses gain on more than half the individual tasks. Report the loss fraction, the probability of failing to reach 10% by the horizon and the probability of final recovery below 0.9 separately.
4. **Changing the hidden step.** At n = 65536 expect Matched to keep at least half of Common's time saving relative to 8, with both savings positive. At n = 1024 expect Matched still to lose mean final gain relative to 8. Record changes in the two failure probabilities and the distribution of signal coefficients. An advantage disappearing after matching the multipliers would undermine the explanation by more independent units alone.
5. **Prospective prediction.** Across the 12 primary activation and size cells expect the sign of the mean forecast to match the sign of the mean gain difference in at least nine, and their mean absolute discrepancy to be at most 0.05. A zero matches only zero. Score the eight transfer cells separately with the same 75% and 0.05 targets. Also report errors for predicting zero and for dropping the noise penalty. For selection expect the frozen rule to have higher average gain than both constant widths, the earlier-time choice and the sample-size rule on the primary cells pooled with equal cell weights. Also measure how often it chooses the better model and the gain left to a hindsight choice. Prediction of cell means and prediction for one start can succeed separately.

The equal-update comparison is distinct from equal training work. Compare 1024 updates at width 32 with 4096 at width 8, matching the number of unit updates on the same sample. This proxy excludes forecasting, sampling, data compression and scoring, and is not a wall-clock comparison. Report the cost of making the two forecasts separately. The prediction rule is for the equal-update comparison only.

Report task means with paired descriptive resampling intervals for key comparisons. For each comparison restart the repository RNG at 720001. Draw 10000 resamples of 256 task indices with replacement. Use sorted zero-based indices 249 and 9749. For pooled outcomes average within task first, keeping all settings and arms of a seed together. For time ratios take the ratio of resampled means. The quantitative pass conditions above use the original means, without any selection by interval endpoints. There are several related comparisons. No claim of exact coverage or multiplicity-adjusted significance is intended.
