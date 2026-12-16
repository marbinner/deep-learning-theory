---
type: assumption
summary: "The loss is invariant under the symmetry group and training averages it over random group transformations."
axis: objective
source: "[[shen2025training]]"
locator: "Section 2.1"
review: draft
---

Let a compact group $G$ act on inputs and outputs by transformations $T\in G$. The loss $\ell$ is $G$-invariant:
$$\ell(T(z),T(y))=\ell(z,y)$$
for every $T\in G$, where $z$ and $y$ are a prediction and target in the output space. Each training point is randomly transformed, and the total loss is
$$\mathcal{L}(f)=\mathbb{E}_{x,y,T}\Bigl[\ell\bigl((T^{-1}\circ f\circ T)(x),y\bigr)\Bigr].$$
Together with invariance of the joint distribution, these conditions imply that the loss-optimal model is equivariant.

```quote
$p(x,y)=p(T(x),T(y))$
and for any predictions $z$ and targets $y$, and for all $T\in G$: $l(T(z),T(y))=l(z,y)$.

[...]

The total loss over all data and transformations is:

$$\mathcal{L}(f)\triangleq\mathbb{E}_{x,y,T}\left[l((T^{-1}\circ f\circ T)(x),y)\right]$$
```

> [!notation]
> - $G$ — the compact symmetry group of the data and task.
> - $T$ — a group transformation acting on inputs and outputs.
> - $z$ — a prediction in the output space.

## Remarks

- The source writes the loss on one example as `l`; this note uses the wiki's $\ell$.
- The condition is used by [[The MSE loss of a randomly augmented model splits into twirled-prediction error and equivariance error]] and [[Symmetry-agnostic molecular models learn 3D-rotational equivariance within ten thousand steps]].
