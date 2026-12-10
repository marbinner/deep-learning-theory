---
type: result
summary: The max aggregator over a multiset of features takes the same value on exactly those multisets that have the same underlying set, so it sees neither multiplicities nor proportions.
rigor: proved
kind: corollary
provenance: published
source: "[[xu2018how]]"
locator: "Corollary 9"
assumes: ["[[Countable input features]]"]
uses: ["[[Multiset]]"]
independent-of: [target, initialization, objective, algorithm, regime]
architectures: ["[[Graph neural networks]]"]
review: draft
---

Let $\mathcal{X}$ be countable ([[Countable input features]]). There is a function $\zeta$ from $\mathcal{X}$ to $\mathbb{R}^\infty$ such that for the max aggregator $\operatorname{MAX}(M) = \max_{w \in M} \zeta(w)$, two [[Multiset]]s $M_1$ and $M_2$ have $\operatorname{MAX}(M_1) = \operatorname{MAX}(M_2)$ if and only if they have the same underlying set of distinct elements. The max thus reduces a multiset to a set: it sees which elements occur, neither how many times nor in what proportion.

> [!notation]
> - $\operatorname{MAX}$ — the max aggregator over the embeddings of the elements of a multiset.
> - $\zeta$ — the per-element embedding that the aggregator aggregates.
> - $\nu$ — the enumeration of the countable feature set in the proof.

```quote
Assume $\mathcal{X}$ is countable. Then there exists a function $f:\mathcal{X}\rightarrow\mathbb{R}^{\infty}$ so that for $h(X)=\max_{x\in X}f(x)$, $h(X_{1})=h(X_{2})$ if and only if $X_{1}$ and $X_{2}$ have the same underlying set.
```

## Proof

The source proves it in its Appendix H. Multisets with the same underlying set have the same maximum by definition. For the converse, $\zeta$ maps each element to its one-hot vector in $\mathbb{R}^\infty$ (coordinate $\nu(w)$ equal to $1$, the rest $0$); the maximum of one-hot vectors has a $1$ exactly at the coordinates of the elements that occur, so it determines the underlying set.

## Remarks

Like the mean, the max is a well-defined permutation-invariant multiset function that is not injective. The source suggests it suits tasks where identifying representative elements — the "skeleton" — matters more than the exact structure or its distribution, and cites the empirical finding that max-pooling learns the skeleton of a 3D point cloud and is robust to noise and outliers. In a GNN the features fed to the max are learned; the corollary bounds what the aggregator itself can see.

The source writes the per-element function `f` and the multiset $X$; this wiki uses $\zeta$ and $M$, because `f` is the model's output function. The quote keeps the source's letters.