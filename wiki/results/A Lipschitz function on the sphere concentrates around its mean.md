---
type: result
summary: A Lipschitz function on the unit sphere in an ambient space of d dimensions differs from its mean by more than epsilon with a probability that falls exponentially in the dimension, at a rate set by the Lipschitz constant.
rigor: proved
kind: theorem
provenance: published
source: "[[gorban2018blessing]]"
locator: "Section 1, Levy's lemma"
assumes: ["[[Inputs uniform on the unit sphere]]"]
independent-of: [target, architecture, initialization, objective, algorithm, regime]
about: "[[High-dimensional geometry]]"
review: draft
---

Let $g$ be a $\Lambda$-Lipschitz function on the unit sphere $\mathbb{S}^{d-1}$ in $\mathbb{R}^d$, so that $\lvert g(x) - g(x') \rvert \le \Lambda \lVert x - x' \rVert$ for all $x, x' \in \mathbb{S}^{d-1}$, and let $x$ be drawn uniformly from the sphere. Then for every $\varepsilon > 0$,

$$\mathbb{P}\left( \lvert g(x) - \mathbb{E} g(x) \rvert \ge \varepsilon \right) \le 2\exp\left( -\frac{d\, \varepsilon^{2}}{2c\, \Lambda^{2}} \right),$$

where $c \le 9\pi^{3}$ is an absolute constant. With the median of $g$ in place of its mean, the same bound holds with $c \le 1$.

```quote
Lévy noticed that instead of orthogonal projections on a straight line we can use any $\eta$-Lipschitz function
$f$ (with $\|f(x)-f(y)\|\leq\eta\|x-y\|$).
Let points $x$ be distributed on a unit $n$-dimensional sphere with rotationally symmetric probability distribution. Then the values
of $f$ will be distributed ‘not more widely’ than a normal distribution around the mean value $\mathbf{E}_{f}$; for all $\varepsilon>0$

$$\mathbf{P}(|f-\mathbf{E}_{f}|\geq\varepsilon)\leq 2\exp\left(-\frac{n\varepsilon^{2}}{2c\eta^{2}}\right),$$

where $c$ is a constant, $c\leq 9\pi^{3}$. Interestingly, if we use in this inequality the median value of $f$, $M_{f}$, instead of the mean, then the estimate of the constant $c$ can be decreased: $c\leq 1$.
```

> [!notation]
> - $g$ — the function on the sphere whose concentration is at issue. The source writes `f`.
> - $\Lambda$ — the Lipschitz constant of $g$. The source writes `\eta` for it.
> - $\varepsilon$ — a small positive number.
> - $c$ — a positive absolute constant.

## Proof

The source states the inequality and calls it Lévy's lemma; it does not prove it in the survey (Section 1). For the theory it points to the book of Ledoux and, for a geometric introduction to measure concentration, to Ball (Section 1).

## Remarks

- The source writes the dimension as $n$: its random vectors lie in $\mathbb{R}^n$ and the inner-product inequality has the exponent $n$ (Section 2), and Lévy's lemma is stated for a unit $n$-dimensional sphere with the same exponent $n$. The statement above takes the dimension of the ambient space as $d$, so $n = d$ and the sphere is $\mathbb{S}^{d-1}$.
- The assumption [[Inputs uniform on the unit sphere]] writes the unit sphere as $\mathbb{S}^d$ in $\mathbb{R}^{d+1}$, where its $d$ is the dimension of the sphere; here the ambient space is $\mathbb{R}^d$, so that same sphere is $\mathbb{S}^{d-1}$ and the assumption's $d$ is this note's $d-1$.
- The rate is exponential in the dimension for every fixed tolerance and every fixed Lipschitz constant, so a function that does not vary too fast on the sphere is almost constant with high probability.
- The source writes the function as `f` and its Lipschitz constant as `\eta`; this wiki reserves $f$ for the output of a model and $\eta$ for a learning rate, so the statement uses $g$ and $\Lambda$.
- The statement restricts no sizes and concerns no target, model or algorithm: those parts of the setup are listed as ones on which it does not depend.
