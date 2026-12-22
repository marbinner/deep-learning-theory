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

Take isotropic Gaussian inputs of variance $1/d$ and a target that is a noisy sum of $P$ even functions of orthogonal directions, with weights that fall as $k^{-\gamma}$ ([[Scale-free sum of even ridge functions with a nonzero second Hermite coefficient]]). Let $n, d \to \infty$ at a fixed ratio $n/d$ and with $P$ fixed, and then let $n/d$ and $P$ be large. Let $E_{\min}$ be the [[Weighted recovery error of the directions of a target|weighted recovery error]] that is left when each matrix $w_k^\star (w_k^\star)^\top$ is estimated by its posterior mean. No estimator from the same data has a smaller error. Then

$$E_{\min} \asymp \begin{cases} (n/d)^{-1 + 1/(2\gamma)} & \gamma > 1/2,\ n/d \ll P^{2\gamma}, \\ P\,d/n & \gamma > 1/2,\ n/d \gg P^{2\gamma}, \\ 1 & \gamma < 1/2,\ n/d \ll P, \\ P\,d/n & \gamma < 1/2,\ n/d \gg P. \end{cases}$$

The $k$-th direction can be recovered, in the sense of an overlap that does not vanish, once $n/d$ reaches the order of

$$k^{2\gamma}\, P^{\max(0,\,1 - 2\gamma)}.$$

This is a statement about the number of samples. No training algorithm and no training time enter it.

```quote
In the setting of Definitions 2.1, 2.2, under Assumption 2.3, for $\alpha,m_{\star}\gg 1$, the Bayes-optimal mean-squared error satisfies [...] Moreover, the $k$-critical threshold of the Bayes estimator satisfies (with $x_{+}\coloneqq\max(0,x)$).
```

> [!notation]
> - $P$ — the number of directions of the target. Here $P$ counts directions, not parameters.
> - $E_{\min}$ — the smallest possible weighted recovery error, that of the posterior means of the matrices $w_k^\star (w_k^\star)^\top$; the source writes it `MMSE_γ`.
> - $w_k^\star$ — the $k$-th direction of the target, of squared norm $d$.
> - $a_k^\star$ — the weight of the $k$-th direction in the target.

## Proof

In the source, Appendix A, by two bounds that match. For the lower bound, an oracle that knows all other directions has to find the $k$-th one only. This is a problem with one direction and signal-to-noise ratio $(a_k^\star)^2/\sigma^2$. The known limit formulas for such problems give a threshold of order $(a_k^\star)^{-2}$ in $n/d$, and above it an error of order $(a_k^\star)^{-2}\, d/n$. The upper bound is the error of an explicit method, the spectral estimator named under Remarks.

A sketch of the exponent for $\gamma > 1/2$: at the ratio $n/d$ the directions with $k \lesssim (n/d)^{1/(2\gamma)}$ have been found. Each of them contributes, with its squared weight, an error of order $d/n$, and together they contribute $(n/d)^{-1+1/(2\gamma)}$. The directions that are still hidden contribute the sum of their squared weights, $\sum_{k > (n/d)^{1/(2\gamma)}} k^{-2\gamma}$, which is of the same order.

## Remarks

- The power law is made of many thresholds: each direction appears at a sample size of its own, and the curve is smooth only because there are many of them.
- The exponent $1 - 1/(2\gamma)$ depends on the target through its weights alone. Each admissible family of link functions gives the same exponent.
- The error is that of the directions. The source does not derive the smallest possible prediction error (Remark 3.10).
- The law needs a nonzero second Hermite coefficient. Suppose that all directions share one even link function whose second coefficient vanishes, and let $\beta$ be its first power with a nonzero second coefficient. For $\gamma > 1/2$, approximate message passing then reaches only the exponent $(1 - 1/(2\gamma))/\beta$, with thresholds of order $k^{2\gamma\beta}$ (Theorem 3.13). The source expects, without proof, that an estimator with unlimited computing time would not need the extra samples.
- [[A spectral estimator attains the optimal recovery rate of a scale-free target]] says that the rate can be reached efficiently.

> [!notation]
> - $\beta$ — the smallest power of the link function with a nonzero second Hermite coefficient, which the source calls the noise sensitivity exponent.
