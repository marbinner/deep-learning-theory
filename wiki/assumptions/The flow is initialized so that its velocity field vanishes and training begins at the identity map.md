---
type: assumption
summary: The flow is initialized so that its velocity field vanishes identically, so training begins at the identity map of the data.
axis: initialization
source: "[[finlay2020train]]"
locator: "Section 6"
review: draft
---

The velocity field of the flow is initialized to vanish, $\mathbf{f}(z,t)=0$, so that the flow is the identity map at initialization and training begins without any work for the solver to do. This is done by zeroing the parameters of the last layer in each block.

```quote
We always initialize RNODE so that $\mathbf{f}(z,t)=0$; thus training begins with an initial identity map. This is done by zero-ing the parameters of the last layer in each piece (block), following Goyal et al. (2017).
```

> [!notation]
> - $\mathbf{f}$ — the velocity field of the flow; the source writes it `f`.
> - $z$ — the state of the flow; the source writes it `z`.

## Remarks

- The source gives the reason: the identity map has zero transport cost and zero Frobenius norm, and is trivially solvable for any numerical solver (Section 6).