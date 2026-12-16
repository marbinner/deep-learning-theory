---
type: result
summary: "A Gaussian-smoothed classifier predicts the top class throughout an l2 ball whose radius is set by the gap between the top-class probability and the next-largest class probability."
rigor: proved
kind: theorem
provenance: published
source: "[[cohen2019certified]]"
locator: "Theorem 1"
assumes: ["[[Gaussian smoothing of a classifier]]"]
independent-of: [data, target, architecture, initialization, objective, regime]
uses: ["[[Certified radius]]"]
shows: ["[[Certified robustness (definition)]]"]
quantity: ["[[Certified radius]]"]
review: draft
---

Let $f:\mathbb{R}^d\to\mathcal{Y}$ be any deterministic or random function and let $\xi\sim\mathcal{N}(0,\sigma^2 I)$ with $\sigma>0$. Let $g$ be the [[Gaussian smoothing of a classifier|Gaussian smoothing]] of $f$ at noise level $\sigma$. Fix an input $x$, a class $c\in\mathcal{Y}$ and numbers $a,u\in[0,1]$ such that

$$\mathbb{P}\bigl(f(x+\xi)=c\bigr)\ge a\ge u\ge\max_{y\ne c}\mathbb{P}\bigl(f(x+\xi)=y\bigr).$$

Then $g(x+\delta)=c$ for every perturbation $\delta$ with $\lVert\delta\rVert_2<r$, where

$$r=\frac{\sigma}{2}\bigl(\Phi^{-1}(a)-\Phi^{-1}(u)\bigr).$$

Thus the smoothed classifier is [[Certified robustness (definition)|certifiably robust]] at $x$ with [[Certified radius|certified radius]] at least $r$.

> [!notation]
> - $\delta$ — the perturbation added to the input.
> - $c$ — the class whose prediction is certified at $x$.
> - $a$, $u$ — a lower bound on the probability of $c$ and an upper bound on the probability of every other single class under the Gaussian noise.
> - $\Phi^{-1}$ — the inverse of the standard normal cumulative distribution function.

```quote
Let $f:\mathbb{R}^{d}\to\mathcal{Y}$ be any deterministic or random function, and let $\varepsilon\sim\mathcal{N}(0,\sigma^{2}I)$.
Let $g$ be defined as in (1).
Suppose $c_{A}\in\mathcal{Y}$ and $\underline{p_{A}},\overline{p_{B}}\in[0,1]$ satisfy:

$\displaystyle\mathbb{P}(f(x+\varepsilon)=c_{A})\geq\underline{p_{A}}\geq\overline{p_{B}}\geq\max_{c\neq c_{A}}\mathbb{P}(f(x+\varepsilon)=c)$

(2)

Then $g(x+\delta)=c_{A}$ for all $\|\delta\|_{2}<R$, where

$\displaystyle R=\frac{\sigma}{2}(\Phi^{-1}(\underline{p_{A}})-\Phi^{-1}(\overline{p_{B}}))$

(3)
```

```figure
id: randomized-smoothing-certified-radius
title: Certified radius *r* against the top-class lower bound *a*, at noise level *σ* and runner-up bound *u*
about: The certified l2 radius r = (σ/2)(Φ⁻¹(a) − Φ⁻¹(u)) of Theorem 1, Eq. (3), of Cohen, Rosenfeld and Kolter, Certified Adversarial Robustness via Randomized Smoothing (2019), in the symbols of the statement. The curve is drawn for a from 0.1 to 0.999, with u = 0.1 and σ = 1 by default, and is blank where a < u, where the theorem's condition a ≥ u does not hold. The vertical line is the boundary a = u.
x: top-class probability *a* | 0.1 .. 0.999
y: certified radius *r* | 0 .. 3
control: sigma | noise level *σ* | 0.1 .. 2 step 0.1 | 1
control: u | runner-up bound *u* | 0.01 .. 0.4 step 0.01 | 0.1
let: ia = root(t, -8, 8, (1 + erf(t / sqrt(2))) / 2 - x)
let: iu = root(t, -8, 8, (1 + erf(t / sqrt(2))) / 2 - u)
series: certified radius *r* | if(x >= u, sigma * (ia - iu) / 2, nan)
rule: x = u | *a* = *u*
```

## Proof

The source proves the theorem in Appendix A, using the Neyman-Pearson lemma for the case of two classes and a corresponding Gaussian-tail argument for several classes; Section 3.1 gives the binary proof sketch, where the worst-case base classifier is a linear threshold whose decision boundary is normal to the perturbation.

## Remarks

- The source writes the noise vector as `\varepsilon` and the certified radius as `R`; this note writes the noise vector $\xi$ and the radius $r$, as the wiki reserves $R$ for the risk. The quote keeps the source's letters.
- No assumption is made about $f$: it can be any deterministic or random function from $\mathbb{R}^d$ to $\mathcal{Y}$, and the theorem says only what follows from the class probabilities under the Gaussian noise.
- The radius grows with the noise level $\sigma$ and with the gap between the top-class probability and the next class; it goes to infinity as $a\to 1$ and $u\to 0$.
