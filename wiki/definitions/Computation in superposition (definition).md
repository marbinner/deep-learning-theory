---
type: definition
kind: property
summary: A layer computes in superposition when it has fewer neurons than the features it computes.
source: "[[adler2024complexity]]"
locator: "Section 2.2"
review: draft
---

A layer **computes in superposition** when the number $Q$ of features it computes is larger than the number $m$ of its neurons, so that $m < Q$. A network computes in superposition when each of its layers does. The features are the functions of the input that the layer's outputs determine; a layer that merely carries features through without computing new ones is the case of [[Superposition (definition)|superposition]] in storage, and this definition is about the layer that produces them.

> [!notation]
> - $Q$ — the number of features that a layer computes.
> - $N$ — the number of features.

```quote
Note that $n$ (the input dimension) need not equal $m$ (the number of Boolean input variables) or $m^{\prime}$ (the number of Boolean formulas being computed). Instead, the $n$-vector input encodes the $m$ variables under feature sparsity $v$. We say a layer computes in superposition if $n<m^{\prime}$, and an MLP computes in superposition if every layer does.
```

## Remarks

The paper writes `n` for the number of neurons and `m'` for the number of features computed; this page writes $m$ for the width, which is the number of neurons, and $Q$ for the number of features computed, because $n$ is the number of training examples and $m$ is the width in this wiki's notation. The paper's `m`, the number of input features, is $N$ here.

Computing in superposition is not the same as representing in superposition: a layer can hold $N > m$ features in its activations without computing any of them, and the interesting question is how many features it can produce. The gap between the two is the subject of [[Computing features in superposition needs a parameter description that grows with the number of features]].
