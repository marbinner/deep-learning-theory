---
type: result
summary: "In one rotated parity task a frozen rule gets the sign of the final effect of widening right at two sample sizes and greatly overstates the benefit at the larger size."
rigor: empirical
experiment: rotated-parity-width
assumes: ["[[Separate learning rates for the hidden layer and readout on a rotated triple]]", "[[Independent draws of the noisy labels on one training design]]"]
quantity: ["[[Fraction of predictable squared loss recovered]]"]
models: ["[[Sparse parity]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Sparse parity]]", "[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

Compare widths eight and 32 on the same [[A rotated triple with independent label flips|noisy rotated triple]]. The rule below predicts the change in [[Fraction of predictable squared loss recovered|recovery]] after 4096 full-batch updates. Use ReLU, signal strength $\beta=1/2$, dimension eight and the first task from the prospective comparison in `research/emergence/width.md`.

| Wide minus narrow | 1024 examples | 65536 examples |
| --- | ---: | ---: |
| Forecast change in recovery | −0.214375 | 0.576338 |

| Measured on this task | 1024, width 8 | 1024, width 32 | 65536, width 8 | 65536, width 32 |
| --- | ---: | ---: | ---: | ---: |
| Forecast updates to a small gain | 205 | 170 | 3935 | 192 |
| Actual updates to ten percent recovery | 474 | 230 | 1054 | 288 |
| Final recovery | 0.767828 | 0.508708 | 0.989322 | 0.994635 |
| Normalized energy orthogonal to the signal | 0.210906 | 0.480115 | 0.010649 | 0.005363 |

For the smaller sample, replacing noisy labels by their conditional means after update 1024 gives final recovery 0.997715 at width eight and 0.998105 at width 32. Times are exact step counts. Decimal measurements are checked within $10^{-6}$.

The wider network reaches ten percent earlier in both cases. At the smaller size its final disadvantage nearly disappears under the label intervention. At the larger size the predicted advantage is far too large, though it has the right sign.

## Method

Use seed 600101, start zero, label set A and the first 1024 and 65536 examples of the same sample. Generate the task as in [[Choosing one of four initializations on a rotated cube]]. Use seed offsets 10000 for the uniform signed triple, 20000 for the input signs, 30000 for the label flips, 40000 for the orthogonal rotation and 100000 for the Gaussian incoming weights. Use the first eight of the 32 initial hidden weights for the smaller network. All readouts and biases start at zero. Use the equal-step case of [[Separate learning rates for the hidden layer and readout on a rotated triple]], at each width's own step as in [[Candidate initializations for a rotated triple]].

**Prediction.** For each width use the [[Choosing one of four initializations on a rotated cube|positive continuation forecast]] of the first population half squared error drop $1/(8\sqrt n)$, computed from the training sample. Use 4097 for a missed crossing. The forecast time $T$ indexes this table of costs, fixed using earlier runs on different tasks.

| Width | $T<384$ | $384\le T<1024$ | $1024\le T<2048$ | $2048\le T$ |
| --- | ---: | ---: | ---: | ---: |
| 8 | 0.02 | 0.10 | 0.22 | 0.58 |
| 32 | 0 | 0 | 0.005 | 0.18 |

Subtract the cost for width 32 from the cost for width eight, then subtract $80(1-\beta^2)/(n\beta^2)$ for the estimated cost of fitting additional noise. The multiplier 80 is a calibration from earlier data. There is no assumption that a trained network is a linear estimator.

**Scoring.** Measure recovery on the entire population of 256 vertices. Use [[Separating signal recovery from sensitivity to individual labels]] for the orthogonal energy. Use the same sample, predictors and first 1024 updates for the intervention in [[Independent draws of the noisy labels on one training design]]. Starting at update 1025 use the exact conditional mean at each observed training input. This information was unavailable to the forecast.

> [!notation]
> - $T$ — forecast update count for the small drop.

## Remarks

Run `cargo run --release --locked -- reproduce rotated-parity-width`. This is a replay of one task. The comparison holds the update count fixed. The wider network uses four times as many unit updates. [[Widening by copying units can preserve every gradient descent prediction]] explains why changing the width can also change how quickly hidden parameters move.
