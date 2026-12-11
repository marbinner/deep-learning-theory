---
type: result
summary: Two independent draws from the uniform distribution on the sphere of radius root d in d dimensions have an inner product below epsilon d with probability at least one minus twice the exponential of minus d epsilon squared over two.
rigor: proved
kind: theorem
provenance: published
source: "[[gorban2018blessing]]"
locator: "Section 2, the inequality after the definition of epsilon-orthogonality"
assumes: ["[[Inputs uniform on the sphere]]"]
independent-of: [target, architecture, initialization, objective, algorithm, regime]
shows: ["[[Near-orthogonality]]"]
about: "[[High-dimensional geometry]]"
review: draft
---

Let $x$ and $x'$ be independent draws from the uniform distribution on the sphere $\mathbb{S}^{d-1}(\sqrt d)$ of radius $\sqrt d$ in $\mathbb{R}^d$, so that each of them has norm $\sqrt d$. Then for every $\varepsilon > 0$,

$$\mathbb{P}\left( \lvert \langle x, x' \rangle \rvert < \varepsilon d \right) \ge 1 - 2\exp\left( -\frac{d\, \varepsilon^{2}}{2} \right).$$

Equivalently, the unit vectors $x/\sqrt d$ and $x'/\sqrt d$ are [[Near-orthogonality|$\varepsilon$-orthogonal]] with at least this probability.

```quote
We call vectors $\boldsymbol{x}$, $\boldsymbol{y}$ from Euclidean space $\mathbb{R}^{n}$ $\varepsilon$-orthogonal if $|(\boldsymbol{x},\boldsymbol{y})|<\varepsilon$ ($\varepsilon>0$).
Let $\boldsymbol{x}$ and $\boldsymbol{y}$ be i.i.d. random vectors distributed uniformly (rotationally invariant) on the unit sphere in
Euclidean space $\mathbb{R}^{n}$. Then the distribution of their
inner product satisfies the inequality (see, for example [16] or [46] and compare to Maxwellian and Lévy’s lemma):

$$\mathbf{P}(|(\boldsymbol{x},\boldsymbol{y})|<\varepsilon)\geq 1-2\exp\left(-\frac{1}{2}n\varepsilon^{2}\right).$$
```

> [!notation]
> - $\varepsilon$ — a small positive number.

## Proof

The source states the inequality for vectors of unit norm and cites Ball's introduction and the paper it numbers [46] for it; it does not prove it in the survey (Section 2). The passage above is the statement and the inequality as the source gives them.

## Remarks

- The source states the inequality for unit vectors in $\mathbb{R}^n$. Here the vectors have norm $\sqrt d$, so their inner product is $d$ times that of the unit vectors and the event $\lvert \langle x, x' \rangle \rvert < \varepsilon d$ is the same event as $\lvert \langle x/\sqrt d, x'/\sqrt d \rangle \rvert < \varepsilon$. The exponent is unchanged because the unit vectors live in the same dimension $d$.
- The probability is one minus a quantity that falls exponentially in $d$ for every fixed $\varepsilon$, so for a large dimension two independent directions are nearly orthogonal with probability close to one. It says nothing about vectors that are not independent, and nothing about a fixed pair of directions.
- The statement restricts no sizes: the inequality holds at every $d$, which is why the regime is listed as a part of the setup on which it does not depend. It is a statement about two draws and no target, model or algorithm, which is why those parts are listed there too.
