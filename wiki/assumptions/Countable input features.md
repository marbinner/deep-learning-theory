---
type: assumption
summary: The node input features come from a countable set, so that distinctness of inputs can be characterized by injectivity.
axis: data
source: "[[xu2018how]]"
locator: "Section 3"
review: draft
---

The input feature of every node of the input graph lies in a countable set.

> [!notation]
> - $v$ — a node of the input graph.

```quote
Throughout the paper, we assume node input features are from a countable universe. For finite graphs, node feature vectors at deeper layers of any fixed model are also from a countable universe.
```

## Remarks

Countability is what lets the paper characterize a function's power by injectivity: "For countable sets, injectiveness well characterizes whether a function preserves the distinctness of inputs" ([[xu2018how]], after its Theorem 3). The paper allows the set of input features to be a subset of an uncountable set such as $\mathbb{R}^n$, so one-hot encodings and categorical features are included; continuous features on all of $\mathbb{R}^n$ are explicitly left to future work.

The source writes the set of input features $\mathcal{X}$; this wiki reserves that symbol for the input space of a learning problem, so the statement here speaks of "a countable set" and the results that use it say what the set is.
