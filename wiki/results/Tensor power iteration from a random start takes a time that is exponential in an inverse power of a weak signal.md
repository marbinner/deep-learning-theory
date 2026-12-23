---
type: result
summary: "Tensor power iteration from one random start finds a planted direction whose signal is slightly too weak after a number of steps that is exponential in an inverse power of the signal."
rigor: proved
kind: theorem
provenance: published
source: "[[wu2024sharp]]"
locator: "Theorem 2.1"
assumes: ["[[Dimension tending to infinity]]", "[[Uniform initialization on the sphere]]"]
independent-of: [architecture]
about: ["[[Computational cost of weak recovery]]"]
models: ["[[Tensor PCA]]"]
review: draft
---

One tensor $\beta\,(v^\star)^{\otimes\kappa}+Z$ of order $\kappa\ge3$ is given, with a unit vector $v^\star\in\mathbb{R}^d$ and independent standard Gaussian entries in $Z$. Power iteration starts from [[Uniform initialization on the sphere|a uniform point of the sphere]] $v_0$. It maps $v_t$ to the unit vector in the direction of the tensor applied to $\kappa-1$ copies of $v_t$. Let $\gamma_d=\beta\,d^{-(\kappa-1)/2}$, and let $T$ be the first $t$ with $\lvert\langle v_t,v^\star\rangle\rvert\ge1-\delta$ for a fixed $\delta>0$. If $\gamma_d\to0$ and $\gamma_d(\log d)^{(\kappa-2)/2}\to\infty$, then for every fixed $\varepsilon>0$, with probability tending to one,

$$\frac{1-\varepsilon}2\Bigl(\frac{C_\kappa}{\gamma_d}\Bigr)^{\frac2{\kappa-2}}\le\log T\le\frac{1+\varepsilon}2\Bigl(\frac1{\gamma_d}\Bigr)^{\frac2{\kappa-2}},\qquad C_\kappa=\frac{(\kappa-2)^{\kappa-2}}{(\kappa-1)^{\kappa-1}} .$$

```quote
In a different weak signal regime where $(\log n)^{-(k-2)/2}\ll\gamma_{n}\ll 1$, we establish upper and lower bounds on the number of iterations that are of the same order of magnitude on a logarithmic scale (see Theorem 2.1 for a formal statement).
```

> [!notation]
> - $\kappa$ — the order of the tensor.
> - $\beta$ — the signal strength.
> - $v^\star$ — the planted unit vector.
> - $v_t$ — the unit vector after $t$ iterations.
> - $Z$ — the noise tensor.
> - $\gamma_d$ — the signal strength divided by $d^{(\kappa-1)/2}$.
> - $T$ — the number of iterations until the vector is close to the planted one.
> - $C_\kappa$ — the constant in the lower bound.
> - $\delta$ — the distance from full overlap at which the direction counts as found.
> - $\varepsilon$ — a small positive number.

## Proof

The source compares the overlap with the recursion $q_{t+1}=\gamma_d(q_t+g_t)^{\kappa-1}$ from $q_0=0$ with independent standard Gaussian variables $g_t$ (Section 3.1). The recursion leaves the neighbourhood of zero when one or a few of these variables are large enough. This has a probability that is exponentially small in the power of $1/\gamma_d$ above. The theorem in the source also has terms for the last steps, which grow like $\log\log d$. They are of lower order here.

> [!notation]
> - $q_t$ — the recursion that stands for the overlap after $t$ iterations.
> - $g_t$ — the Gaussian variable of step $t$.

## Remarks

- Solved for the signal, the bounds say that $T$ iterations succeed from $\beta^2$ of the order $d^{\kappa-1}/(\log T)^{\kappa-2}$ on. More tries lower the signal that is needed by a power of the logarithm of their number.
- The source writes `n` for the dimension, `k` for the order, `λ_n` for the signal, `η` for $\varepsilon$ and `T_δ^conv` for $T$. Its theorem also covers signals with $\gamma_d$ of order one and larger, as long as they grow more slowly than every power of $d$.
- The two constants in the exponent differ by a factor of $16$ for $\kappa=3$. [[The number of steps of tensor power iteration at a weak signal has a sharp exponent]], an original result, finds the constant in between.
