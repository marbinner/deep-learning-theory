---
type: assumption
aliases: [SPB, Success probability bound, Sign estimates are usually correct]
summary: Each coordinate of the stochastic gradient has the sign of the true gradient with a probability strictly above one half.
axis: algorithm
source: "[[safaryan2021stochastic]]"
locator: "Assumption 1"
review: draft
---

The stochastic gradient $\hat g_t$ at step $t$ is an independent estimate of the gradient $\nabla_\theta \mathcal{L}(\theta_t)$, not necessarily unbiased, and for every coordinate $i$ with $\nabla_\theta \mathcal{L}(\theta_t)_i \neq 0$ its sign is correct with a probability strictly above one half:

$$\rho_i(\theta_t) := \mathbb{P}\bigl[ \operatorname{sign}(\hat g_{t,i}) = \operatorname{sign}(\nabla_\theta \mathcal{L}(\theta_t)_i) \bigr] > \frac{1}{2} .$$

The sign estimate may be biased and its variance need not be bounded; the condition is only that each sign is more often right than wrong. The source calls it the success-probability bound and says that its two extreme cases are $\rho_i = 1$ when there is no gradient noise and $\rho_i \approx 1/2$ when the noise is overwhelming.

```quote
#### Assumption 1 (SPB: Success Probability Bounds) .

For any $x\in\mathbb{R}^{d}$, we have access to an independent (and not necessarily unbiased) estimator $\hat{g}(x)$ of the true gradient $g(x)\coloneqq\nabla f(x)$ that if $g_{i}(x)\neq 0$, then

$$\rho_{i}(x)\coloneqq{\rm Prob}\left(\sign\hat{g}_{i}(x)=\sign g_{i}(x)\right)>\frac{1}{2}$$

(4)

for all $x\in\mathbb{R}^{d}$ and all $i\in\{1,2,\dots,d\}$.
```

> [!notation]
> - $\hat g_t$ — the stochastic estimate of the gradient at step $t$.
> - $\rho_i$ — the success probability: the probability that the sign of coordinate $i$ of the stochastic gradient is the sign of the true gradient.
> - $\operatorname{sign}$ — the sign of a real number: one for a positive number, zero for zero and minus one for a negative number.

## Remarks

- The source writes the parameters as `x`, the true gradient as `g(x)` and the stochastic gradient as `\hat{g}(x)`, and its dimension is $d$; this note writes $\theta_t$, $\nabla_\theta \mathcal{L}(\theta_t)$, $\hat g_t$ and the number of parameters $p$, as the [[Notation]] does. Its `\rho_i` is kept, because the norm-like quantity of [[Rho-norm (definition)]] is built from it.
- The condition is on the gradient estimate and so on the algorithm. It does not assume that the estimate is unbiased, nor that its variance is bounded: [[safaryan2021stochastic]] show that a bounded variance neither implies it nor is implied by it (Lemma 4 and the paragraph after it).
- Under an unbiased gradient estimate with unimodal symmetric noise, the condition follows from a bound on the variance: the source shows that the success probability of a coordinate is at least one half plus one half of its signal-to-noise ratio divided by that ratio plus the square root of three (Lemma 1 of the source). [[bernstein2018signsgd]] derived an earlier, different bound on the failure probability of a sign under the same unimodal-symmetric noise assumption (Lemma D.1, with their Assumption 3).
