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

## Proof

The source proves the theorem in Appendix A, using the Neyman-Pearson lemma for the case of two classes and a corresponding Gaussian-tail argument for several classes; Section 3.1 gives the binary proof sketch, where the worst-case base classifier is a linear threshold whose decision boundary is normal to the perturbation.

## Remarks

- The source writes the noise vector as `\varepsilon` and the certified radius as `R`; this note writes the noise vector $\xi$ and the radius $r$, as the wiki reserves $R$ for the risk. The quote keeps the source's letters.
- No assumption is made about $f$: it can be any deterministic or random function from $\mathbb{R}^d$ to $\mathcal{Y}$, and the theorem says only what follows from the class probabilities under the Gaussian noise.
- The radius grows with the noise level $\sigma$ and with the gap between the top-class probability and the next class; it goes to infinity as $a\to 1$ and $u\to 0$.
