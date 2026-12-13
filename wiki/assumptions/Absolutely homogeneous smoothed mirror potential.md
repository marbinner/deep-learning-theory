---
type: assumption
summary: The mirror potential is absolutely homogeneous of degree L of a convex positive-definite base potential, smoothed by a multiple of the squared Euclidean norm.
axis: objective
source: "[[yang2026implicit]]"
locator: "Assumption 2, Eq. (2)"
review: draft
---

The mirror geometry is given by a **smoothed absolutely homogeneous mirror potential** $\psi$: a base potential $\Phi$ that is convex, positive definite ($\Phi(w) = 0$ if and only if $w = 0$) and absolutely $L$-homogeneous for a degree $L \ge 2$,

$$\Phi(c w) = |c|^{L} \, \Phi(w) \quad \text{for every } c \in \mathbb{R} ,$$

smoothed by a multiple $\varepsilon > 0$ of the squared Euclidean norm,

$$\psi(w) = \frac{1}{L} \Bigl( \bigl( L \, \Phi(w) \bigr)^{2/L} + \varepsilon \lVert w \rVert^2 \Bigr)^{L/2} .$$

The potential induces the norm $\lVert w \rVert_\psi = \psi(w)^{1/L}$ and its dual norm; $\varepsilon = 0$ gives back $\Phi$. The examples the source states are the $\ell_p^p$ potential $\Phi(w) = \tfrac{1}{p} \lVert w \rVert_p^p$ for $p \ge 2$, the weighted $\ell_p^p$ potential, and the ellipsoidal potential $\Phi(w) = \tfrac{1}{L} (w^\top Q w)^{L/2}$ for $Q \succ 0$.

```quote
#### Assumption 2 .

Let $L\geq 2$.
The potential function $\Phi:\mathbb{R}^{d}\to\mathbb{R}_{+}$ satisfies:

- (B1)

$\Phi\in C^{2}(\mathbb{R}^{d}\setminus\{0\})$ is convex.

- (B2)

$\Phi$ is positive definite in the sense that $\Phi(w)\geq 0$ for all $w\in\mathbb{R}^{d}$, and $\Phi(w)=0\Longleftrightarrow w=0$.

- (B3)

$\Phi$ is absolutely $L$-homogeneous, i.e., $\Phi(cw)=|c|^{L}\Phi(w)$, for all $c\in\mathbb{R}$.

[...]

For $\varepsilon>0$, we define the smoothed mirror potential

$$\psi(w):=\Psi_{\Phi,\varepsilon}(w):=\frac{1}{L}\left((L\Phi(w))^{2/L}+\varepsilon\left\lVert w\right\rVert_{2}^{2}\right)^{L/2}.$$.

(2)

When $\varepsilon=0$, $\psi$ reduces to the base potential $\Phi$.
```

> [!notation]
> - $\psi$ — the smoothed mirror potential: the base potential smoothed by the squared Euclidean norm, whose $L$-th root is the norm the geometry measures.
> - $\Phi$ — the base mirror potential: convex, positive definite and absolutely $L$-homogeneous.
> - $\varepsilon$ — the smoothing parameter: the weight of the squared Euclidean norm added to the base potential.
> - $c$ — a scalar by which the argument of the base potential is scaled in the homogeneity condition.
> - $Q$ — the positive definite matrix of the ellipsoidal example potential.

## Remarks

- The smoothing makes the potential strictly convex and its maximizer in the maximum-margin problem unique; the source states its theorems for $\psi$ and transfers the margin guarantee to $\Phi$ with an $O(\varepsilon)$ error (Corollary 2 of [[yang2026implicit]]).
- Homogeneity of degree $L \ge 2$ is what sets the convergence rates: the rate scale of the theorems carries the exponent $1/(L-1)$, so a larger degree slows the decay of the bound.
- The source writes the base potential as `\Phi` and the smoothed one as `\psi = \Psi_{\Phi,\varepsilon}`; this wiki writes the margin loss also as $\psi$ in [[Smooth decreasing loss with an exponential tail]], but the two never occur in one statement, and the loss is written $\ell$ here.
- The unsmoothed $\ell_p^p$ potentials are covered in Appendix F of the source under additional conditions; the statements of this wiki assume the smoothing.
