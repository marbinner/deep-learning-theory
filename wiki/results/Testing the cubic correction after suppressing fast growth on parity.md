---
type: result
summary: "Under suppression the sign of the sample mean label predicts many timing errors, but cubic forecasts can miss the level entirely."
rigor: empirical
experiment: parity-cubic-correction
assumes: ["[[Bias interventions on the four parity rectifiers]]"]
uses: ["[[Cubic correction to the quadratic population drop forecast]]"]
quantity: ["[[Time to a specified drop in population risk]]"]
models: ["[[Sparse parity]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Saddle-to-saddle dynamics]]", "[[Sparse parity]]"]
review: draft
---

Under suppression in [[Bias interventions on the four parity rectifiers]], forecast the [[Time to a specified drop in population risk|first update]] achieving a drop $1/(8\sqrt n)$. Compare the [[Quadratic forecast of a population risk drop|anchored quadratic forecast]] and its [[Cubic correction to the quadratic population drop forecast|corrections]] on 64 samples of each size.

The sign of the sample mean label agrees with the sign of quadratic forecast time minus actual time on 59 of 64 runs at 16384 examples and 64 of 64 at 262144. Ties, zeros and misses count as failures. The [[The sign of the constant gradient selects the error direction on parity|asymptotic sign result]] concerns drop errors. It does not imply high sign agreement for integer times under this scoring rule.

Each cell gives **total absolute timing error** over the 64 runs, then the number of forecast misses in parentheses. Every actual crossing occurs within 240 updates.

| Examples | Quadratic | Risk only | Full cubic |
| ---: | ---: | ---: | ---: |
| 16384 | 374 (0) | 1652 (7) | 4949 (23) |
| 262144 | 213 (0) | 139 (0) | 4932 (22) |

After observing misses of the cubic forecast, test the positive continuation on **64 new samples**. Every actual crossing again occurs within 240 updates.

| Examples | Quadratic | Full cubic | Positive continuation |
| ---: | ---: | ---: | ---: |
| 262144 | 223 (0) | 5278 (21) | 51 (0) |

## Method

Use seeds 230001 through 230064 for the first comparison and 231001 through 231064 for the second. Use prefixes at the indicated sizes. Draw the mask of negative coordinates from the integer part of eight times a uniform draw, then flip the parity label for a second uniform draw below $1/4$. Train all parameters with step 4 and the entire fixed sample as in the [[Bias interventions on the four parity rectifiers|setup]]. Average the actual drop over the eight vertices against half their parity. Record first crossings through step 240 and code a miss as 241 in every sum. Use the sample mean label for the sign, summing signed counts before scaling so that an exact tie stays zero.

Use the [[Forecasting a risk drop from the training sample after a bias intervention|reduced affine recurrence]] for every forecast. To reconstruct a hidden displacement for a unit, accumulate the sum of its preceding readout displacements times the learning rate, then multiply by the transpose of its row of the negative mixed Hessian block. This follows from the zero hidden block and the zero initial hidden displacement in that recurrence.

With activation signs held at the actual start, the prediction along scalar multiples of $z_t$ has the form $g(x)s+v(x)s^2$ at displacement $sz_t$. Thus the third directional derivative of the training loss divided by six is exactly the sample mean of $g(x)v(x)$, by expanding the half squared error. Use it in each correction. The population loss is used only to score the actual trajectory.

> [!notation]
> - $z_t$ — displacement in the affine recurrence.
> - $s$, $g$, $v$ — scalar displacement multiplier and linear and quadratic prediction coefficients.

## Remarks

Run `cargo run --release --locked -- reproduce parity-cubic-correction`. The two series have separate plans in `research/emergence`. The second comparison tests one continuation chosen after the first series. Its outcome does not imply a uniform bound on prediction error.
