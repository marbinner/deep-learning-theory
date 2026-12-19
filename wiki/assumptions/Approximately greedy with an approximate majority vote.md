---
type: assumption
summary: The learner is an approximately greedy algorithm with respect to a fixed distribution over the hypothesis class, and it outputs an approximate majority vote when the version space is pure enough.
axis: algorithm
source: "[[gonen2013efficient]]"
locator: "Definition 3, Definition 4"
review: draft
---

An algorithm is **$\alpha$-approximately greedy** with respect to a distribution $P$ over the hypothesis class if, at every iteration, the pool point it queries splits the current version space as evenly as the best pool point allows, up to the factor $\alpha$: the queried point is within $\alpha$ of the point that minimises the larger of the two probabilities of the version spaces that result. The algorithm **outputs a $\beta$-approximate majority vote** if, whenever the version space is pure enough — the majority vote on it has probability at least $\beta$ under $P$ — it outputs that majority vote as the labels of the whole pool.

```quote
An algorithm $\mathcal{A}$ is called $\alpha$-approximately greedy with respect to $P$, for $\alpha\geq 1$, if at each iteration $t=1,\ldots,T$, the pool example $x$ that $\mathcal{A}$ decides to query satisfies

$$P(V_{t,x}^{1})P(V_{t,x}^{-1})\geq\frac{1}{\alpha}\max_{\tilde{x}\in X}P(V_{t,\tilde{x}}^{1})P(V_{t,\tilde{x}}^{-1}),$$

and the output of the algorithm is $(h(x_{1}),\ldots,h(x_{m}))$ for some $h\in V_{T}$. [...] An algorithm $\mathcal{A}$ outputs a $\beta$-approximate majority vote for $\beta\in(\frac{1}{2},1)$ if whenever there exists a labeling $Z:X\rightarrow\{\pm 1\}$ such that $\prob_{h\sim P}[Z\Lleftarrow h\mid h\in V_{T}]\geq\beta$, $\mathcal{A}$ outputs $Z$.
```

> [!notation]
> - $\alpha$ — the approximation factor of the greedy rule: the queried point splits the version space within this factor of the best split.
> - $\beta$ — the purity threshold of the approximate majority vote: the algorithm outputs the majority vote once the version space gives it probability at least $\beta$ under $P$.
> - $P$ — a distribution over the hypothesis class: the fixed distribution that measures the version spaces.
> - $V_t$ — the version space after $t$ queries: the hypotheses of the class consistent with every label seen.

## Remarks

- The source defines the greedy rule in Definition 3 and the approximate majority vote in Definition 4 of its Section 3, and writes the distribution over the class as `P`; the wiki keeps both. The source's greedy rule measures a split by the product of the two version-space probabilities, which is maximised when the split is even.
- The theorem of [[An approximately greedy learner matches the optimal label complexity up to a log factor]] holds for every algorithm that satisfies both conditions; the source shows the majority-vote condition is necessary: an approximately greedy algorithm that does not output it can need a factor $\frac{m}{\lceil\log m\rceil}$ more labels than the best learner on thresholds on the line (Theorem 6 of the source).
- The condition is on the algorithm, not on the data or the target: it says nothing about how the pool was drawn or which hypothesis labels it.