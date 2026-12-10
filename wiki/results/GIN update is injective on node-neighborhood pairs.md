---
type: result
summary: The GIN update, a sum of the node's own and neighbor features passed through an MLP, is an injective function of the pair (node, neighborhood), so GIN meets the conditions of Theorem 3.
rigor: proved
kind: corollary
provenance: published
source: "[[xu2018how]]"
locator: "Corollary 6"
assumes: ["[[Countable input features]]", "[[Message-passing GNN]]"]
uses: ["[[Multiset]]"]
independent-of: [target, initialization, objective, algorithm, regime]
architectures: ["[[Graph neural networks]]"]
review: draft
---

Let the input features come from a countable set ([[Countable input features]]). There is a function $\zeta$ from the feature set to $\mathbb{R}^q$ such that, for infinitely many choices of $\varepsilon$ — including every irrational number — the map $\varsigma(c, M) = (1+\varepsilon) \cdot \zeta(c) + \sum_{w \in M} \zeta(w)$ is unique for each pair $(c, M)$ of a feature $c$ and a [[Multiset]] $M$ of bounded size, and every function $\gamma$ of such a pair factors as $\gamma(c, M) = \chi(\varsigma(c, M))$. The [[Message-passing GNN|GIN]] layer $h_v^{(l)} = \operatorname{MLP}^{(l)}((1+\varepsilon^{(l)}) \cdot h_v^{(l-1)} + \sum_{u \in N_G(v)} h_u^{(l-1)})$ realizes exactly this map, so its aggregation and update are injective and GIN satisfies [[Injective aggregation and readout]].

> [!notation]
> - $c$ — a feature of the countable set, the node's own feature.
> - $\zeta$ — the per-element embedding that the aggregator aggregates.
> - $\varsigma$ — the sum of the embeddings of the elements of a multiset.
> - $\varepsilon$ — the weight on the node's own feature against the sum over its neighbors; any irrational value makes the map injective.
> - $q$ — the dimension of the embedding space of $\zeta$.
> - $\gamma$ — an arbitrary multiset function.
> - $\chi$ — the function that factors an arbitrary multiset function through $\varsigma$.
> - $\operatorname{MLP}^{(l)}$ — the multi-layer perceptron of layer $l$ of GIN.
> - $\beta$ — a bound on the multiset sizes in the proof.
> - $\nu$ — the enumeration of the countable feature set in the proof.

```quote
Assume $\mathcal{X}$ is countable. There exists a function $f:\mathcal{X}\rightarrow\mathbb{R}^{n}$ so that for infinitely many choices of $\epsilon$, including all irrational numbers, $h(c,X)=(1+\epsilon)\cdot f(c)+\sum_{x\in X}f(x)$ is unique for each pair $(c,X)$, where $c\in\mathcal{X}$ and $X\subset\mathcal{X}$ is a multiset of bounded size. Moreover, any function $g$ over such pairs can be decomposed as $g\left(c,X\right)=\varphi\left(\left(1+\epsilon\right)\cdot f(c)+\sum_{x\in X}f(x)\right)$ for some function $\varphi$.
```

## Proof

The source proves it in its Appendix E, following the proof of its Lemma 5. With $\zeta(w) = \beta^{-\nu(w)}$ as there, an equality $\varsigma(c, M) = \varsigma(c', M')$ for two different pairs splits into two cases: $c' = c$ with $M' \neq M$, which the injectivity of the sum rules out; and $c' \neq c$, which rearranges to $\varepsilon \cdot (\zeta(c) - \zeta(c'))$ equal to a rational number, impossible for irrational $\varepsilon$ because $\zeta(c) - \zeta(c')$ is a nonzero rational. Defining $\chi$ by $\chi(\varsigma(c,M)) = \gamma(c,M)$ gives the factorization.

## Remarks

The source draws two variants from this: GIN-$\varepsilon$, which learns $\varepsilon$ by gradient descent, and GIN-0, which fixes $\varepsilon = 0$. Fixing $\varepsilon = 0$ drops the irrationality argument, and the source notes that "there exist certain (somewhat contrived) graphs that GIN-$\varepsilon$ can distinguish but GIN-0 cannot", so GIN-0 is slightly less powerful in theory. In practice GIN-0 fits the training data as well and generalizes slightly better (its Section 7). The MLP that stands for $\zeta$ and $\chi$ approximates them by the universal approximation theorem; the corollary itself is about what exists, not about what training finds.

The source writes the weight $\varepsilon$ and the factor $\varphi$; this wiki writes $\varepsilon$ and $\chi$, because $\varphi$ is the activation and $\varepsilon$ the source's spelling of the wiki's $\varepsilon$. The quote keeps the source's letters.