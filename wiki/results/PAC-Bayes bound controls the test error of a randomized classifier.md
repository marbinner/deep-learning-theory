---
type: result
summary: For any distribution over hypotheses, with high probability over the training set the test error is close to the training error plus a term in the divergence from a prior, divided by the sample size.
rigor: proved
kind: theorem
provenance: published
source: "[[dziugaite2017computing]]"
locator: "Theorem 2.3"
assumes: ["[[Training set drawn independently from the data distribution]]"]
independent-of: [target, architecture, initialization, objective, algorithm, regime]
models: []
architectures: []
review: draft
---

Let $\mathcal{H}$ be a set of hypotheses and let $\mathcal{D}$ be the distribution of the data, with the training set $S$ drawn from it under [[Training set drawn independently from the data distribution]]. Fix a prior $P$ on $\mathcal{H}$ and a confidence $\delta > 0$, and draw $n$ examples i.i.d. from $\mathcal{D}$. Then, with probability at least $1 - \delta$ over $S$, for every distribution $Q$ on $\mathcal{H}$,

$$\operatorname{KL}\bigl(\hat e(Q, S) \,\lVert\, e(Q)\bigr) \le \frac{\operatorname{KL}(Q \,\lVert\, P) + \log\frac{n}{\delta}}{n - 1} ,$$

where $\hat e(Q, S)$ is the average training error of the hypotheses drawn from $Q$ on $S$ and $e(Q)$ is the average test error of those hypotheses.

> [!notation]
> - $Q$ — a distribution over hypotheses: the randomized classifier.
> - $P$ — a prior: a distribution over hypotheses fixed before the data is seen.
> - $\hat e(Q, S)$ — the average training error over the hypotheses drawn from $Q$ on the sample $S$.
> - $e(Q)$ — the average test error over the hypotheses drawn from $Q$.
> - $\delta$ — the confidence: the bound holds with probability at least $1 - \delta$.

```quote
Theorem 2.3 (PAC-Bayes [ McA99 , LS01 ] ) .

For every $\delta>0$, $m\in\mathbb{N}$, distribution $\mu$ on $\mathbb{R}^{k}\times\{-1,1\}$, and distribution $P$ on $\mathcal{H}$, with probability at least $1-\delta$ over $S_{m}\sim\mu^{m}$, for all distributions $Q$ on $\mathcal{H}$,

$$\mathrm{KL}(\hat{e}(Q,S_{m})||e(Q))\leq\frac{\mathrm{KL}(Q||P)+\log\frac{m}{\delta}}{m-1}.$$
```

## Proof

The source states the bound as Theorem 2.3 and attributes it to McAllester (1999) in the form of Langford and Seeger (2001).

## Remarks

- The source writes the sample size as $m$; here it is $n$ to match the wiki's notation.
- The bound is on the expected test error of a *randomized* classifier $Q$, not of a single hypothesis. [[dziugaite2017computing]] optimize it over $Q$ obtained from the SGD solution, and the bounds they compute are data-dependent (Section 1).
- The bound is the one [[dziugaite2017computing]] optimize to obtain the first explicit non-vacuous numerical generalization bounds for deep networks in the modern deep-learning regime, where the number of parameters eclipses the number of training examples.

