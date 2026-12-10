---
type: result
summary: The mean aggregator over a multiset of features takes the same value on exactly those multisets that have the same distribution of elements, so it cannot see how many times each element occurs.
rigor: proved
kind: corollary
provenance: published
source: "[[xu2018how]]"
locator: "Corollary 8"
assumes: ["[[Countable input features]]"]
uses: ["[[Multiset]]"]
independent-of: [target, initialization, objective, algorithm, regime]
architectures: ["[[Graph neural networks]]"]
review: draft
---

Let $\mathcal{X}$ be countable ([[Countable input features]]). There is a function $\zeta$ from $\mathcal{X}$ to $\mathbb{R}^q$ such that for the mean aggregator $\operatorname{MEAN}(M) = \frac{1}{|M|} \sum_{w \in M} \zeta(w)$, two [[Multiset]]s $M_1$ and $M_2$ have $\operatorname{MEAN}(M_1) = \operatorname{MEAN}(M_2)$ if and only if they have the same distribution of elements: assuming $|M_2| \ge |M_1|$, $M_1 = (E, \mu)$ and $M_2 = (E, \rho \cdot \mu)$ for some integer $\rho \ge 1$. The mean thus identifies a multiset with the proportions of its elements and nothing more.

> [!notation]
> - $\operatorname{MEAN}$ — the mean aggregator over the embeddings of the elements of a multiset.
> - $\zeta$ — the per-element embedding that the aggregator aggregates.
> - $q$ — the dimension of the embedding space of $\zeta$.
> - $\rho$ — the factor by which every multiplicity of $M_2$ exceeds that of $M_1$ when the two have the same distribution.
> - $\beta$ — a bound on the multiset sizes in the proof.
> - $\nu$ — the enumeration of the countable feature set in the proof.

```quote
Assume $\mathcal{X}$ is countable. There exists a function $f:\mathcal{X}\rightarrow\mathbb{R}^{n}$ so that for $h(X)=\frac{1}{|X|}\sum_{x\in X}f(x)$, $h(X_{1})=h(X_{2})$ if and only if multisets $X_{1}$ and $X_{2}$ have the same distribution. That is, assuming $|X_{2}|\geq|X_{1}|$, we have $X_{1}=(S,m)$ and $X_{2}=(S,k\cdot m)$ for some $k\in\mathbb{N}_{\geq 1}$.
```

## Proof

The source proves it in its Appendix G. If the two multisets have the same distribution, $M_2 = (E, \rho \cdot \mu)$ with $\mu$ the multiplicity of $M_1$ as in [[Multiset]], then $|M_2| = \rho |M_1|$ and the sum over $M_2$ is $\rho$ times the sum over $M_1$, so the two means are equal. For the converse, $\zeta(w) = \beta^{-2\nu(w)}$ with $\nu$ an enumeration of $\mathcal{X}$ and $\beta$ a bound on the multiset sizes makes the mean unique for each distribution: the coordinates of $\beta^{-2\nu(w)}$ keep the proportions of the elements apart.

## Remarks

The corollary is an equivalence about what the mean can and cannot see, stated for the aggregator itself; in a GNN the features fed to the mean are learned, and the source notes that "when node features are diverse and rarely repeat, the mean aggregator is as powerful as the sum aggregator". It explains the source's experiments: mean-aggregating GNNs fail on the Reddit datasets, where every node carries the same feature, but perform well on node classification where features are rich (its Sections 5.3 and 7). The aggregator is still well defined as a multiset function — it is permutation invariant — it is just not injective.

The source writes the per-element function `f`, the multiset $X$ with multiplicity `m` and the scaling `k`; this wiki uses $\zeta$, $M$ with $\mu$ and $\rho$, because `f` is the model's output function and `m`, `k` are taken. The quote keeps the source's letters.