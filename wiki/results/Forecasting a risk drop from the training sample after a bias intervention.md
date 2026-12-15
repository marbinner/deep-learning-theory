---
type: result
summary: "Including the known initial displacement reduces timing error at inverse sample size across three changed starts on a noisy three-bit parity."
rigor: empirical
experiment: parity-forecast-from-training
assumes: ["[[Bias interventions on the four parity rectifiers]]"]
uses: ["[[Quadratic forecast of a population risk drop]]"]
quantity: ["[[Time to a specified drop in population risk]]"]
models: ["[[Sparse parity]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Saddle-to-saddle dynamics]]", "[[Sparse parity]]"]
review: draft
---

With the [[Bias interventions on the four parity rectifiers]], compare [[Quadratic forecast of a population risk drop|three forecasts]] of the [[Time to a specified drop in population risk|first update]] achieving a specified decrease in half mean squared error. Use 64 samples of each size. All actual and forecast crossings occur within 240 updates.

For a drop of $1/(8n)$, the table gives **sums of absolute timing errors** over the three changed starts, 192 runs per size. Including the offset from the zero-bias reference gives the smallest error at both sizes.

| Examples | With offset | Without offset | Training loss |
| ---: | ---: | ---: | ---: |
| 16384 | 119 | 1381 | 1424 |
| 262144 | 14 | 1346 | 1496 |

For a drop of $1/(8\sqrt n)$ these are the sums for the forecast **with** the offset, over 64 runs per cell. At these sizes the error is largest under suppression. Its mean exceeds three updates even at the larger size.

| Examples | Zero | Suppress | Reinforce | Cancel to first order |
| ---: | ---: | ---: | ---: | ---: |
| 16384 | 128 | 397 | 63 | 132 |
| 262144 | 47 | 221 | 23 | 49 |

## Method

Use seeds 220001 through 220064 of the repository generator. For each example use the bits of the integer part of eight times a uniform draw to choose the negative coordinates, then flip the product of the signs when a second uniform draw is below $1/4$. Use prefixes of the two specified sizes and share samples across interventions. Change only the hidden biases as in the [[Bias interventions on the four parity rectifiers|setup]]. The intervention uses knowledge of the law through the factor 16. The forecast receives the resulting initial parameters, the reference, the sample derivatives, the absolute level and the step size.

Evaluate all three forecasts at the actual start with $\eta=4$. For efficiency, write the training Hessian in readout and hidden blocks as

$$\hat J=\begin{pmatrix}F&-C\\-C^\top&0\end{pmatrix}.$$

Here $F$ is the sample second moment of the vector of activations divided by two, and each row of $C$ is the sample mean of the label times the hidden derivative of the corresponding scaled activation. Differentiating the half squared error gives this form because the readout starts at zero. Rows of $C$ have disjoint parameter supports. If $a$ is the readout displacement and $s$ is $C$ times the hidden displacement, the recurrence is exactly

$$a\gets a+\eta(\hat v_a-Fa+s),\qquad s\gets s+\eta CC^\top a,$$

with both right sides evaluated before the update. The unanchored drop is $a^\top s-a^\top Fa/2$. Add $a^\top C\xi_{\mathrm{hid}}$ for the anchored score, or $a^\top\hat v_a$ for the training score.

> [!notation]
> - $F$, $C$ — readout block and negative mixed block of the training Hessian.
> - $a$, $s$ — readout displacement and projected hidden displacement of the forecast.
> - $\hat v_a$, $\xi_{\mathrm{hid}}$ — initial negative sample gradient of the readout and initial hidden offset.

Separately train all parameters by full-batch gradient descent on the same examples with the same step. Evaluate each actual population risk drop by averaging over all eight vertices against half their parity. The label noise variance cancels in the difference. Record the first crossing at each level and code any miss as 241. Sum the absolute differences between forecast and observed times. The experiment checks each sum and the total number of misses.

## Remarks

Run `cargo run --release --locked -- reproduce parity-forecast-from-training`. These finite comparisons do not give a rate of convergence for the [[Predicting a population risk drop from the training gradient and Hessian|asymptotic theorem]]. The larger run with its prespecified comparisons is in `research/emergence`.
