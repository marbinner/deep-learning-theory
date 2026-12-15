---
type: result
summary: "For any perturbation beyond the Gaussian-smoothing radius there is a base classifier consistent with the same class probabilities whose smoothed prediction changes."
rigor: proved
kind: theorem
provenance: published
source: "[[cohen2019certified]]"
locator: "Theorem 2"
assumes: ["[[Gaussian smoothing of a classifier]]"]
independent-of: [data, target, architecture, initialization, objective, regime]
uses: ["[[Certified radius]]"]
quantity: ["[[Certified radius]]"]
about: ["[[Certified robustness]]"]
review: draft
---

Let $f:\mathbb{R}^d\to\mathcal{Y}$ be any deterministic or random function and let $\xi\sim\mathcal{N}(0,\sigma^2 I)$ with $\sigma>0$. Let $g$ be the [[Gaussian smoothing of a classifier|Gaussian smoothing]] of $f$ at noise level $\sigma$. Fix an input $x$, a class $c\in\mathcal{Y}$ and numbers $a,u\in[0,1]$ with $a+u\le 1$ such that

$$\mathbb{P}\bigl(f(x+\xi)=c\bigr)\ge a\ge u\ge\max_{y\ne c}\mathbb{P}\bigl(f(x+\xi)=y\bigr),$$

and write $r=\frac{\sigma}{2}\bigl(\Phi^{-1}(a)-\Phi^{-1}(u)\bigr)$. Then for every perturbation $\delta$ with $\lVert\delta\rVert_2>r$, there exists a base classifier $f$ consistent with those class probabilities for which $g(x+\delta)\ne c$.

> [!notation]
> - $\delta$ — the perturbation added to the input.
> - $c$ — the class whose prediction is at issue at $x$.
> - $a$, $u$ — a lower bound on the probability of $c$ and an upper bound on the probability of every other single class under the Gaussian noise.
> - $\Phi^{-1}$ — the inverse of the standard normal cumulative distribution function.

```quote
Assume $\underline{p_{A}}+\overline{p_{B}}\leq 1$.
For any perturbation $\delta$ with $\|\delta\|_{2}>R$, there exists a base classifier $f$ consistent with the class probabilities (2) for which $g(x+\delta)\neq c_{A}$.
```

## Proof

The source proves it in Appendix A as a consequence of the proof of [[Randomized smoothing certifies an l2 radius]]: for any perturbation outside the radius, the worst-case base classifier constructed there is consistent with the class-probability bounds and makes the smoothed classifier predict another class at $x+\delta$.

## Remarks

- The theorem says that no larger $\ell_2$ radius is certified by the class probabilities alone: if the only information about $f$ is its class probabilities under the Gaussian noise at $x$, the $\ell_2$ ball of radius $r$ is the largest set on which the prediction is guaranteed to be constant. It does not say that a particular base classifier has this worst-case behavior.
- The source writes the noise vector as `\varepsilon` and the radius as `R`; this note writes $\xi$ and $r$. The quote keeps the source's letters.
