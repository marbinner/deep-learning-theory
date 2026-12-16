---
type: assumption
summary: "The joint input-label distribution is invariant under a compact group of transformations."
axis: [data, target]
source: "[[shen2025training]]"
locator: "Section 2.1"
review: draft
---

Let a compact group $G$ act on inputs and outputs by transformations $T\in G$. The joint distribution $p(x,y)$ is $G$-invariant:
$$p(x,y)=p(Tx,Ty)$$
for every $T\in G$. Together with loss invariance ([[Rotation-invariant loss and randomized augmentation]]), these conditions imply that the loss-optimal model is equivariant.

```quote
That is, the joint data distribution $p(x,y)$ for any transformation $T\in G$ satisfies:
$p(x,y)=p(T(x),T(y))$
and for any predictions $z$ and targets $y$, and for all $T\in G$: $l(T(z),T(y))=l(z,y)$.
These conditions imply that the loss-optimal model is equivariant, and that:
```

> [!notation]
> - $G$ — the compact symmetry group of the data and task.
> - $T$ — a group transformation acting on inputs and outputs.

## Remarks

- The source states this at the start of Section 2.1, together with invariance of the loss, which is the condition [[Rotation-invariant loss and randomized augmentation]].
