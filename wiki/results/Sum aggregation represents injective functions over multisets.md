---
type: result
summary: Over multisets of features from a countable set, a sum of per-element embeddings is injective, and every multiset function factors through it.
rigor: proved
kind: lemma
provenance: published
source: "[[xu2018how]]"
locator: "Lemma 5"
assumes: ["[[Countable input features]]"]
uses: ["[[Multiset]]"]
independent-of: [target, initialization, objective, algorithm, regime]
architectures: ["[[Graph neural networks]]"]
review: draft
---

Let the input features come from a countable set ([[Countable input features]]). There is a function $\zeta$ from the feature set to $\mathbb{R}^{q}$ such that the sum $\varsigma(M) = \sum_{w \in M} \zeta(w)$ is unique for each [[Multiset]] $M$ of bounded size — the sum is injective on multisets — and every multiset function $\gamma$ factors as $\gamma(M) = \chi(\varsigma(M))$ for some function $\chi$.

> [!notation]
> - $\zeta$ — the per-element embedding that the aggregator aggregates.
> - $\varsigma$ — the sum of the embeddings of the elements of a multiset.
> - $\gamma$ — an arbitrary multiset function.
> - $q$ — the dimension of the embedding space of $\zeta$.
> - $n_{\max}$ — the bound on the size of the multisets.
> - $\chi$ — the function that factors an arbitrary multiset function through $\varsigma$.
> - $\nu$ — the enumeration of the countable feature set in the proof.

```quote
Assume $\mathcal{X}$ is countable. There exists a function $f:\mathcal{X}\rightarrow\mathbb{R}^{n}$ so that $h(X)=\sum_{x\in X}f(x)$ is unique for each multiset $X\subset\mathcal{X}$ of bounded size. Moreover, any multiset function $g$ can be decomposed as $g\left(X\right)=\phi\left(\sum_{x\in X}f(x)\right)$ for some function $\phi$.
```

## Proof

The source proves it in its Appendix D. With $\nu$ an enumeration of the countable feature set and $n_{\max}$ a bound on the size of the multisets, $\zeta(w) = n_{\max}^{-\nu(w)}$ makes the sum unique: it is an $n_{\max}$-digit presentation of the multiset in one number. Defining $\chi$ by $\chi(\varsigma(M)) = \gamma(M)$ is well defined because $\varsigma$ is injective, and it gives the factorization.

## Remarks

"Bounded size" means all the multisets the aggregator meets have size below one common bound; in a GNN this holds for the neighborhoods of a fixed finite graph. The lemma is what makes the sum aggregator the building block of [[GIN's readout generalizes the WL subtree kernel|GIN]]: an MLP can approximate $\zeta$ and $\chi$ by the universal approximation theorem, so a sum over learned per-element embeddings represents any multiset function, in particular an injective one. The factorization is existential: it says an injective sum representation exists, not that training finds one.

The source writes the per-element function `f`, the sum `h`, the arbitrary multiset function `g` and the factor `\phi`; this wiki uses $\zeta$, $\varsigma$, $\gamma$ and $\chi$, because `f` is the model's output function, `\phi` the activation, and `g` and `h` are taken by other statements here. The quote keeps the source's letters.