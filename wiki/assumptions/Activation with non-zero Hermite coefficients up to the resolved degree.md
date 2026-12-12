---
type: assumption
summary: The activation of the random features grows slower than a Gaussian, has a non-zero Hermite coefficient at every degree up to the larger degree that the sample size and the width resolve, and is not a polynomial of low degree.
axis: architecture
source: "[[mei2022hypercontractivity]]"
locator: "Assumption 3 and Remark 2.2"
review: draft
---

The features are $\varphi(\langle x, w_j \rangle / \sqrt{d})$ for an activation $\varphi : \mathbb{R} \to \mathbb{R}$ that does not depend on the dimension. Let $D$ be the larger of the two degrees that the sample size and the number of features resolve, the integers $k$ and $r$ of [[Sample size and width between powers of the dimension and a power apart]]. Then:

- $\varphi$ grows slower than a Gaussian: $\lvert \varphi(z) \rvert \le c_0 \exp(c_1 z^2 / 4)$ for constants $c_0 > 0$ and $c_1 < 1$;
- its Hermite coefficients do not vanish up to the degree $D$: $\mathbb{E}[\varphi(G) \mathrm{He}_j(G)] \ne 0$ for $j = 0, 1, \dots, D$, where $G$ is a standard normal variable;
- it is not a polynomial of degree $2D + 1$ or less.

The second condition makes the features span every polynomial of degree up to $D$; the third gives the features a part of higher degree, which acts on the fit as a ridge penalty would. A shifted ReLU $\varphi(z) = \max(z - c, 0)$ with $c \ne 0$ satisfies all three at every $D$; the unshifted ReLU does not, because its odd Hermite coefficients from degree three on vanish.

> [!notation]
> - $D$ — the larger of the two degrees that the sample size and the number of features resolve, up to which the Hermite coefficients of the activation must not vanish.
> - $z$ — the argument of the activation, a real number.
> - $c$ — the shift of a shifted ReLU.
> - $c_0$ — a positive constant in the growth bound.
> - $c_1$ — a constant below one in the growth bound.
> - $G$ — a standard normal random variable.
> - $\mathrm{He}_j$ — the $j$-th Hermite polynomial, of degree $j$.

```quote
If $\bar{\sigma}_{d}=\bar{\sigma}$ is independent of the dimension, then Assumptions $(b)$, $(c)$ are easy to check:
[...]
The first two parts of Assumption $(b)$ (Eqs. (26) and (27)) are satisfied if we require $\mathbb{E}\{\bar{\sigma}(G)\,p(G)\}\neq 0$ for all non-vanishing polynomials $p$ of degree at most $\max({\mathsf{s}},{\mathsf{S}})$ (expectation being taken with respect to $G\sim{\sf N}(0,1)$.) This is in turn equivalent to $\mathbb{E}\{\bar{\sigma}(G)\,{\rm He}_{k}(G)\}\neq 0$ for all $k\leq\max({\mathsf{s}},{\mathsf{S}})$, where ${\rm He}_{k}$ is the $k$-th Hermite polynomial.
[...]
The third part of Assumption $(b)$ (Eq. (28)) amounts to requiring $\bar{\sigma}$ not to be a degree-$(2\max({\mathsf{s}},{\mathsf{S}})+1)$ polynomial.
```

## Remarks

- The source's Assumption 3 allows an activation that depends on the dimension and states the conditions with projections onto polynomials of each degree on the sphere; Remark 2.2 of the source reduces them to the Hermite conditions above for an activation that does not depend on the dimension, the case stated here. Its growth bound has the form $c_0 \exp(c_1 z^2 / (4 k''))$ for an integer $k''$ tied to the separation of the sample size and the width; the bound above is the one for $k'' = 1$, which the source uses when it states the condition on the derivatives. On the hypercube the source adds a condition on a high derivative of the activation.
- The condition is close to [[Smooth activation with non-vanishing Hermite coefficients]], which asks the same of the Hermite coefficients up to the degree of a target, and in addition that the activation be smooth with bounded derivatives.
