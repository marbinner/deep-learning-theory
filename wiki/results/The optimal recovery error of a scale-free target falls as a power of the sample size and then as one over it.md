---
type: result
summary: "For a sum of even functions of orthogonal directions with power-law weights, the smallest possible recovery error falls with an exponent set by the weights while directions are still being found, and as one over the sample size afterwards."
rigor: proved
kind: theorem
provenance: published
source: "[[defilippis2026optimal]]"
locator: "Theorem 3.2, Appendix A"
assumes: ["[[Gaussian inputs with the covariance scaled by the input dimension]]", "[[Scale-free sum of even ridge functions with a nonzero second Hermite coefficient]]", "[[Samples proportional to the dimension, then many samples per dimension and many directions]]"]
independent-of: [architecture, initialization, objective, algorithm]
shows: ["[[Neural scaling laws]]"]
quantity: ["[[Weighted recovery error of the directions of a target]]"]
models: ["[[Multi-index models]]"]
about: ["[[Neural scaling laws]]", "[[Predicting scaling exponents from data]]"]
review: draft
---

Take isotropic Gaussian inputs of variance $1/d$ and a target that is a noisy sum of $P$ even functions of orthogonal directions, with weights that fall as $k^{-\gamma}$ ([[Scale-free sum of even ridge functions with a nonzero second Hermite coefficient]]). Let $n, d \to \infty$ at a fixed ratio $n/d$ and with $P$ fixed, and then let $n/d$ and $P$ be large. Let $E_{\min}$ be the [[Weighted recovery error of the directions of a target|weighted recovery error]] of the posterior mean, below which no estimator from the same data can go. Then

$$E_{\min} \asymp \begin{cases} (n/d)^{-1 + 1/(2\gamma)} & \gamma > 1/2,\ n/d \ll P^{2\gamma}, \\ P\,d/n & \gamma > 1/2,\ n/d \gg P^{2\gamma}, \\ 1 & \gamma < 1/2,\ n/d \ll P, \\ P\,d/n & \gamma < 1/2,\ n/d \gg P. \end{cases}$$

The $k$-th direction can be recovered, in the sense of an overlap that does not vanish, once $n/d$ reaches the order of

$$k^{2\gamma}\, P^{\max(0,\,1 - 2\gamma)}.$$

This is a statement about the number of samples. No training algorithm and no training time enter it.

```quote
In the setting of Definitions 2.1, 2.2, under Assumption 2.3, for $\alpha,m_{\star}\gg 1$, the Bayes-optimal mean-squared error satisfies [...] Moreover, the $k$-critical threshold of the Bayes estimator satisfies (with $x_{+}\coloneqq\max(0,x)$).
```

> [!notation]
> - $P$ — the number of directions of the target. Here $P$ counts directions, not parameters.
> - $E_{\min}$ — the weighted recovery error of the posterior mean; the source writes it `MMSE_γ`.

## Proof

In the source, Appendix A. The error of the posterior mean follows from the known limit formulas for inference in multi-index models at $n \asymp d$; the rates come from expanding them for a large ratio $n/d$.

A sketch of the exponent: at the ratio $n/d$ the directions with $k \lesssim (n/d)^{1/(2\gamma)}$ have been found. Each of them contributes an error of order $d/n$, and together they contribute $(n/d)^{-1+1/(2\gamma)}$. The directions that are still hidden contribute the sum of their squared weights, $\sum_{k > (n/d)^{1/(2\gamma)}} k^{-2\gamma}$, which is of the same order.

## Remarks

- The power law is made of many thresholds: each direction appears at a sample size of its own, and the curve is smooth only because there are many of them.
- The exponent $1 - 1/(2\gamma)$ depends on the target through its weights alone. Each admissible family of link functions gives the same exponent.
- The error is that of the directions. The source does not derive the smallest possible prediction error (Remark 3.10).
- The law needs a nonzero second Hermite coefficient. When the second coefficient vanishes and the first power of the link function whose second coefficient does not vanish is the power $\beta$, approximate message passing reaches only the exponent $(1 - 1/(2\gamma))/\beta$, with thresholds of order $k^{2\gamma\beta}$ (Theorem 3.13). The source expects, without proof, that more samples are not needed in principle and that this is a gap between what is possible and what is efficient.
- [[A spectral estimator attains the optimal recovery rate of a scale-free target]] says that the rate can be reached efficiently.

> [!notation]
> - $\beta$ — the smallest power of the link function with a nonzero second Hermite coefficient, which the source calls the noise sensitivity exponent.
