---
type: result
summary: The probability that a random variable exceeds a threshold is bounded by the exponential tilt of its moment generating function, minimized over the tilt.
rigor: proved
kind: lemma
provenance: published
source: "[[zhang2021concentration]]"
locator: "Lemma 2.3"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
about: ["[[Concentration inequalities]]"]
review: draft
---

Let $Z$ be a real-valued random variable whose moment generating function is finite for some $s > 0$. Then for every $\varepsilon > 0$,

$$\mathbb{P}(Z \ge \varepsilon) \le \inf_{s>0} \left\{ \mathrm{e}^{-s\varepsilon} \, \mathbb{E}\left[\mathrm{e}^{sZ}\right] \right\}.$$

The same bound holds for the lower tail with $-Z$ in place of $Z$, so a two-sided bound is at most the sum of the two one-sided bounds.

```quote
Another application of Markov’s inequality is the Chernoff’s bound which is sharper by optimizing the upper bounds.

###### Lemma 2.3 (Chernoff’s inequality).

For a r.v. $X$ with $\mathrm{E}{e^{tX}}<\infty$,
$P(X\geq a)\leq{\inf}_{t>0}\left\{{{e^{-ta}}\mathrm{E}{e^{tX}}}\right\}.$
```

> [!notation]
> - $Z$ — a real-valued random variable.
> - $\varepsilon$ — the deviation threshold: the value whose exceedance is bounded.
> - $s$ — the argument of the moment generating function.

## Proof

By [[Markov's inequality]] with $h(x) = \mathrm{e}^{sx}$ for a fixed $s > 0$,

$$\mathbb{P}(Z \ge \varepsilon) = \mathbb{P}\left(\mathrm{e}^{sZ} \ge \mathrm{e}^{s\varepsilon}\right) \le \mathrm{e}^{-s\varepsilon} \, \mathbb{E}\left[\mathrm{e}^{sZ}\right].$$

The bound holds for every $s > 0$, so it holds for their infimum. The source gives the same proof as Proof 2.4.

## Remarks

- The source writes the variable `X`, the threshold `a` and the tilt `t`; here the variable is $Z$, the threshold is $\varepsilon$ and the tilt is $s$, because $t$ is training time throughout the wiki and $X$ is the matrix of training inputs.
- The infimum is often evaluated by bounding the logarithm of the moment generating function by a quadratic, which is what sub-Gaussianity supplies.
- The source notes that the same inequality holds with conditional expectations as well; it is the step that turns every bound on a moment generating function into a tail bound.
