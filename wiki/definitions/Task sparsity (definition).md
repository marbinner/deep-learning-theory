---
type: definition
kind: property
summary: "A next-token prediction task has sparsity s when the token to be predicted at every position depends on at most s of the preceding tokens, and s does not grow with the sequence length."
axis: target
source: "[[golowich2025role]]"
locator: "Section 1, contributions; Definition 3.2"
review: draft
---

A next-token prediction task has **task sparsity** $s$ when the token to be predicted at every position depends on at most $s$ of the preceding tokens, and $s$ does not grow with the sequence length. The source defines the property for distributions, as $k$-sparse planted correlations (Definition 3.2 of [[golowich2025role]], which writes the number as `k`): most tokens of a sequence are drawn from a background distribution, and $s$ planted tokens drawn from a correlated distribution carry the information the label depends on. The property says nothing about which tokens those are; the source's experiments measure it by varying the number between the training and the test distribution.

```quote
we introduce a class of data distributions, namely those with sparse planted correlations (Definition 3.2), which, roughly speaking, captures the property observed in many synthetic and natural language tasks that each token to be predicted depends on a small number $k$ of previous tokens, which we call the sparsity. [...] As long as the sparsity $k$ does not grow with the sequence length, then a simple class of models generalizing attention heads (namely, sparse functional attention; Definition 3.3) has provable length generalization (Theorem 4.3).
```

> [!notation]
> - $s$ — the sparsity: the number of previous tokens on which the predicted token depends, held fixed as the sequence length grows.

## Remarks

- The property is of the task and of the distribution, not of the network.
- The source's theory reads $s$ as the parameter that controls length generalization: the guarantee of Theorem 4.3 of [[golowich2025role]] holds for a local and relative sparse functional attention class on a $k$-sparse planted correlation ensemble satisfying realizability and the coverage condition, when the sparsity does not grow with the length and is at most the locality bound, and for training and test lengths whose difference is a multiple of the locality bound with the training length at least four times that bound; its experiments on sparse parity show the accuracy collapsing as soon as the test sparsity passes the training sparsity.