---
type: assumption
summary: The trained network has more hidden units than the target network that generated the labels.
axis: regime
source: "[[safran2018spurious]]"
locator: "Section 1, Eq. (2)"
review: draft
---

The trained network has more hidden units than the target network: $m > q$, where $m$ is the width of the [[Two-layer ReLU network with a unit readout|trained network]] and $q$ is the width of the [[Realizable target of a two-layer ReLU network|target]]. The condition says only that the trained network is wider than the target, and not by how much.

```quote
Namely, we use a network larger than that needed with unbounded computational power, and replace Eq. (1) with [...] where $n>k$. In our experiments with $k,n$ up to size $20$, we observe that whereas $n=k$ leads to plenty of local minima, $n=k+1$ leads to much fewer local minima, whereas no local minima were encountered once $n\geq k+2$ (although those might still exist for larger values of $k,n$ than those we tried).
```

## Remarks

- The source writes the width of the trained network as `n` and the width of the target as `k`; this note writes $m$ and $q$, because the wiki uses $m$ for a width, $n$ for the number of training examples, and $k$ for an index or a count.
- The source's conjecture needs $m$ to be **sufficiently** larger than $q$, which is stronger than this condition; the statement that uses it says so in its text. The condition is the weaker part that the paper states, and the source's experiments report no local minima once $m \ge q+2$ up to width 20.
- The condition is on the regime and not on the architecture: both networks are [[Two-layer ReLU network with a unit readout|two-layer ReLU networks with a unit readout]], and only their widths differ.