---
type: result
summary: "Suppressing the fastest directions delays the first small gain relative to reinforcing them in 64 of 64 paired runs at each of two sample sizes."
rigor: empirical
experiment: parity-bias-intervention
assumes: ["[[Bias interventions on the four parity rectifiers]]"]
quantity: ["[[Time to a specified drop in population risk]]", "[[Fraction of predictable squared loss recovered]]"]
models: ["[[Sparse parity]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Sparse parity]]", "[[Saddle-to-saddle dynamics]]"]
review: draft
---

For the [[Bias interventions on the four parity rectifiers]], measure the [[Time to a specified drop in population risk|first update]] recovering [[Fraction of predictable squared loss recovered|fraction]] $1/\sqrt n$ of the available population improvement. Suppression takes longer than reinforcement on all 64 samples of each size. None of the four choices below misses the level within 240 updates. Each entry is the mean time in updates, given as an exact sum divided by 64.

| Examples | Zero | Suppress | Reinforce | Cancel to first order |
| ---: | ---: | ---: | ---: | ---: |
| 16384 | 1074/64 | 2098/64 | 691/64 | 2719/64 |
| 262144 | 1412/64 | 2863/64 | 1037/64 | 4061/64 |

The [[Initial biases select which directions grow at a population saddle|growth forecasts]] have these mean absolute errors in updates.

| Examples | Zero | Suppress | Reinforce |
| ---: | ---: | ---: | ---: |
| 16384 | 128/64 | 696/64 | 125/64 |
| 262144 | 90/64 | 343/64 | 69/64 |

The separate [[Biases can make the empirical gradient exactly zero without changing the initial predictions|exact cancellation]] is available on all 64 samples of each size. The largest absolute initial gradient component after that correction is at most $10^{-12}$ over the two sizes.

## Method

Use repository generator seeds 210001 through 210064. Within each seed use prefixes of the same input and label stream. On each draw, round the first uniform times eight down to get the mask of negative coordinates, first coordinate in the low bit. Flip the product for a second uniform below $1/4$. Use weight masks 0, 3, 5 and 6 in order.

Compute the initial negative readout gradient from the sample at zero biases. Keep the same data and incoming weights for every choice. Use zero initial readout and set the biases by the linked intervention rules. For each update sum prediction derivatives on the eight vertices weighted by the normalized sum of labels there minus the normalized count times the current prediction. The divisor for both is $n$. Update all parameters simultaneously with step 4. Evaluate after each update on the eight vertices against the conditional mean. Use the first crossing among updates 1 through 240 or 241 on failure, also for the three forecasts.

For exact cancellation, check for zero denominators and changed or zero preactivation signs on the eight vertices. Where the construction is valid, evaluate all gradient components at the corrected initialization. This tests the equations without iterating from a rounded stationary point.

## Remarks

The slower direction gives the largest timing errors in this comparison. The [[Canceling the initial force to first order triples the leading delay on three-bit parity|second-order forecast]] for the fourth column of interventions was derived after these runs and is outside the three prespecified forecast comparisons. These are early training measurements.
