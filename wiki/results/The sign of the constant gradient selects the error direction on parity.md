---
type: result
summary: "For the slower growth mode of four parity rectifiers, the sign of the sample mean label determines which way the quadratic forecast errs in the population drop near the crossing."
kind: theorem
rigor: proved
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

Choose suppression in [[Bias interventions on the four parity rectifiers]]. For deterministic $r_n\to0$ with $nr_n\to\infty$, consider either the actual [[Time to a specified drop in population risk|first crossing]] of $r_n$ or the first crossing predicted by the [[Quadratic forecast of a population risk drop|anchored quadratic forecast]]. With probability tending to one, at both of these times,

$$\operatorname{sign}(\Delta_t-\hat\Delta_t)
=\operatorname{sign}\left(\sum_{j=1}^4\hat u_j\right)
=\operatorname{sign}\left(\sum_{i=1}^n y_i\right)\ne0.$$

Here $\hat u$ is computed before changing the biases. Consequently, with probability tending to one, if the two crossing times differ then predicted time minus actual time has this same sign. This last assertion is unconditional. The probability of unequal times itself tends to zero.

> [!notation]
> - $\operatorname{sign}$ — sign of a real number, zero at zero.
> - $\hat u$ — negative sample readout gradient at the zero-bias reference.

## Proof

At a vertex of positive parity a single unit is active with activation $\sqrt3$. At a vertex of negative parity three units are active with activation $1/\sqrt3$ each. Thus the sum of all four scaled activations is always $\sqrt3/2$. The last two signs in the claim therefore coincide exactly for every sample.

By [[Initial biases select which directions grow at a population saddle]], suppression selects the constant unit direction with curvature $-\mu$ where $\mu=(\sqrt{13}-3)/32$. The leading displacement of the affine recurrence in the crossing window has equal readout entries $a_t$, equal bias entries $-a_t/(16\mu)$ and zero incoming weight displacements. The sign of $a_t$ is that of the mean of the four $\hat u_j$. Indeed projecting a constant readout-only force onto the growing eigenspace multiplies the readout component by a positive factor. The other terms in the displacement are $o_{\mathbb P}(\sqrt{r_n})$. The magnitude $|a_t|/\sqrt{r_n}$ and its reciprocal are bounded in probability by the nondegenerate Gaussian limit of the scaled mean and the crossing window bound.

Write $v_t$ for that leading displacement. Along it, with the gates fixed at the reference, the first and second directional derivatives of the network prediction are

$$\partial_{v_t} f(x)=\frac{\sqrt3}{2}a_t,\qquad
\partial^2_{v_t} f(x)=-\frac{N(x)}{16\mu}a_t^2,$$

where $N(x)$ is the active unit count. The third derivative of the prediction is zero in this neighborhood. The population third derivative of the half squared error therefore has contraction

$$T[v_t,v_t,v_t]=3\mathbb E[\partial_{v_t} f(x)\,\partial^2_{v_t} f(x)]
=-\frac{3\sqrt3}{16\mu}a_t^3,$$

since $\mathbb E N(x)=2$. The sample third derivative at the changed start converges in probability to $T$. Thus the cubic term along the actual forecast displacement differs from the displayed one by $o_{\mathbb P}(r_n^{3/2})$. The [[A cubic correction predicts the sign of the population risk forecast error|cubic error formula]] gives the first sign and the nonvanishing claim, also at both random times.

If the actual crossing is earlier than predicted, the quadratic score is below the level at that actual crossing. If the predicted crossing is earlier, the actual drop is below the level at that predicted crossing. This proves the time assertion. The [[Predicting a population risk drop from the training gradient and Hessian|agreement of the crossing times in the limit]] is consistent with the sign of a smaller drop error. ∎

> [!notation]
> - $\mu$, $a_t$, $v_t$ — selected curvature magnitude, leading common readout displacement and leading parameter displacement.
> - $N$, $T$ — active unit count and population third derivative at the reference.

## Remarks

The claim about the drop can be informative even when two integer forecasts agree. It gives no lower bound on the fraction of sign matches conditional on a timing mistake.
