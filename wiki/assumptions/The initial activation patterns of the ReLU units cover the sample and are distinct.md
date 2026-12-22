---
type: assumption
summary: Every training example can be fitted by some unit at initialization, every unit can fit some example, no two units can fit the same set, the labels are not zero, and no two units reach a jump at the same time.
axis: [initialization, target]
source: "[[town2026mildly]]"
locator: "Assumption 4 and Proposition 2, Section 4"
review: draft
---

A two-layer ReLU network and a training sample satisfy the following.

- Say that unit $j$ matches example $i$ if $w_j(0)^\top x_i > 0$ and the output weight of the unit has the sign of $y_i$. Every example is matched by some unit, every unit matches some example, and no two units match the same set of examples.
- No label is zero, and in each step of the recursion of the [[Jump process of a two-layer ReLU network on orthonormal data|jump process]] one unit alone reaches the threshold first.

```quote
Each row of the mask matrix $A$ is non-zero, each column is non-zero, and its columns are pairwise distinct. [...] The training outputs $(y_{i})_{i=1}^{n}$ are such that they are non-zero, and in each iteration defining the limit process, the $\argmax$ in algorithm 1 8 is unique.
```

> [!notation]
> - $n_{+}$ — the number of positive labels.
> - $n_{-}$ — the number of negative labels.

## Remarks

- For random initial directions and signs, the first item holds with probability at least $1 - n (3/4)^m - \frac{m(m+3)}{2} 2^{-\min(n_{+}, n_{-}) - 1}$ (Proposition 2). This is close to one when the width $m$ is above about $\log(n) / \log(4/3)$ and far below $\exp(n \log(2)/2)$. The source calls this range mild overparametrization.
- When the first item holds, the labels that violate the second form a set of Lebesgue measure zero (Proposition 2).
- The source expects that two units with the same set could be treated as one, and does not prove it (Section 4).
