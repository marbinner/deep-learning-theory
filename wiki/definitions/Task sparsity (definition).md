---
type: definition
kind: property
summary: "A next-token prediction task has sparsity s when the token to be predicted at every position depends on at most s of the preceding tokens, and s does not grow with the sequence length."
axis: target
source: "[[golowich2025role]]"
locator: "Section 1, contribution (T1)"
review: draft
---

For a next-token prediction task, a model has **task sparsity** $s$ when the token to be predicted at every position depends on at most $s$ of the preceding tokens, and $s$ does not grow with the sequence length. The source defines the property for distributions, as $k$-sparse planted correlations (Definition 3.2 of [[golowich2025role]], which writes the number as `k`): most tokens of a sequence are drawn from a background distribution, and $s$ planted tokens drawn from a correlated distribution carry the information the label depends on. The property says nothing about which tokens those are; the source's experiments measure it by varying the number between the training and the test distribution.

> [!notation]
> - $s$ — the sparsity: the number of previous tokens on which the predicted token depends, held fixed as the sequence length grows.

## Remarks

- The property is of the task and of the distribution, not of the network: a network can depend on more tokens than $s$ and still length-generalize, and one that depends on exactly $s$ can fail to, as [[Length generalization (definition)]] says.
- The source's theory reads $s$ as the parameter that controls length generalization: the guarantee of Theorem 4.3 of [[golowich2025role]] holds when the number does not grow with the length and the training length is large compared with the locality bound, and its experiments on sparse parity show the accuracy collapsing as soon as the test sparsity passes the training sparsity.