---
type: assumption
summary: At most s of the Boolean features are active on any one input, with s much smaller than the number of features and the width.
axis: data
source: "[[hanni2024mathematical]]"
locator: "Section 2.1"
review: draft
---

The input is a vector of $N$ Boolean features, and at most $s$ of them are one on any input, with $s$ much smaller than both $N$ and the width $m$ of the network. The number of active features is what the two papers call the sparsity; the features themselves need not be independent, and nothing is assumed about which of them are active together.

> [!notation]
> - $s$ — the sparsity: the largest number of features that are active on one input.
> - $N$ — the number of features.

```quote
In addition, as in previous work, we assume that these features are $s$-sparse, in that only at most $s\ll d,m$ features $f_{i}$ can be nonzero for any input $x$ (equivalently, $||\boldsymbol{b}||_{1}\leq s$.)
```

## Remarks

[[adler2024complexity]] states the same condition for its lower bound, as "every `u` in `U` has at most `v` ones", and both papers make it the reason that almost orthogonal feature directions do not interfere too much. The paper's `d` is the width $m$ here.

The condition is about one layer's input. The paper also states it for every intermediate layer of a Boolean circuit that a deep network emulates, which is a stronger condition on the circuit.
