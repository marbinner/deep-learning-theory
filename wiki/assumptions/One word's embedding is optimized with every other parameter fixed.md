---
type: assumption
axis: objective
summary: "The log-likelihood of the corpus is maximized over the embedding of one word with every other parameter fixed, so the hidden states are constants of the optimization."
source: "[[gao2019representation]]"
locator: "Section 4.1"
review: draft
---

The objective is the log-likelihood of the corpus, maximized over the embedding of one word while every other parameter is fixed and well-optimized, so the hidden states at which the corpus predicts each of its tokens are constants: the optimization is that of one row of the tied embedding matrix against fixed hidden states. The condition says nothing about the architecture that produced the hidden states, the corpus, or how those hidden states were learned.

```quote
We focus on the optimization process of $w_{N}$ and assume all other parameters are fixed and well-optimized.
```

## Remarks

- The condition is the source's own restriction for its analysis of a word that does not appear in the corpus (its Section 4.1), extended in its Section 4.2 to a rare word; the paper itself notes that an $\ell_2$ penalty rules out the unbounded optimum it then proves (its Sections 4.1 and 4.2).
- The condition restricts the objective only: the same corpus can be used to train every parameter jointly, which no statement on this page claims.
- The hidden states of a trained model are not fixed during joint training; the condition describes the sub-problem the source optimizes, not a property of training runs.