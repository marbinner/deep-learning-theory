---
type: result
summary: For a non-decreasing positive function of a random variable, the probability that the variable exceeds a threshold is at most the ratio of the expected value of the function to its value at the threshold.
rigor: proved
kind: lemma
provenance: published
source: "[[zhang2021concentration]]"
locator: "Lemma 2.1"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
about: ["[[Concentration inequalities]]"]
review: draft
---

Let $Z$ be a real-valued random variable and let $h$ be a non-decreasing positive function. Then for every $\varepsilon \in \mathbb{R}$,

$$\mathbb{P}(Z \ge \varepsilon) \le \frac{\mathbb{E}[h(Z)]}{h(\varepsilon)}.$$

For a nonnegative $Z$, the choice $h(x) = x$ gives the first-moment form $\mathbb{P}(Z \ge \varepsilon) \le \mathbb{E}Z / \varepsilon$, and the choice $h(x) = x^2$ applied to the nonnegative variable $|Z - \mathbb{E}Z|$ gives Chebyshev's inequality.

```quote
Let $\varphi(x):\mathbb{R}\rightarrow\mathbb{R}^{+}$ be any non-decreasing positive function. For any real valued random variable (r.v.) $X,$
${P}(X\geq a)\leq\mathrm{E}[\varphi(X)]\frac{1}{\varphi(a)},~\forall~a\in\mathbb{R}.$
```

> [!notation]
> - $Z$ — a real-valued random variable.
> - $h$ — a non-decreasing positive function of $Z$.
> - $\varepsilon$ — the deviation threshold: the value whose exceedance is bounded.

## Proof

Since $h$ is non-decreasing and positive, the event $Z \ge \varepsilon$ implies $h(Z) \ge h(\varepsilon) > 0$, so

$$\mathbf{1}\{Z \ge \varepsilon\} \le \frac{h(Z)}{h(\varepsilon)}\,\mathbf{1}\{Z \ge \varepsilon\} \le \frac{h(Z)}{h(\varepsilon)}.$$

Taking expectations gives the bound. The source states the lemma in Section 2 and refers to Chapter 1 of Durrett (2019) for the proof.

## Remarks

- The source writes the function `\varphi`, the threshold `a` and the probability and expectation as `P` and `\mathrm{E}`; here the function is $h$, because $\varphi$ is the activation function throughout the wiki, and the threshold is $\varepsilon$.
- The inequality needs no independence and no moment beyond the one it displays. Every concentration bound on this page is obtained from it by a choice of $h$: an exponential gives Chernoff's inequality, and a quadratic gives Chebyshev's inequality, which the source records as Lemma 2.2.
