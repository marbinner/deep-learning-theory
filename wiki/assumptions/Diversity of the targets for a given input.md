---
type: assumption
summary: For each input, repeated sampling of the set of candidate targets yields enough distinct targets that the differences of their context vectors span the representation space.
axis: [data, target]
source: "[[roeder2021linear]]"
locator: "Section 3.2, the diversity condition"
review: draft
---

For every input $x$, the set $\mathcal{T}$ of [[Canonical discriminative model family|candidate targets]] is drawn from a distribution that puts positive probability on enough values: repeated sampling of $\mathcal{T}$ yields $M$ pairs of targets $(y_1^{(i)}, y_2^{(i)})$ such that the two matrices whose $i$-th columns are $c(y_1^{(i)}) - c(y_2^{(i)})$ and $c'(y_1^{(i)}) - c'(y_2^{(i)})$ are both invertible. Here $M$ is the dimension of the representation, and $c$ and $c'$ are the context maps of the two models that are compared.

In words: the candidate targets are diverse enough that their context vectors span the space of representations. When the model is a supervised classifier with $K$ classes, the set is fixed and of size $K$, and the condition needs $K \geq M + 1$.

```quote
We assume that for any $(\bm{\theta}^{\prime},\bm{\theta}^{*})$ for which it holds that $p^{\prime}=p^{*}$, and for any given ${\mathbf{x}}$, we assume that by repeated sampling $\mathbf{S}\sim p_{\mathcal{D}}(\mathbf{S}|{\mathbf{x}})$ and picking ${\mathbf{y}}_{A},{\mathbf{y}}_{B}\in\mathbf{S}$, we can construct a set of $M$ distinct tuples $\{({\mathbf{y}}^{(i)}_{A},{\mathbf{y}}^{(i)}_{B})\}_{i=1}^{M}$ such that the matrices $\mathbf{L}^{\prime}$ and $\mathbf{L}^{*}$ are invertible [...] We refer to this as the diversity condition; see Section 3.3 for discussion.
```

## Remarks

The condition is joint on the data and the target: it constrains how the set of candidate targets is distributed given the input, and it constrains the targets themselves, so it restricts both parts of the setup. The source says that for randomly initialized deep networks it is a mild assumption, because the $M$ difference vectors fail to be linearly independent only on a set of measure zero.

The condition depends on the model that is being compared, since the matrices contain the context maps of the two models. The source notes that in the case of self-supervised learning, where the set of candidates is stochastic, there is typically a diversity of values.
