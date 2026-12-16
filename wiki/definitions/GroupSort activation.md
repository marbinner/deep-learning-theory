---
type: definition
kind: object
summary: "A 1-Lipschitz activation that sorts each group of a vector's entries and returns the combined sorted groups; with group size two it is MaxMin."
axis: architecture
source: "[[anil2019sorting]]"
locator: "Section 4.1"
review: draft
---

The **GroupSort activation** is a 1-Lipschitz activation that separates the entries of a pre-activation vector into groups, sorts each group into ascending order, and outputs the combined group-sorted vector. With grouping size two the operation is called MaxMin. Its Jacobian is a permutation matrix, so it is norm preserving and preserves every vector $q$-norm; it is also homogeneous, $\mathrm{GroupSort}(\alpha x)=\alpha\,\mathrm{GroupSort}(x)$ for $\alpha\ge 0$.

```quote
To achieve norm preservation, we use a general purpose 1-Lipschitz activation we call $\bf{GroupSort}$. This activation separates the pre-activations into groups, sorts each group into ascending order, and outputs the combined ”group sorted” vector (shown in Figure 1). [...] Properties of GroupSort: GroupSort is a 1-Lipschitz operation. It is also norm preserving: its Jacobian is a permutation matrix, and permutation matrices preserve every vector $p$-norm.
```

> [!notation]
> - $q$ — the norm exponent of the vector norm that GroupSort preserves; the source writes it $p$, which the wiki reserves for the number of parameters.
> - $\alpha$ — the positive scalar multiple in the homogeneity identity.
> - $\mathrm{GroupSort}$ — the GroupSort activation applied to a vector; the source writes its name in bold.

## Remarks

- The source writes the input vector in bold and the norm exponent as `p`; this note writes the input $x$ and the norm exponent $q$.
- GroupSort with group size two is MaxMin, which the source says is equivalent to the Orthogonal Permutation Linear Unit and is as expressive as sorting the whole input (Section 4.1).
