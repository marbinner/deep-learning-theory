---
type: assumption
summary: The trained and target widths are one of the pairs that the source's computer-assisted proof covers, and no width outside them is proved.
axis: regime
source: "[[safran2018spurious]]"
locator: "Theorem 1 and Remark 1"
review: draft
---

The trained and target widths are one of the pairs for which the source proves the theorem: $m = q$ with $q \in \{6, 7, \dots, 20\}$, or $(q, m)$ one of $(8,9)$, $(10,11)$, $(11,12)$, and so on to $(19,20)$, where $q$ is the width of the [[Realizable target of a two-layer ReLU network|target]] and $m$ is the width of the [[Two-layer ReLU network with a unit readout|trained network]]. No pair outside this list is covered.

```quote
Then for $n=k\in\{6,7,\ldots,20\}$, as well as $(k,n)\in\{\left(8,9\right),\left(10,11\right),\left(11,12\right),\dots,\left(19,20\right)\}$, the objective function above has spurious local minima. [...] although we have verified the theorem only up to $k,n\leq 20$, the result strongly suggests that there are local minima for larger values as well.
```

## Remarks

- The source writes the target width as `k` and the trained width as `n`; this note writes $q$ and $m$.
- The condition is a finite list, not an interval: the theorem does not claim the pairs in between, such as $(9,10)$, nor any width above $20$. Remark 1 says the source's technique found no local minimum for $k,n$ below $6$ and that the theorem was verified only up to $k,n \le 20$.
- The list is the theorem's own statement of the sizes it covers, and it is recorded as a condition so that the setting tables place the result under the widths it is proved for. The statement that assumes it repeats the list in its text.