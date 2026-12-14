# Which neurons grow first on the tetrahedron?

The wiki runs a small deterministic experiment on the CPU. From the repository root, run

```sh
cargo run --release --locked -- reproduce neuron-growth-times
```

Read the [conjecture](../../wiki/conjectures/The%20neurons%20with%20the%20shortest%20growth%20time%20dominate%20the%20first%20predictions%20on%20tetrahedral%20inputs.md) for the limit being tested and the [experiment](../../wiki/results/Matching%20growth%20times%20fills%20eight%20directions%20under%20gradient%20flow%20on%20tetrahedral%20inputs.md) for the finite run. This directory is a separate Cargo workspace so the wiki and WebAssembly builds do not resolve or build GPU dependencies.

## Reproduce the larger sweep

From this directory, run

```sh
cargo run --release --locked -- sweep 1 40 > runs.csv
```

The two arguments are the first and last seeds, inclusive. For each seed, the program draws 200 units from the wiki's Gaussian generator and writes 23 rows. The 920 rows for seeds 1 through 40 include the same starts under different conditions and a numerical convergence check. Treat the seed as the unit of replication.

- `gaussian` uses the original draws. `matched` equalizes predicted growth times. `permuted` cyclically shifts the matched four-parameter norms. Each version retains all initial weight directions and the total squared parameter norm.
- `eps` scales all weights. The sweep uses 0.003, 0.001, 0.0003 and 0.0001. The `cutoff` is either the square of that scale or 0.1, measured on the maximum absolute training prediction.
- `solver` is `step` for the extrapolated midpoint solver in the wiki and `half` for the same computation with half the step. At scale 0.001 the program computes both for Gaussian and matched starts, and the smaller step only for the shifted control. The Adam reference uses the original wiki training loop at scale 0.001 and cutoff 0.1. It uses the same fixed directions for counting as the gradient-flow runs.
- `initial_near` and `near` count units within cosine 0.99 of one of the eight directions at the start and at the cutoff. `occupied` counts directions containing at least four units. `minimum_count` is the smallest count across the eight. `aligned_to_prediction` counts units near their own predicted direction.
- `top` is the zero-based index of the neuron with the largest norm of its four predictions. `share` divides that norm by the sum of the individual norms. `corner` is the nearest direction to that neuron, numbered 0 through 3 for the inputs in the [sample](../../wiki/assumptions/Tetrahedral%20inputs%20with%20unit%20labels.md) and 4 through 7 for their negatives. If shares nearly tie, check both step sizes before interpreting the index.
- `max_output` is the largest absolute output at the stop. `scaled_time` is elapsed gradient-flow time times the square of the initialization scale. `predicted_time` is the smallest predicted growth time for Gaussian starts or the common time for matched starts. `predicted_first` and `predicted_corner` are the prediction for the leading neuron and its direction in a Gaussian run. Blank fields are inapplicable or unmeasured.

## Screen larger widths

The `gaps` command takes width, first seed and last seed. It reports the two smallest predicted growth times and their difference for each Gaussian start. A small gap identifies a candidate for a closer look at whether multiple neurons grow together. These are predictions from the leading equation. The `sweep` command integrates the coupled network on the CPU.

```sh
cargo run --release --locked -- gaps 100000 1 4
```

On a machine with an NVIDIA GPU, matching drivers and the CUDA toolkit, add `--features cuda` to compute the integrals in parallel with CubeCL. The kernel uses double precision and one thread per neuron. Select one available GPU with `CUDA_VISIBLE_DEVICES`. The test compares the kernel with CPU quadrature, including the last partial group of threads.

```sh
CUDA_VISIBLE_DEVICES=0 cargo test --release --locked --features cuda
CUDA_VISIBLE_DEVICES=0 cargo run --release --locked --features cuda -- gaps 100000 1 4
```

## Compare contributions at a prescribed time

From the repository root, `cargo run --release --locked -- reproduce neuron-competition` runs the two-neuron comparison. For the raw rows of that experiment and a separate sweep over ordinary Gaussian starts, run these commands from this directory.

```sh
cargo run --release --locked -- pairs 41 48 > pairs.csv
for width in 4 16 64 256
do
    cargo run --release --locked -- widths "$width" 49 80 > "width-$width.csv"
done
```

Both commands integrate the coupled network on the CPU. A contribution is the Euclidean norm of a neuron's four predictions. Its share divides this by the sum of all contributions. The effective count is the reciprocal of the sum of squared shares. The observation time in units of training time times `scale²` is the earliest predicted growth time minus `scale`. There is no output threshold in this comparison.

- `pairs` rescales each draw to set the growth times to 1 and 1 + `gap` × `scale`. Here `gap` is the separation **divided by the scale**. Each seed gives five gaps at three scales with two step sizes. `ratio` divides the second contribution by the first. Its prediction is 1/(1 + `gap`)². `scaled_first_norm` divides the first contribution by `scale²`, with predicted limit √61/8. `predicted_count` and `count` compare the prediction to the measured effective count.
- `widths` leaves the Gaussian draws unadjusted before multiplying by `scale`. Here `first_time` is the minimum growth time and `gap` is the **unscaled** difference between the two smallest growth times, as for `gaps`. To compute `predicted_count`, use every neuron's growth time. Subtract `first_time`, divide by `scale`, add one and take the inverse square. Apply the effective count formula to those values. Compare with `observed_count` from integrating the network. The program requires the first growth time to exceed the scale so the observation lies after initialization.

The two commands use disjoint seed ranges in this example. Within a command the same seed reuses the same directions across scales. Wider networks start with the same sequence of draws as narrower ones. Treat the seed as the replication unit. The [inverse square law](../../wiki/results/Neuron%20contributions%20on%20the%20tetrahedron%20follow%20an%20inverse%20square%20law%20near%20the%20first%20growth%20time.md) takes the small-scale limit at fixed width. The width sweep explores how accurate that estimate is at finite scales.

## Distinguish cancellation from competition as width grows

From the repository root, `cargo run --release --locked -- reproduce neuron-width-transition` checks two small samples against the [finite measurements](../../wiki/results/Slower%20neurons%20cancel%20at%20least%2045%20per%20cent%20of%20their%20total%20prediction%20norm%20on%20the%20tetrahedron.md). The larger runs below are exploratory. From this directory, run

```sh
cargo build --release --locked
for width in 512 2048 8192 32768
do
    target/release/condensation gaps "$width" 1001 3048 > "gaps-$width.csv"
    target/release/condensation transition "$width" 81 112 > "transition-$width.csv"
done
for width in 2048 8192 32768
do
    target/release/condensation crossings "$width" 121 136 > "crossings-$width.csv"
done
```

Each row uses the same Gaussian generator as `widths`. Within each command, the seed identifies a draw and larger widths extend the same draw. Compare settings for the same seed, and count seeds when reporting sample sizes. The three commands use disjoint seed ranges here. The new commands integrate the full coupled system on the CPU.

### Which gap matters?

In `gaps`, multiply the absolute gap by c log²(m), with c = 2/√3 and natural logarithms. The [spacing lemma](../../wiki/results/The%20gap%20between%20the%20first%20two%20Gaussian%20growth%20times%20on%20the%20tetrahedron%20has%20an%20exponential%20limit.md) predicts an exponential limit of mean one for this statistic. Multiplying the earliest growth time by c log(m) gives a quantity predicted to converge to one. These tests use only the starting weights.

### What do the slower units contribute?

`transition` sets `mass` = m ε² to 0.01 and 0.04, with `scale` = ε. As for `widths`, stop at scaled time `first_time` − ε and report the unscaled difference `gap` between the two earliest times. The leader is the unit with the smallest predicted growth time. All prediction measurements below divide by ε².

- `leader` is the norm of the leader's four predictions. `others` sums the norms of all remaining units. `largest_other` takes their maximum.
- `net` is the norm after summing the other units' prediction vectors with their signs. Divide by `others` to measure cancellation. A ratio near zero means strong cancellation. `others_mean` is the signed average of the combined prediction over the four inputs. The [width theorem](../../wiki/results/Width%20changes%20the%20effective%20count%20before%20it%20changes%20the%20first%20prediction%20on%20the%20tetrahedron.md) predicts that `others_mean` × log(m) / (4 c × `mass`) tends to one in probability.
- `effective` uses the individual norms of **all** units. Equal predictions from several units count separately.

### Which units set the first threshold crossing?

`crossings` sets `kappa` = 4 c m ε² / log(m) to 0.25, 1 and 2 and stops at the first maximum absolute training prediction of ε². The [first crossing corollary](../../wiki/results/The%20first%20prediction%20on%20the%20tetrahedron%20switches%20from%20one%20neuron%20to%20the%20sum%20of%20many.md) gives predictions in the limit of increasing width.

- `initial` is the maximum absolute network prediction at initialization divided by ε². A value of at least one marks a run already at or above threshold. The program returns its initial measurements with time zero. Count these cases separately.
- `time_ratio` is training time multiplied by c log(m) ε². Its predicted limit is 1 / max(1, `kappa`).
- `largest` is the largest absolute individual prediction over all units and inputs divided by ε². Its predicted limit is max(1 − `kappa`, 0). This ratio may exceed one at finite width because other units can cancel it.
- `smallest_output` is the smallest signed network prediction over the inputs divided by ε². For `kappa` at least one its predicted limit is one.

For a summary, take the median of each quantity at each width and setting, averaging the central two values for an even sample. Compute ratios for each run before taking the median. The theory gives convergence in probability without a finite-width accuracy guarantee.

## Which neuron grows second?

Run `cargo run --release --locked -- reproduce neuron-second-feature` at the repository root for the wiki comparison at scales 0.03, 0.10 and 0.15. For the paired sweep and a loss trace, run these commands in this directory.

```sh
cargo run --release --locked -- sequence 8 201 232 > second-8.csv
cargo run --release --locked -- sequence 12 301 364 > second-12.csv
cargo run --release --locked -- trace 8 210 0.01 > trace-210.csv
```

The [forecast](../../wiki/definitions/Residual%20growth%20time%20on%20tetrahedral%20inputs.md) uses the starting weights alone. The coupled solver uses the true residuals throughout. For each seed, `sequence` reports scales 0.15, 0.10, 0.03, 0.01 and 0.005 with step factor 0.30 and repeats all except 0.005 with factor 0.15. Treat each seed as one start.

Each triple gives scaled time (physical time times scale squared), neuron and vertex. Indices start at zero. The forecast triples are the first arrival, the original runner-up and the earliest survivor after updating the residual. The two measured triples are the first crossings of loss 0.45 and 49/122 − 0.01. At each crossing take the neuron of largest prediction norm, leaving out the observed first neuron at the second crossing. Its vertex is where its signed prediction is largest. `trace WIDTH SEED SCALE` exports the full solver's loss at the start and each accepted step up to the second crossing.

For instance at seed 210, width eight and scale 0.01, the runner-up favors the same vertex as the first neuron and predicts time 0.1922. Updating the residual picks neuron 0 at vertex 0 and predicts 0.9027. The coupled solver finds that pair at 0.9026. The [theorem](../../wiki/results/The%20first%20residual%20predicts%20the%20second%20loss%20drop%20on%20the%20tetrahedron.md) gives a small-scale limit under separation conditions and leaves open which fixed loss decreases it covers.

These commands target small starts with distinct first growth times and a finite second arrival. The forecast approximates divergence by reaching norm 1024. The forecast and measurement require the second event by scaled time four. Training has a limit of 20 million accepted steps. An out-of-range run fails visibly.

## Predict all four loss drops

The [recursion](../../wiki/definitions/Successive%20growth%20times%20on%20tetrahedral%20inputs.md) keeps the surviving neurons where their leading equations put them at each arrival. After the first switch the residual on the first peak is 7/61 and on the other three it is 63/61. After two and three arrivals use zero on each covered vertex and one on the others. See the [theorem](../../wiki/results/Successive%20residuals%20predict%20all%20four%20loss%20drops%20on%20the%20tetrahedron.md) for the fixed-width assumptions, the limiting loss levels and the case of an infinite wait.

Run `cargo run --release --locked -- reproduce neuron-recursive-growth` at the repository root for the eight-seed comparison. For the larger paired study run the following from this directory.

```sh
cargo build --release --locked
for scale in 0.02 0.03 0.05 0.10; do
  target/release/condensation recursive 12 401 464 "$scale" 0.60 > "four-$scale.csv"
done
for scale in 0.02 0.03 0.05 0.10; do
  target/release/condensation recursive 12 401 464 "$scale" 0.30 > "fine-$scale.csv"
done
target/release/condensation trajectory 12 402 0.03 0.60 > loss-402.csv
```

- `recursive WIDTH FIRST_SEED LAST_SEED SCALE STEP` prints four rows per seed. Each row gives the stage (1 through 4), followed by predicted and measured triples of scaled time, neuron and peak vertex. Neuron and vertex indices start at zero. The sole input to the forecast is the unscaled Gaussian draw. Use a width of at least four and a small enough scale to start above loss 0.45.
- The coupled integration measures first crossings of 0.45, 49/122 − 0.01, 0.24 and 0.115 in that order. At each one choose the largest individual prediction norm excluding all earlier **observed** neurons. Its largest signed prediction sets the peak. A vertex may repeat in the observations. A wrong choice can therefore affect later scores. A sequence hit requires all four neuron and vertex pairs in order.
- Both calculations stop at scaled time 12. A blank triple means an event was absent by the time limit. The initial limit of three was extended to include late arrivals. Growth at stages two and three is estimated by a rescaled norm of 1024. For the final stage use the [single-vertex formula](../../wiki/results/The%20last%20two%20growth%20equations%20on%20the%20tetrahedron%20select%20uncovered%20vertices.md). Unresolved numerical ties and training runs exceeding 20 million steps can stop the program.
- `trajectory WIDTH SEED SCALE STEP` prints scaled time and loss at initialization and after every accepted training step. It continues past the fourth measurement to loss 0.001 or the time limit. The step factor affects only the training integration. A seed is reused across step factors and scales, so the sweep has 64 starts.

## Deform the inputs and change the labels

The [first residual](../../wiki/definitions/Residual%20growth%20on%20a%20deformed%20tetrahedron.md) depends on the first vertex and labels for centered inputs. The growth field uses the actual vectors at every stage. The [theorem](../../wiki/results/Successive%20loss%20drops%20on%20a%20deformed%20tetrahedron%20follow%20the%20residuals.md) is local. No numerical neighborhood is certified for the following sweep.

Run `cargo run --release --locked -- reproduce neuron-deformed-tetrahedron` at the repository root for the wiki test. From this directory the paired sweep uses the same 32 width-12 Gaussian starts throughout.

```sh
cargo build --release --locked
for case in regular shape labels both shift; do
  for scale in 0.08 0.05 0.03; do
    target/release/condensation geometry "$case" 605 636 "$scale" 0.6 > "$case-$scale.csv"
  done
  for scale in 0.05 0.03; do
    target/release/condensation geometry "$case" 605 636 "$scale" 0.3 > "$case-$scale-fine.csv"
  done
done
```

The four regular vertices are the sign triples +++, +--, -+-, --+ divided by √3. The linear map has rows (1.07, 0.04, 0), (0, 0.96, −0.03), (0, 0, 0.98).

| Case | Inputs | Labels |
| --- | --- | --- |
| regular | Regular | All one |
| shape | Linear map | All one |
| labels | Regular | (1.09, 0.93, 1.04, 0.94) |
| both | Linear map | As in labels |
| shift | Add 0.12 times the first regular vertex to every input before the linear map | As in labels |

Each row gives the stage and four triples of scaled time, neuron and vertex, with zero-based indices. The observed triple comes from training both layers. At loss levels 0.46, 0.33, 0.19 and 0.06, take the greatest prediction norm among neurons still unselected by the observations. The peak is its greatest signed prediction. This can repeat a vertex. On the first row the optional snapshot records the four residuals 0.08 scaled units after the first observation, if still before the second. The step factor controls only training.

All forecasts use the actual inputs and initial residual. `regular` in column names uses the unit-label updates after each switch. `centered` uses the first scalar root and later masks with the actual labels. `weighted` agrees with `centered` except on translated data, where the linear relation among the inputs has coefficients ω = (0.64, 1.12, 1.12, 1.12). For that exploratory forecast only, impose Σ ωᵢ uᵢ = ωⱼ over the other vertices after peak j, and multiply the right side of the first root equation by ωᵢ/ωⱼ. These are the stationarity equations for the cubic single-neuron fit with this weighted constraint. The centered training proof does not cover the translation.

Forecasts approximate divergence by norm 1024. A blank triple denotes no event recorded by scaled time 12. The forecast also stops updating if its peak repeats. Count only four matching, present neuron and vertex pairs as a complete success. Compare timing errors over the same available events for both rules being compared. Unresolved ties and integration exceeding 100 million steps abort the command.

For the focused follow-up, run the command below at scales 0.02, 0.015 and 0.01 on `both` seeds 610, 612, 614 and 633, `labels` seeds 612 and 633, and `shape` seed 610. These runs revisit exceptions in the sweep.

```sh
target/release/condensation geometry both 614 614 0.01 0.6
```

## Transfer beyond the tetrahedron

The [growth equations](../../wiki/definitions/Residual%20growth%20times%20on%20finite%20samples.md) work on a sample of any size. They require a proposed residual to forecast a second neuron. The [paired experiment](../../wiki/results/Forecasting%20the%20first%20two%20neurons%20on%20random%20clouds%20clusters%20and%20parity%20data.md) compares five choices. At the repository root, run `cargo run --release --locked -- reproduce neuron-finite-samples` for the small check and `cargo test --locked -p dlt-experiments inverse_scale_clock -- --nocapture` for the intermediate delay on two orthogonal inputs.

For the full paired study, run the following from this directory. Each command writes one header and one row per seed.

```sh
cargo build --locked --release
for first in 705 737; do
  for case in random clusters parity; do
    for activation in tanh cubic; do
      for n in 8 16 32; do
        for scale in 0.08 0.04 0.02; do
          target/release/condensation clouds "$case" "$activation" "$n" "$first" "$((first+31))" "$scale" 0.6 > "$first-$case-$activation-$n-$scale.csv"
        done
        target/release/condensation clouds "$case" "$activation" "$n" "$first" "$((first+31))" 0.04 0.3 > "$first-$case-$activation-$n-fine.csv"
      done
    done
  done
done
```

- `clouds DATA ACTIVATION N FIRST_SEED LAST_SEED SCALE STEP` uses width eight, three-dimensional unit inputs and scalar targets. The same seed gives the same Gaussian starting weights and the same nested samples across sizes. The random-sign and parity cases share the input cloud. Clusters cycle through the three positive axes and the normalized all-ones vector, add independent Gaussian noise of standard deviation 0.15 and normalize. Labels cycle through 1, 1, 1, −1. The activations `tanh` and `cubic` are z² tanh(z) and z³.
- Pilot seeds 701–704 precede the first series 705–736. After examining failures in that series, the second series 737–768 tests the additional original-weight fit on fresh seeds. Running this code on the first series also computes that additional forecast, which is retrospective there. The first and second series each have 32 distinct starts. Counts across sizes, activations, scales and numerical settings are paired.
- The first two distinct neurons crossing individual root mean square prediction 0.05 give the observed identities (indexed from zero). All times are absolute scaled times from initialization. A blank pair means no event by scaled time six. Score both identity matches jointly and count any missing event as incomplete. `loss_at_stop` is the full training loss at the second event or time limit.
- `forecast_first` is common to all methods. `fit` uses the residual after fitting the winner alone for 512 physical time units from norm 0.4 along the predicted direction. `runner` keeps the initial labels as residual. `reset` uses the isolated fit but restarts survivors at their original vectors. `projection` subtracts the least-squares projection onto the first cubic feature. `retained` instead fits the winner alone from its actual initial weights, stopping SCALE^(−3/2) physical time after the first accepted step reaching the threshold. It changes both starting point and fit duration. The isolated calculation does not add time to the forecast.
- The first and second cosines use 256 new unit directions, the predicted cubic profile including the output sign, and the individual contribution at the measured crossing. The last cosine uses the retained forecast for the second neuron. Compare functions even on identity misses. These probes have no labels.
- STEP controls the coupled training integration. At 0.6 the growth step factor is 0.04, the divergence cutoff is norm 1024 and the isolated-fit step factor is 0.4. STEP below 0.5 halves the two auxiliary factors and doubles the cutoff. A refinement changes all three integrations together. Growth has to be numerically separated, and training must start below the threshold. Unresolved ties and integration step limits fail visibly.

## Predicting test loss at the first two crossings

The outcome for a growing neuron is half mean squared loss with the neuron removed minus loss with it present at the same checkpoint. Positive means helpful. This is an instantaneous contribution. It says nothing about retraining without the neuron. The comparison uses the label distribution on new points and a separate finite test set.

### Evaluation plan

Use the width-eight cubic network, unit sphere in three dimensions, Gaussian starts and first two distinct individual prediction RMS crossings of 0.05 from the preceding experiment. Inputs are uniform on the sphere. The label is the sign of the product of the three coordinates times an independent sign of mean 0, 0.5 or 1 in `random`, `noisy` and `parity`. The deliberate mismatch `rotated` has deterministic labels given by the sign of (x₁² − x₂²)x₃. It is scored separately. Neither the label law identifier nor its true noise level is passed to the forecast.

- Reserve seeds 8197–8200 for development and 8201–8264 for evaluation. Reuse a seed's inputs, sign draws and start across sizes and tasks. Sizes are 16, 64 and 128. Primary scale 0.04, step factor 0.6. Repeat at scale 0.02 and refine scale 0.04 with step factor 0.3. There are 64 evaluation starts. Repeated conditions are paired.
- Forecast the first two contributions from the unscaled cubic growth equations, using the previous experiment's isolated fit from the first neuron's original weights for the second residual. Use the predicted signed cubic profile normalized to training RMS 0.05. The predicted background is zero at the first crossing and the isolated fit at the second.
- Predict a positive gain when the training estimate of the mean label times axis parity, multiplied by the exact axis-parity correlation of the predicted feature, exceeds its population half squared norm plus its population inner product with the predicted background. Controls use the training gain of the forecast, always predict helpful, set the label correlation to zero, or use another initialization on the same data. A diagnostic uses the true label moment on the forecast. Another uses the estimated label moment on the actual checkpoint. These last two have extra information.
- Score sign agreement against exact population gains at observed crossings, counting all paired events, including wrong neuron identities. Report missing predictions and missing observations separately, plus an all-slots score that requires both events present for a given slot. Score each stage, task and size as well as the aggregate. Include balanced accuracy where both signs occur. Record the absolute gain error and whether the actual neuron identity was correct.
- Cross-check the population calculation on 16,384 independent labelled test examples per run. Use a simultaneous 95% interval for the single unknown parity coefficient per training sample to examine sign certificates at the actual checkpoints. The interval alone does not certify a forecast before training. Its coverage assumptions exclude the rotated task.

### Follow-up after the rotation failure

The first sweep exposed failure of the known-axis rule on rotated parity. Before running another sweep, fix a replacement and a separate evaluation block. Keep the third axis known. Estimate the sine and cosine coefficients from the training means of the label times the sign of the third coordinate times (sin 2φ, cos 2φ), multiplied by π/2, with φ the azimuth. Use their dot product with the candidate's ordinary and 45-degree parity moments. Keep the cost and all growth calculations unchanged. Use a simultaneous 95% two-coordinate bound at the checkpoints.

Use fresh seeds 8301–8364 at the primary settings for all three sample sizes, the same four tasks and an additional intermediate angle of π/8 (`oblique`). Reuse starts across tasks. Compare this rule with the original forecast and training gain on each task and in each stage, scoring the same outcomes. Count sign certificates and errors separately. The new comparison is a follow-up to the original stress test. It assumes the plane of the rotation is known.

### Weak signal check

Both noiseless rotations in the follow-up have very few harmful neurons. To test discrimination, add a separate `weak` case with the 45-degree rotation and an independent sign of mean 0.25, with seeds 8401–8464 and the same three sizes. Use scale 0.04 and steps 0.6 and 0.3. Compare the axis and planar rules against the training proxy, zero correlation, always helpful, and the true-moment diagnostic. Report sign accuracy, sensitivity to each sign and balanced accuracy. Keep all three studies separate.

### Reproduction and columns

From the repository root, run the fixed 32-start weak-signal subset and then the full weak-signal block at one size with

```sh
cargo run --release --locked -- reproduce neuron-test-effect
cargo run --release --locked --manifest-path research/condensation/Cargo.toml -- transfer weak 64 8401 8464 0.04 0.6 > weak64.csv
```

The arguments after `transfer` are task, sample size, first and last seed inclusive, initialization scale and step factor. The three blocks above give the complete grid. Each seed has two rows, in order. Missing forecasts or crossings through scaled time six give empty fields. A smaller step factor below 0.5 also refines the forecast and fit as for `clouds`.

- The repository generator draws eight Gaussian four-vectors at the given seed, with output weight first. Add 10000 for normalized Gaussian inputs, 20000 for label uniforms, 40000 for the other initialization, 50000 and 60000 for the test inputs and uniforms. An independent sign of mean β is positive when its uniform is below (1 + β)/2. The predictors see the sample and weights only. Training and testing share no draws.
- `beta_hat` is the estimated axis parity coefficient. `sine` and `cosine` are the planar estimates. `predicted_unit` and `observed_unit` are zero-based indices, and `time` is the observed scaled time. The axis, training, zero-correlation, true-moment and other-start scores are `forecast`, `train_proxy`, `zero`, `oracle` and `shadow`. The two-moment score is `planar`. All use the same forecast construction, except that `shadow` reruns it with the other start.
- `population`, `test` and `train_actual` are gains of the observed neuron against all other neurons on the law, test set and training set. `checkpoint`, `lower`, `upper` and their planar counterparts use the actual weights and estimated coefficients. Only the planar intervals cover the rotated family by design. Each interval procedure is simultaneous for one sample. It does not cover all experiments jointly.
- Use strict positivity to predict help. Divide correct signs by pairs for paired accuracy or by all slots for the all-slots score. Compare another start on the common pairs where its prediction exists. Balanced accuracy averages the two conditional success rates when both signs occur. A missing field never counts as a zero gain. The planar columns for seeds 8201–8264 are retrospective.

## Selection bias at the first crossing

### Evaluation plan

Freeze this comparison before inspecting the evaluation seeds. Does rescoring on points excluded from selection reduce the gap between the apparent and actual gain of the first growing feature? Can it identify the sign for an individual run? These are separate questions.

Keep the width-eight cubic network, unit sphere, individual training RMS threshold 0.05 and scaled horizon six from the preceding experiment. Only the first event is used. Take the leading equation's first predicted profile and rescale its output weight to that RMS on the data used to select it, against zero background. Use the zero function if there is no predicted event. For each split, reuse the same unscaled initial weights, rerun the entire race, and normalize on the retained points alone. The winner can change.

- Primary correction. Delete each example once. Evaluate the new winner's half squared loss gain on the omitted example. Average over all deletions, including zeros for absent winners. The estimator receives no task, input law, noise level or test data.
- Controls. Evaluate the full predicted winner on its own training set, always predict help, always predict harm, and swap the first and second halves as two equal folds. As a diagnostic keep the full-data winner's index when rerunning the deletions. This last control has seen the omitted point through that index.
- Evaluate the analytic population gain of the full predicted feature, the average population gain of the deleted fits, and the observed full network's ablation gain at its first crossing. The diagnostic with population information is unavailable to the forecaster. Record the fraction of deletions that change the chosen index or event status.
- Primary measure of optimism is the mean signed error for the full predicted feature over all runs in each condition, including zero for a missing prediction. Split the error into the effect of evaluating on excluded points and the difference between the deleted and full population gains. Report mean absolute error as well. For observed crossings score signs on all pairs with a full prediction and observation, even if the indices differ. Use strict positivity, list missing events and report accuracy, both conditional hit rates and balanced accuracy where defined. Group comparisons by seed. Report stability separately for runs with at most 10% index or status changes and the rest.
- Use seeds 8501–8564 for evaluation and 8497–8500 for development. Reuse starts and input streams across conditions. Test random, weak rotated and clean axis parity from the earlier experiment plus a noisy linear threshold, the sign of x₁ − 2x₂ + 3x₃ times an independent sign of mean 0.25. Use 16, 64 and 128 examples, scale 0.04, step factor 0.6. Repeat the 64-example comparisons at step factor 0.3. The fixed wiki reproduction uses the first 16 evaluation seeds at size 64 for random and weak rotated labels, primary step.

### Follow-up after observing unstable deletions

The deletion correction was close to centered overall but made larger absolute errors in the group with frequent winner changes. A single half split also had smaller absolute error overall. Before evaluating fresh seeds 8601–8664, fix a follow-up. Draw 32 random half splits per run, run the competition in both directions for each split and average their validation scores. Use the repository generator at seed plus 70000, with a fresh Fisher–Yates permutation of the original order for each split. Compare the mean with its first random split, the original ordered split, leave-one-out, and the full-data training score. Use the same four tasks and three sizes at step 0.6. Report root mean squared error for the full predicted feature, the shift in population gains from training on half the points, and the same sign and stability measures. Averaging addresses variability due to partition choice. It does not change the expected training size. Use the first 16 seeds at size 64 on random and weak labels for a second fixed reproduction.

### Running the selection experiment

```sh
cargo run --release --locked -- reproduce neuron-selection-bias
cargo run --release --locked --manifest-path research/condensation/Cargo.toml -- selection weak 64 8501 8564 0.6
```

Arguments after `selection` are task (`random`, `weak`, `parity` or `linear`), even sample size, first and last seed inclusive and step factor. Use the same training and data streams as for `transfer`. The linear task has positive noise sign below a uniform cutoff of 0.625. With unit teacher direction u and input weight w, put t = u · w. Its label correlation with a cubic feature of output weight a is a t (3 ‖w‖² − t²) / 32. To see this, condition on the uniform coordinate along u. The perpendicular projection has zero conditional mean and third moment. Its conditional second moment is half the remaining squared radius times the squared perpendicular weight norm. Expanding the cube and integrating the axial coordinate gives the formula including the noise sign mean.

Each row describes one start and sample. The CLI computes all scores in both blocks. The repeated-split columns for seeds 8501–8564 are retrospective.

- `predicted` and `observed` give zero-based indices with blanks for missing events. `population` and `train_actual` evaluate the actual crossing neuron against all the others on the law and the training set.
- `training`, `loo`, `fixed_index` and `half` are the full-data empirical score, deletion score, index-leaking diagnostic and ordered half split. `switches` and `absent` count changed selections and missing forecasts among the deletions. A change from a missing event to an index or the reverse is a switch.
- `proxy_population` and `deleted_population` are the analytic full forecast gain and mean analytic gain of its deletion fits. Subtract the former from a score to measure signed error. For leave-one-out this equals the score minus the latter plus the latter minus the former.
- `first_split` and `repeated` are the first random split and the average of 32. `half_population` is the mean population gain of the 64 half fits. `split_variance` is the sample variance of the 32 scores with divisor 31.
- For a diagnostic with the parity family and rotation plane supplied, use `transfer weak` at the same settings with scale 0.04 and compare its first-stage `planar` column to the same observed gains. This additional comparison was chosen after looking at the follow-up.

## A sample threshold for learning a hidden signed feature

### Evaluation plan

Record this grid before running the evaluation seeds. The question is how many independent examples suffice to recover more than half the available reduction in population half squared loss, relative to predicting zero. With a regression function of constant magnitude β this means squared distance to that function strictly below β²/2. Predict a transition at n* = log(2M)/I, where I = ((1+β) log(1+β) + (1−β) log(1−β))/2 in natural units. Compare with finite binomial bounds as well as the asymptotic scale. The location n* is not a proposed exact median.

- Use independent uniform sign coordinates. Choose an unknown feature uniformly among the M = d + binom(d,3) products of one or three distinct coordinates. Choose a hidden overall sign fairly. The label is the signed feature times a fresh independent sign of mean β. The learner receives no support, sign or noise level. The third moment method knows the Boolean coordinates and uses the products that appear in that tensor. Predict with the feature of largest absolute empirical label correlation times that signed empirical coefficient. Break ties in enumeration order. Record strict wins, ties, signed identification and recovery of more than half the available gain.
- Evaluate dimensions 8, 16, 32, 64, 128 and 256, β in 0.25, 0.5 and 0.75, and nearest positive integer sample counts at 0.25, 0.5, 0.75, 1, 1.25, 1.5, 2 and 3 times n*. Use 1024 runs per cell with seeds 9001–10024. Reuse each seed across conditions. Use development seeds below 9001 for implementation checks. Check the GPU scorer against the CPU including ties and partial words. The fixed CPU reproduction uses d = 16, β = 0.5, the first 256 evaluation seeds and multiples 0.5, 1 and 2.
- Separately test d = 8, β = 0.5, with the first 64 evaluation seeds and multiples 0.5, 1, 2 and 4. Apply a hidden random orthogonal map to both training and test inputs. Recover the coordinate lines from observed edges without labels. With seven independent lines, complete the basis. Predict zero if reconstruction fails. Record basis recovery, and compare searches through the third moment and through all nonconstant Boolean products after reconstruction. The second search has no supplied degree. Neither reconstruction nor search uses the unseen vertices. Compute test quantities by averaging over all 256 vertices.
- On the same rotated samples train untied bias-free two-layer cubic and ReLU networks with widths 8 and 64. Divide inner products by √d and the output sum by √width. Start hidden entries as independent standard normals and output weights at zero. Train both layers on half mean squared loss with full-batch gradient descent. Use step 0.5 divided by one plus the sample mean squared norm of the prediction gradient, halving until the loss is nonincreasing. Compare 128 and 1024 updates. Use all starts, without selecting a stopping time on test loss. Record training loss, exact population gain, the fraction of available gain recovered, and the count above one half. These are tests of particular training budgets.
- Compare on the same examples by seed. Conditions sharing starts are dependent. Distinguish the proof for the feature search, the extra samples for learning the coordinates, and the behavior of ordinary gradient descent.

### Follow-up on expressivity and training

The initial comparison exposed a structural problem with bias-free ReLU. Its odd part is linear, so it cannot correlate with a triple on this symmetric input law. Keep those runs as a negative control. On new seeds 11001–11064, repeat the rotated comparison at width 64, multiples 4 and 16, with cubic, bias-free ReLU and ReLU with trainable hidden biases starting at zero. Include the bias derivatives in the step calculation. Keep both predetermined checkpoints. Split results by the true degree. As a positive control, compile the feature chosen after coordinate recovery by the degree-one-or-three search into a cubic network and a biased ReLU network. Check the resulting predictions against the product on all vertices. This comparison was specified after observing the original network results.

### Reproduce the threshold studies

From the repository root, run

```sh
cargo run --release --locked -- reproduce hidden-feature-threshold
cd research/condensation
cargo run --release --locked -- threshold 16 9001 9256
cargo run --release --locked -- rotated 9001 9064
cargo run --release --locked -- bias 11001 11064
```

The last two arguments are the first and last seed, inclusive. A threshold call takes one dimension from 3 through 256 and up to 4096 seeds. It runs the full grid of noise levels and sample multiples. For the large sweep, repeat with dimensions 8, 16, 32, 64, 128 and 256. The optional CUDA build scores the same data with integer XOR and population counts. CPU scoring is sufficient for the wiki subset. On a CUDA machine the large sweep can be split across two available devices. For example, in two shells using device indices 0 and 1, after `cargo build --release --locked --features cuda`, run

```sh
CUDA_VISIBLE_DEVICES=0 target/release/condensation threshold 256 9001 9512 > part-a.csv
CUDA_VISIBLE_DEVICES=1 target/release/condensation threshold 256 9513 10024 > part-b.csv
```

The GPU checks its first sample against a CPU scan in every cell. The CUDA tests cover strided supports, ties and partially occupied words. The network runs use CPU code with or without the CUDA feature.

**Streams.** Enumerate singletons first and then triples lexicographically, zero based. At seed plus 10000 choose the support by rounding a uniform times M down, then take the positive sign below one half. For each block of 32 inputs take one uniform per coordinate at seed plus 20000. Take the integer part of the uniform times 2³² and use successive bits from the low end for the signs, with one meaning negative. Ignore unused bits in the last block. Flip the signed label for uniforms at least (1+β)/2 in a separate stream at seed plus 30000. Restart streams per condition.

**Threshold columns.** The sample count `n` is rounded from `multiple` times `nstar`. The chosen support and sign are `target` and `target_sign`. The first maximum in enumeration order gives `winner` and its signed empirical `coefficient`. The number of unsigned supports attaining the maximum absolute correlation is `ties`. Correct sign and index give `identified`, and a unique correct winner gives `strict`. The fraction `gain` is (2ab − a²)/β², with a the empirical coefficient and b the true signed coefficient on that support, zero for a wrong support. `success` requires gain strictly above 0.5. `lower` and `upper` are the finite binomial bounds from the theorem, evaluated by adjacent probability ratios from the mode. They bound the success probability and do not enclose every finite frequency.

**Rotated inputs.** Use standard Gaussian columns at seed plus 40000, subtract projections on all preceding normalized columns twice and normalize. Recover axes by the edge rule in the wiki experiment. The rotated scans enumerate increasing integer masks, coordinate zero in the low bit. `basis` records finding seven lines and completing the last line. The fractions `known_gain`, `third_gain` and `all_gain` use supplied axes, recovered axes with degrees one and three, and recovered axes with all nonconstant products, respectively. The latter two use zero on recovery failure. `construction_error` checks both explicit network constructions on all vertices for the degree-restricted fit. `degree` gives the hidden target degree for evaluation only.

**Training columns.** Each row describes one of two checkpoints of a dense network. Use standard Gaussian incoming weights from the unmodified seed, in hidden-unit order. Reuse prefixes across widths. Neither inputs nor targets are centered. For biased ReLU add the bias after scaling the inner product. At zero use rectifier derivative zero. `backtracks` counts cumulative step halvings and `train_loss` is half mean squared error. `population_gain` is β²/2 minus half mean squared distance to the regression function on all vertices. Divide by β²/2 for `recovered`. `success` refers to this trained network. When aggregating, count the feature searches once per sample, since they repeat in each row for that seed and sample size.
