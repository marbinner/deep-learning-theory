---
type: result
summary: In a large enough dimension there is a function computed by a three-layer network of polynomial width that every two-layer network of width at most $c\,\mathrm{e}^{cd}$ approximates only to constant squared error.
rigor: proved
kind: theorem
provenance: published
source: "[[eldan2016power]]"
locator: "Theorem 1"
assumes: ["[[Universal activation]]", "[[Polynomially bounded measurable activation]]"]
independent-of: [initialization, objective, algorithm, regime]
quantity: ["[[Approximation error (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Depth separation]]"]
review: draft
---

Let the activation $\varphi$ be [[Universal activation|universal]] with constant $\kappa$ and [[Polynomially bounded measurable activation|polynomially bounded and measurable]]. Then there are universal constants $c, C > 0$ such that for every dimension $d > C$ there is a density $\mu$ of a probability distribution on $\mathbb{R}^d$ and a function $f^\star : \mathbb{R}^d \to \mathbb{R}$, bounded in $[-2,2]$ and supported in $\{x : \lVert x \rVert \le C\sqrt{d}\}$, expressible by a three-layer network of width $C\kappa d^{19/4}$, such that every function $f$ computed by a two-layer network of width at most $c\,\mathrm{e}^{cd}$ satisfies

$$\mathbb{E}_{x \sim \mu}\bigl(f(x) - f^\star(x)\bigr)^2 \ge c .$$

```quote
Suppose the activation function $\sigma(\cdot)$ satisfies assumption 1 with constant $c_{\sigma}$, as well as assumption 2.
Then there exist universal constants $c,C>0$ such that the following holds: For every dimension $d>C$, there is a probability measure $\mu$ on $\mathbb{R}^{d}$ and a function $g:\mathbb{R}^{d}\rightarrow\mathbb{R}$ with the following properties:

- 1.

$g$ is bounded in $[-2,+2]$, supported on $\{\mathbf{x}:\|\mathbf{x}\|\leq C\sqrt{d}\}$, and expressible by a $3$-layer network of width $Cc_{\sigma}d^{19/4}$.

- 2.

Every function $f$, expressed by a $2$-layer network of width at most $ce^{cd}$, satisfies

$$\mathbb{E}_{\mathbf{x}\sim\mu}\left(f(\mathbf{x})-g(\mathbf{x})\right)^{2}\geq c.$$
```

> [!notation]
> - $\mu$ — the density of the probability distribution under which the error is measured.
> - $c$ — a universal constant of the bound.
> - $C$ — a universal constant of the bound.

## Proof

In the source, Section 4, combining Proposition 1 and Proposition 2. A two-layer network is a sum of functions of one linear form each. The Fourier transform of such a sum, multiplied by a smooth density, is supported on a union of tubes through the origin, one per first-layer direction. In dimension $d$ a union of $m$ such tubes meets a large sphere in a fraction of at most about $m\mathrm{e}^{-d}$ of its area, so unless $m$ is exponential in $d$ the tubes are a thin set at high frequency (Section 2). The target is a random signed sum of indicators of thin shells at radius of order $\sqrt{d}$, which has a constant part of its mass at high frequency; a three-layer network computes it by approximating the squared norm and then a univariate function of the norm (Proposition 2). The two facts give the constant lower bound.

## Remarks

- The target is one constructed function, approximately radial, and the distribution is constructed with it. Neither is a class that a reader chooses, so the statement names no condition on the data or on the target; the construction is in the proof of the source, Section 4.1.
- The width of the deep network is polynomial in the dimension, of order $d^{19/4}$, while the width at which a two-layer network fails is exponential. The separation is therefore between polynomial and exponential width for one function; the source does not claim that the exponent $19/4$ is sharp.
- The result needs no constraint on the parameters of the two-layer network, and no smoothness of the activation beyond the two conditions: a threshold activation is covered (Remarks 1 and 2 of the source).
- The paper conjectures, but does not prove, that a much wider family of radial functions has the same property (Section 1). It says nothing about training: the target is a function that a three-layer network can represent, not one that gradient descent finds.
