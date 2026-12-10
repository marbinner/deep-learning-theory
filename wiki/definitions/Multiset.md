---
type: definition
kind: object
summary: A set that allows an element to occur several times, recorded by a multiplicity for each distinct element.
source: "[[xu2018how]]"
locator: "Definition 1"
review: draft
---

A **multiset** is a pair $M = (E, \mu)$ where $E$ is the set of its distinct elements and $\mu$ maps each element of $E$ to a multiplicity in $\mathbb{N}_{\ge 1}$, the number of times it occurs in $M$. Two multisets are equal when they have the same elements with the same multiplicities.

> [!notation]
> - $M$ — a multiset, as a pair $(E, \mu)$ of its distinct elements and its multiplicities.
> - $E$ — the set of distinct elements of a multiset $M$.
> - $\mu$ — the multiplicity of each element of a multiset.

```quote
A multiset is a generalized concept of a set that allows multiple instances for its elements. More formally, a multiset is a 2-tuple $X=(S,m)$ where $S$ is the underlying set of $X$ that is formed from its distinct elements, and $m:S\rightarrow\mathbb{N}_{\geq 1}$ gives the multiplicity of the elements.
```

## Remarks

Multisets are the right objects for [[Message-passing GNN|message-passing GNNs]]: the neighbors of a node form a multiset of feature vectors, because different neighbors can carry the same vector. The same feature can occur twice, so the aggregation over the neighborhood has to see multiplicities, and an aggregator that forgets them — the mean sees only proportions, the max only which elements occur — is strictly less powerful ([[Mean aggregation identifies multisets with the same distribution]], [[Max aggregation identifies multisets with the same underlying set]]).

The source writes a multiset as a pair $(S, m)$ with $S$ its distinct elements; this wiki reserves $S$ for the training sample and $X$ for the matrix of training inputs, so the symbols are $M$, $E$ and $\mu$ here. The quote keeps the source's letters.
