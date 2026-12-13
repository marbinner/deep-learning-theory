---
type: result
summary: The step sizes up to which one epoch of random reshuffling beats n steps of SGD with replacement on a quadratic finite sum, in the norm of their expected update operators, are of order one over the square root of the sample size.
rigor: proved
kind: theorem
provenance: published
source: "[[liu2026why]]"
locator: "Theorem 3.5"
assumes: ["[[A quadratic finite sum with components between zero and the identity]]", "[[One epoch of random reshuffling]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: ["data", "target", "architecture", "initialization", "regime"]
uses: ["[[Induced operator norm]]"]
models: ["[[Quadratic models of training]]"]
review: draft
---

Let $n$ be sufficiently large, let $\tau_n = \sqrt{n-1} \tan(\pi/n)$ and $\alpha_n^{\mathrm{fail}} = \frac{2\tau_n}{1 + \tau_n}$, and let the objective be the quadratic finite sum of [[A quadratic finite sum with components between zero and the identity]]. Then there exist symmetric $n \times n$ matrices $0 \preceq M_i \preceq I$ such that, at the step size $\alpha = \alpha_n^{\mathrm{fail}}$, the update matrices $A_i = I - \alpha M_i$ are positive definite, satisfy $(1 - \alpha_n^{\mathrm{fail}}) I \preceq A_i \preceq I$, and the expected update operator $F$ of one [[One epoch of random reshuffling|epoch of reshuffling]] and that of $n$ steps of [[Stochastic gradient descent (definition)|SGD]] with replacement, $G^n$, obey

$$\lVert F^K \rVert > \lVert G^{nK} \rVert \qquad \text{for every integer } K \ge 1.$$

Let $\alpha_\star(n)$ be the supremum of the step sizes $\alpha \in [0, 1]$ for which the one-epoch inequality $\lVert F \rVert \le \lVert G^n \rVert$ holds in every dimension for every collection $0 \preceq M_i \preceq I$, for every sufficiently large $n$. Then

$$\frac{1}{16\sqrt{n} + 1} \le \alpha_\star(n) \le \frac{2\pi + o(1)}{\sqrt{n}},$$

so $\alpha_\star(n)$ is of order $n^{-1/2}$: the order of the sufficient step size of [[Random reshuffling has the smaller expected update operator on a quadratic up to a step size of order one over the square root of the sample size|Theorem 3.4 of the source]] cannot be improved.

```quote
Theorem 3.5. For every sufficiently large $n$ , let $t_{n}=\sqrt{n-1}\tan\frac{\pi}{n}$ and $\alpha_{n}^{\mathrm{fail}}=\frac{2t_{n}}{1+t_{n}}$ . There exist symmetric $n\times n$ matrices $0\preceq M_{i}\preceq I$ such that, at $\alpha=\alpha_{n}^{\mathrm{fail}}$ , the matrices $A_{i}=I-\alpha M_{i}$ are positive definite, satisfy $(1-\alpha_{n}^{\mathrm{fail}})I\preceq A_{i}\preceq I$ , and obey $\|{F^{K}}\|>\|{G^{nK}}\|$ for every integer $K\geq 1$ .
```

> [!notation]
> - $\operatorname{Re}$ — the real part of a complex number.
> - $\tau_n$ — the tangent factor that sets the failing step size of the counterexample, $\tau_n = \sqrt{n-1}\tan(\pi/n)$.
> - $\alpha_n^{\mathrm{fail}}$ — the step size at which the counterexample fails, $\alpha_n^{\mathrm{fail}} = \frac{2\tau_n}{1+\tau_n}$, of order $2\pi/\sqrt{n}$.
> - $\alpha_\star(n)$ — the supremum of the step sizes for which the one-epoch inequality holds for every collection $0 \preceq M_i \preceq I$ in every dimension.
> - $F$ — the expected update operator of one epoch of reshuffling, averaged over the order of the samples.
> - $G$ — the expected update operator of one step of SGD with replacement; $G^n$ is that of $n$ such steps.
> - $M_i$ — the symmetric curvature matrix of the $i$-th component of the quadratic finite sum, between zero and the identity.
> - $A_i$ — the update matrix of one step on the $i$-th component, $A_i = I - \alpha M_i$.

## Proof

The proof is in the source, Appendix A.5. The counterexample builds on the simplex construction of the earlier counterexample of De Sa: the matrices are perturbations of the identity whose condition numbers tend to one as $n$ grows, so they are positive definite where the earlier counterexample used singular matrices. After normalization by $\lVert G \rVert$, the expected reshuffling update has a quadratic form along a unit vector equal to $\operatorname{Re}\bigl(1 + \frac{\mathrm{i} \tau_n}{\sqrt{n-1}}\bigr)^n = -\sec^n(\pi/n) < -1$, so failure occurs through a negative eigenvalue of the normalized expected update, and it persists for every larger admissible step size by rescaling the component matrices. Since $\tau_n \sim \pi/\sqrt{n}$, the failing step size is $\alpha_n^{\mathrm{fail}} \sim 2\pi/\sqrt{n}$.

## Remarks

- The counterexample is worst-case over the collections $0 \preceq M_i \preceq I$ and is built in dimension $n$ along one direction; it does not say that reshuffling loses to SGD on a particular objective, only that no step-size bound of larger order than $n^{-1/2}$ can hold for every such collection.
- Together with [[Random reshuffling has the smaller expected update operator on a quadratic up to a step size of order one over the square root of the sample size]], this establishes the optimal order of the step-size threshold for the RS–GD inequality in the COLT 2021 open problem of Yun, Sra and Jadbabaie, improving on the $n^{-2}$ scale of Peng (2026) and sharpening the resolution of the original conjecture.
- The source writes the failing step size `α_{n}^{\mathrm{fail}}` and the supremum `α_{*}(n)`; this wiki writes $\alpha_n^{\mathrm{fail}}$ and $\alpha_\star(n)$.