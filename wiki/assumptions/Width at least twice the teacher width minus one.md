---
type: assumption
summary: The width of the two-layer ReLU student network is at least twice the width of the teacher network minus one.
axis: regime
source: "[[lin2024exploring]]"
locator: "Theorem 9"
assumes: ["[[Realizable target of a two-layer ReLU network]]"]
review: draft
---

The student network has width $m$ and the teacher network has width $q$, and the widths satisfy $m \ge 2q - 1$.

```quote
Suppose $m\geq 2M-1$, then any two global minima are $4$-PL connected.

The proof is deferred to Appendix A.3.
```

## Remarks

- The source writes the teacher width as `M` and the student width as `m`; this note writes $q$ for the teacher width, as [[Realizable target of a two-layer ReLU network]] does, and keeps $m$ for the student width.
- The source's Theorem 8 needs only $m>q$, and then any two minima drawn independently and uniformly from the global minima manifold are two-piece linearly connected with probability at least $1-q((q^{2}-1)/q^{2})^{m-2q}$. Theorem 11 instead assumes $m\ge kq$ for $k$ minima to share a center.
