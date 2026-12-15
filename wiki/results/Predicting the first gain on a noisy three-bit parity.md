---
type: result
rigor: empirical
experiment: parity-first-gain
summary: In 64 runs on three-bit parity the projection forecast misses by 69 updates in total at 262144 examples, compared with 245 for the sample count alone.
assumes: ["[[Four rectifiers on a noisy three-bit parity]]"]
quantity: ["[[Time to a specified drop in population risk]]", "[[Fraction of predictable squared loss recovered]]"]
models: ["[[Sparse parity]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Sparse parity]]"]
review: draft
---

For [[Four rectifiers on a noisy three-bit parity]], measure the [[Time to a specified drop in population risk|first update]] recovering at least $1/\sqrt n$ of the [[Fraction of predictable squared loss recovered|available gain]]. The [[Finite samples start feature learning at a population saddle|projection forecast]] uses the actual initial readout gradient. The sample count forecast uses the expected squared projection. The affine forecast retains all the directions of the population Hessian.

All 64 runs cross within 120 updates at each size. Entries are **means in updates**, given as exact sums divided by 64. Each error is absolute before averaging.

| Examples | Observed time | Projection error | Sample count error | Affine error |
| ---: | ---: | ---: | ---: | ---: |
| 1024 | 805/64 | 318/64 | 357/64 | 131/64 |
| 16384 | 1059/64 | 144/64 | 241/64 | 87/64 |
| 262144 | 1421/64 | 69/64 | 245/64 | 48/64 |

## Method

Use repository generator seeds 200001 through 200064. Use prefixes of a single stream within each seed. The first uniform per example times eight, rounded down, encodes the negative coordinates as a bit mask, first coordinate in the low bit. Flip the product if the next uniform is below $1/4$. The masks of the initial weights in order are 0, 3, 5 and 6.

Accumulate the number of examples and sum of labels at each vertex. Divide both by $n$. For each update compute the negative gradient by summing prediction derivatives over the eight vertices, weighted at each by its normalized sum of labels minus its normalized count times the prediction. Apply step 4 to all parameters simultaneously. At each step evaluate the predictor on all eight vertices against the conditional mean. This evaluation plays no part in training.

Use the two formulas of [[Finite samples start feature learning at a population saddle]] for the first two forecasts. For the third let $u_t$ be displacement in the affine approximation, with $u_0=0$. Use the [[A trainable bias exposes an odd target at second order|population Hessian]] $J$ and the fixed initial negative sample gradient $\hat h$. Compute

$$u_{t+1}=(I-4J)u_t+4\hat h,\qquad
\hat G_t^{\mathrm{aff}}=-u_t^\top J u_t/\beta^2.$$

For observations and all forecasts use the first crossing among updates 1 through 120, or 121 when none occurs.

> [!notation]
> - $u_t$, $\hat h$, $\hat G_t^{\mathrm{aff}}$ — displacement in the affine iteration, initial negative sample gradient and predicted gain from the quadratic population risk.

## Remarks

This is a fixed reproducibility subset of the original runs used to diagnose a diagonal-entry error in the first implementation of the forecasts. The corrected Hessian is checked against numerical derivatives. The plan and a separate set of confirmation seeds are in the repository under `research/emergence/`. Neither an early crossing nor the delay seen here determines the final test loss.
