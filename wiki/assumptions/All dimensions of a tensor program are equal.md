---
type: assumption
summary: All dimensions of a tensor program are equal to one common number, which the limit then sends to infinity.
axis: regime
source: "[[yang2019tensor]]"
locator: "Assumption 5.1"
implies: ["[[Every dimension of a tensor program tends to infinity]]"]
review: draft
---

All dimensions in the program are equal to a common width $m$, and the limit takes $m$ to infinity. The program is therefore one common dimension class, and a normalized inner product of two of its vectors, such as an output, is divided by a single power of $m$.

```quote
For simplicity, assume all dimensions in the program are equal to $n$.
```

## Remarks

- This is the setting of Theorem 5.4 and of Corollary 5.5, which adopt Assumption 5.1 of the source.
- Appendix F removes the restriction: there the dimensions of different classes may differ, and [[Every dimension of a tensor program tends to infinity]] is the condition that replaces this one.
