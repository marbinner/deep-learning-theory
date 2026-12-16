---
type: assumption
summary: The width and the sample size each grow as a fixed positive power of the input dimension, with positive limits for their ratios to those powers.
axis: regime
source: "[[hu2024asymptotics]]"
locator: "Section 2.2, Eq. (11)"
models: ["[[Random features model]]"]
review: draft
---

As the input dimension $d \to \infty$, there are positive exponents $\kappa_1, \kappa_2$ and positive constants $c_1, c_2$ such that the width $m$ and the sample size $n$ satisfy

$$\lim_{d\to\infty}\frac{m}{d^{\kappa_1}}=c_1,\qquad \lim_{d\to\infty}\frac{n}{d^{\kappa_2}}=c_2.$$

Set $s = \lceil \min(\kappa_1, \kappa_2) \rceil$. The width, the sample size and the input dimension all diverge and stay polynomially related to each other.

> [!notation]
> - $\kappa_1$ — the exponent of the input dimension at which the width scales.
> - $\kappa_2$ — the exponent of the input dimension at which the sample size scales.
> - $c_1$ — the limiting ratio of the width to $d^{\kappa_1}$.
> - $c_2$ — the limiting ratio of the sample size to $d^{\kappa_2}$.
> - $s$ — the level: the integer at which the deterministic low-degree part of the target ends and the Hermite expansion of the activation is cut.

```quote
Recall that we consider the high-dimensional polynomial scaling, where all $d$, $p:=p(d)$ and $n:=n(d)$ diverge as $d\to\infty$ while staying polynomially related to each other.
Specifically, we assume that there exist $\kappa_{1},\kappa_{2},\theta_{1},\theta_{2}>0$ such that

$$\lim_{d\to\infty}\frac{p}{d^{\kappa_{1}}}=\theta_{1}\,,\qquad\lim_{d\to\infty}\frac{n}{d^{\kappa_{2}}}=\theta_{2}\,.$$

(11)

We introduce $\ell=\lceil\min(\kappa_{1},\kappa_{2})\rceil$.
```

## Remarks

- The source writes the number of random features as `p`, the two limiting ratios as `\theta_1,\theta_2` and the level as `\ell`; this note writes $m$, $c_1$, $c_2$ and $s$, because $p$ is the number of trainable parameters in a general model, $\theta$ is the parameter vector and $\ell$ is the loss in this wiki's notation ([[Notation for data and models]], [[Notation for training]]).
- This condition is wider than [[Sample size and width between powers of the dimension and a power apart]]: the exponents can be any positive reals, including integers, and the two can be equal. It leaves their relation to the statement, which distinguishes $\kappa_1 \ne \kappa_2$ from $\kappa_1=\kappa_2$.
