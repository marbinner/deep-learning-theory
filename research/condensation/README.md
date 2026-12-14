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
