---
type: assumption
summary: The objective of the phase retrieval problem is the empirical loss on the amplitudes, the squared difference between the observed amplitude and the amplitude of the estimate, rather than on the labels.
axis: objective
source: "[[wang2021taf]]"
locator: "Section I-A, Eq. (3); Section II-A, Eq. (5)"
models: ["[[Phase retrieval]]"]
review: draft
---

Under [[Phase retrieval (definition)|phase retrieval]], the objective that truncated amplitude flow minimizes is the empirical loss on the **amplitudes**: with the amplitudes $\psi_i = \lvert x_i^\top \theta^\star \rvert$ of the labels $y_i = (x_i^\top \theta^\star)^2$ and an estimate $\theta \in \mathbb{R}^d$,
$$\frac{1}{2n}\sum_{i=1}^{n}\bigl(\psi_i - \lvert x_i^\top \theta \rvert\bigr)^2 ,$$

the average over the $n$ measurements of the squared difference between the observed amplitude and the amplitude of the estimate. This is the amplitude-based loss, and it is not the intensity-based loss, the average of the squared difference between the labels and the squared projections, which is the loss the Wirtinger flow variants minimize; the two are not the same up to a constant factor, since one is a [[Squared loss]] in the amplitudes and the other in the labels. The amplitude-based loss is non-convex and non-differentiable, the modulus of a linear function having no derivative where it vanishes, which is why the algorithm of that result uses a truncated generalized gradient rather than an ordinary gradient.

```quote
An alternative is to consider an amplitude-based loss, in which $\psi_{i}$ is observed instead of $y_{i}$ in AWGN [...]

$$\underset{\bm{z}\in\mathbb{R}^{n}/\mathbb{C}^{n}}{\text{minimize}}~~h(\bm{z}):=\frac{1}{2m}\sum_{i=1}^{m}\big(\psi_{i}-|\langle\bm{a}_{i},\bm{z}\rangle|\big)^{2}.$$

Unfortunately, the presence of quadratic terms in (2) or the modulus in (3) renders the corresponding objective function nonconvex.
```

> [!notation]
> - $\psi_i$ — the amplitude of the $i$-th measurement, $\lvert x_i^\top \theta^\star \rvert$, the square root of the label $y_i$; the source writes `\psi_i`.

## Remarks

- The source writes the signal `x`, the inputs `a_i`, the estimate `z`, the number of measurements `m` and the loss `h`; this note writes them $\theta^\star$, $x_i$, $\theta$, $n$, and states the loss as a formula rather than as a minimization problem, with the average written over $n$ measurements.
- The source's intensity-based loss of Eq. (2) is the least-squares criterion on the labels, which the Wirtinger flow family minimizes; the two losses have the same minimizers in the noiseless case but different landscapes, and the source reports that the amplitude-based refinement outperforms the Wirtinger flow variants under the same initialization (Section I-B and Section IV).
- The loss is one part of the setup of the result: the algorithm of [[Truncated amplitude flow recovers phase retrieval exactly at a sample size proportional to the dimension]] is stated for this loss, and the result about heavy ball momentum of this page names the intensity-based one, the average of the squared difference between the labels and the squared projections, which is the squared loss on the labels up to a factor of one half.
- Nothing here says that the amplitude-based loss is the right loss for a noisy problem: the source states its noisy bound for the amplitude-based data model, in which the noise is added to the amplitude rather than to the label.
