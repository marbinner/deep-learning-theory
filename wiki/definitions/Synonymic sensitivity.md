---
type: definition
kind: quantity
summary: The change in a layer's representation when the representation of a feature is exchanged for an equivalent one, divided by the change between two unrelated inputs, so that it falls to zero as the layer becomes invariant.
source: "[[cagnetta2023how]]"
locator: "Section II.1, Eq. (8)"
review: draft
---

Let $h^{(l)}(x)$ be the vector of activations of layer $l$ of a network on the input $x$ of a task, and let $P_k$ be an operator that replaces every level-$k$ tuple, that is every $s$-tuple of level-$k$ features, by one of its $q - 1$ synonyms, chosen uniformly at random. A level-$k$ tuple is the representation that the rules give a level-$(k+1)$ feature, so that the level-$1$ tuples are the patches of the input. The **synonymic sensitivity** of layer $l$ to exchanges of level-$k$ synonyms is

$$\varsigma_{l,k} = \frac{\bigl\langle \lVert h^{(l)}(x) - h^{(l)}(P_k x) \rVert^2 \bigr\rangle_{x,\, P_k}}{\bigl\langle \lVert h^{(l)}(x) - h^{(l)}(x') \rVert^2 \bigr\rangle_{x,\, x'}},$$

where the average in the numerator is over inputs of the task and over the exchanges of synonyms, and the average in the denominator is over pairs of inputs.

The quantity is close to one when the representation of the layer changes under an exchange of synonyms as much as it changes between two unrelated inputs, and close to zero when the layer is invariant to the exchange. A layer that is invariant to exchanges of level-$k$ synonyms has collapsed the $q$ synonyms of every level-$(k+1)$ feature to one representation.

> [!notation]
> - $h^{(l)}(x)$ — the vector of activations of layer $l$ of the network on the input $x$.
> - $P_k$ — the operator that replaces every level-$k$ tuple, an $s$-tuple of level-$k$ features, by one of its synonyms, chosen uniformly at random.
> - $\varsigma_{l,k}$ — the synonymic sensitivity of layer $l$ to exchanges of level-$k$ synonyms.
> - $q$ — the number of synonyms of a feature: the number of distinct representations that the rules give it.
> - $s$ — the branching factor: the number of features in one representation of a feature, and the length of an input patch.

```quote
Mathematically, we define $S_{k,l}$ as the sensitivity of the $k$-th layer representation of a deep network with respect to exchanges of synonymous $s$-tuples of level-$l$ features. [...] where: $f_{k}$ is the sequence of activations of the $k$-th layer in the network; $P_{l}$ is an operator that replaces all the level-$l$ tuples with one of their $m-1$ synonyms chosen uniformly at random
```

## Remarks

- The source writes `S_{k,l}` with the layer first and the level second, `f_k` for the activations of the layer and `P_l` for the operator. This note keeps the order and writes $\varsigma_{l,k}$ with the wiki's layer index $l$ first and the level $k$ second, and $h^{(l)}$ and $P_k$ for the other two.
- The source measures the sensitivity on a test set of at most $1{,}000$ examples, the smaller of that and the number of data not used for training (Appendix A.3), and reports it for the second layer at the first level, $S_{2,1}$, because a single linear transformation of the input cannot be invariant to the exchanges in general (Section II.1).
- The quantity is defined for a network on a task of the [[Random hierarchy model (definition)]], since the synonyms are the ones that the composition rules give. It is not a property of the network alone.
