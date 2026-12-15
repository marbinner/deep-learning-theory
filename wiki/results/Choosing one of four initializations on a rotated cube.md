---
type: result
summary: "On four rotated parity tasks the initial training derivatives select the fastest small gain in four ReLU cases and three smooth cases out of four."
rigor: empirical
experiment: rotated-parity-selection
assumes: ["[[Candidate initializations for a rotated triple]]"]
uses: ["[[Cubic correction to the quadratic population drop forecast]]"]
quantity: ["[[Time to a specified drop in population risk]]", "[[Fraction of predictable squared loss recovered]]"]
models: ["[[Sparse parity]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Sparse parity]]", "[[Predicting the learned function from early training]]", "[[Saddle-to-saddle dynamics]]"]
review: draft
---

Choose among four [[Candidate initializations for a rotated triple|zero-output starts]] using the earliest [[Cubic correction to the quadratic population drop forecast|positive continuation]] forecast of a population risk drop $1/(8\sqrt n)$. Compare the actual [[Time to a specified drop in population risk|first crossing times]] at that level and at ten percent of [[Fraction of predictable squared loss recovered|predictable loss recovered]]. Use four tasks, 262144 examples on each, dimension and width eight and $\beta=1/2$.

| Over four tasks | ReLU | Smooth |
| --- | ---: | ---: |
| Selected start fastest at the small level | 4 | 3 |
| Selected start fastest at ten percent | 3 | 3 |
| Selected start's predicted and observed small times within a factor of 1.25 | 4 | 3 |
| Sum of small times for the four selected starts | 1860 | 4453 |
| Sum of ten percent times for the four selected starts | 2912 | 5619 |
| Sum of ten percent times choosing the largest gradient norm | 3767 | 8084 |
| Sum of ten percent times over all sixteen starts | 22999 | 35553 |
| Misses at the small level over all sixteen starts | 0 | 4 |
| Misses at ten percent over all sixteen starts | 0 | 4 |
| Starts with a preactivation sign change before the capped small time | 16 | 16 |

Times count full-batch updates and use 4097 for a miss at the 4096-step horizon. Dividing the sum for all starts by sixteen gives the mean for choosing a uniformly random start on each task. Divide the selection sums by four. These comparisons exclude the cost of making forecasts.

## Method

For task seeds 240101 through 240104 use the repository generator with the following seed offsets.

- At 10000 use consecutive uniforms to choose a triple in lexicographic order and its sign, positive below $1/2$.
- At 20000 draw the masks of negative latent coordinates. For each block of 32 examples draw one uniform for each of the eight coordinates, take the integer part after multiplying by $2^{32}$ and read from low bit to high bit. At 30000 use one further uniform per example to flip the signed product for a draw at least $3/4$.
- At 40000 form an orthonormal basis in order from standard Gaussian vectors by subtracting projections on all earlier vectors twice and normalizing. Map the latent coordinates to this basis. Use the same task and samples for the two activations and all starts.
- At 100000, 110000, 120000 and 130000 generate the four incoming weight arrays, unit by unit and coordinate by coordinate from standard normals. Use step $4/(1+\chi)$ as in the [[Candidate initializations for a rotated triple|setup]].

Use the [[Forecasting a risk drop from the training sample after a bias intervention|reduced affine recurrence]] with the observed inputs and labels. To compute the third directional derivative, expand the prediction at zero readout along a displacement in the forecast at a scalar multiplier $s_0$. Write its first three coefficients as $\zeta_1,\zeta_2,\zeta_3$, multiplying the first, second and third powers of $s_0$. If the readout displacement is $a$ and the changes in preactivation are $v_j(x)$, then

$$\zeta_1(x)=\frac1{\sqrt m}\sum_j a_j\varphi(z_j(x)),\qquad
\zeta_2(x)=\frac1{\sqrt m}\sum_j a_j\varphi'(z_j(x))v_j(x),$$
$$\zeta_3(x)=\frac1{2\sqrt m}\sum_j a_j\varphi''(z_j(x))v_j(x)^2.$$

Average $\zeta_1\zeta_2-y \zeta_3$ over the sample to obtain the cubic coefficient of the half squared loss. For ReLU use zero second derivative on each strict sign region. Resolve ties in either selection rule by lowest start index. For the gradient baseline use the initial norm without the step factor.

> [!notation]
> - $s_0$, $\zeta_1$ — scalar displacement multiplier and first prediction coefficient, with subscripts two and three for the next coefficients.
> - $a$, $v_j$, $z_j$ — readout displacement, preactivation change and scaled input of unit $j$ at the start.

Train all four networks and score the population drop over the 256 vertices against the conditional mean label. Count a selected start as fastest if its time equals the minimum and is uncensored. The factor comparison also requires both times uncensored. Compare each preactivation sign on every vertex against its initial sign. Stop after both crossings or at the horizon. The experiment checks the sums and counts in the table.

## Remarks

Run `cargo run --release --locked -- reproduce rotated-parity-selection`. This is the small reproduction of a larger comparison in `research/emergence`. All ReLU runs leave the initial sign region early. The [[Selecting an initialization from training derivatives on rotated parity|asymptotic selection theorem]] does not guarantee the outcome at this size or at ten percent recovery.
