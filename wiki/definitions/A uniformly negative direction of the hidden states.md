---
type: definition
kind: property
summary: "A direction in the hidden-state space is uniformly negative for a set of hidden states if its inner product with every one of them is negative."
source: "[[gao2019representation]]"
locator: "Definition 1"
review: draft
---

A direction $v$ is a **uniformly negative direction** of a set of hidden states if its inner product with every one of them is negative. The set of uniformly negative directions of a given set of hidden states is convex.

```quote
We say that vector $v$ is a uniformly negative direction of $h_{i}$, $i=1,\cdots,M$, if $\langle v,h_{i}\rangle<0$ for all $i$.
```

> [!notation]
> - $v$ — a direction in the space of the hidden states, used here only for the property that its inner product with every hidden state is negative.

## Remarks

- The definition is the source's Definition 1, stated for the hidden states of one corpus in one layer of a generation model; this page uses it to say when the log-likelihood pulls an embedding without bound ([[The row of a word that does not occur in a tied model diverges]]) and when such a direction exists at all ([[The set of uniformly negative directions is nonempty exactly when the convex hull of the hidden states excludes the origin]]).
- The convexity of the set of uniformly negative directions is part A of the source's Theorem 1; it is what makes the embeddings of the words pulled this way crowd into one convex cone.
- The source writes the hidden states `h_i` and their number `M`; this note states the property in words, so it declares no letter for them.