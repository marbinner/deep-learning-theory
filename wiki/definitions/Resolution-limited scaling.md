---
type: definition
kind: property
summary: Resolution-limited scaling is the regime in which one of data or model size is effectively infinite and the loss falls as a power law whose exponent is set by the data, typically below one.
source: "[[bahri2024explaining]]"
locator: "Sections 1.2 and 2.2"
review: draft
---

**Resolution-limited scaling** is the regime in which one of the dataset size or the model size is effectively infinite, and the loss falls as a [[Power-law scaling of the test loss|power law]] in the other,

$$R(\nu) \propto \nu^{-\alpha},$$

with an exponent that depends on the data and on the model rather than being fixed at one; the source reports that other works have observed it typically between zero and one. The picture behind it, from Section 1.2 of the source, is that more data or more parameters let the model resolve the data manifold into smaller pieces, and the loss falls with the linear size of a piece.

```quote
In this regime, one of $D$ or $P$ is effectively infinite, and we study scaling as the other parameter increases. In this case, a variety of works have empirically observed power-law scalings $1/x^{\alpha}$, typically with $0<\alpha<1$ for both $x=P$ or $D$. [...] For smooth manifolds, loss, and network, the test loss will depend on the linear size of a sub-region, while it is the $d$-dimensional sub-region volume that scales inversely with $P$ or $D$, giving rise to $\alpha\propto 1/d$.
```

> [!notation]
> - $\nu$ — the size that grows while the other is effectively infinite: the number of training examples $n$ or the number of parameters of the model.

## Remarks

- The exponent is typically below one, which separates the regime from [[Variance-limited scaling]]. The power law holds only while the hierarchy between the two sizes is maintained: the source reports a breakdown of the predicted scaling as the smaller size grows and the hierarchy is lost ([[bahri2024explaining]], Section 4.1).
- In the picture of [[bahri2024explaining]], the exponent is set by the dimension of the data manifold: for a model that interpolates its training data on a $d$-dimensional manifold the loss is bounded by $O(n^{-1/d})$ in the number of training examples (Theorem 2), and for a model that agrees with the target at $p$ sampled points the loss is bounded by $O(p^{-1/d})$ in the number of parameters (Theorem 3), each times a constant set by the Lipschitz constants of the loss, the model and the target.
- The regime is where the exponent is *not* universal: in the source's CIFAR-100 experiments it is insensitive to the number of target classes when the classes are grouped into broader categories, while adding Gaussian noise to the inputs changes it (Section 3.3, Figure 3).
