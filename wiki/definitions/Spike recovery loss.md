---
type: definition
kind: quantity
summary: "The squared distance between an estimate of the planted vector of a spiked tensor model and the planted vector itself, taken up to a sign."
source: "[[montanari2014statistical]]"
models: ["[[Tensor PCA]]"]
locator: "Eq. (12)"
review: draft
---

For an estimate $\hat v \in \mathbb{S}^{d-1}$ of the planted vector $v^\star$ of a [[Spiked tensor model]], the **spike recovery loss** is

$$\operatorname{Loss}(\hat v, v^\star) = \min\bigl( \lVert \hat v - v^\star \rVert^2 , \lVert \hat v + v^\star \rVert^2 \bigr) = 2 - 2\lvert \langle \hat v, v^\star \rangle \rvert .$$

The same formula is used for the vectorized planted tensor of order $\lfloor k/2 \rfloor$: the loss between two unit vectors of any dimension is the minimum of the squared distances to the vector and to its negative. It is the squared Euclidean distance to the planted vector, or to its negative, whichever is nearer; the sign cannot be identified when $k$ is even, and the loss is zero exactly when $\hat v = \pm v^\star$. A loss that stays bounded away from zero is what a lower bound on estimation shows, and a loss that tends to zero is what recovery means.

```quote
Finally notice that, for $k$ even, in Spiked Tensor Model, the vector $\mathbf{v_{0}}$ can always be recovered up to a sign flip. This suggest the use of the loss function
```

> [!notation]
> - $\operatorname{Loss}$ — the spike recovery loss of the spiked tensor model.
> - $\hat v$ — an estimate of the planted vector, a unit vector.

## Remarks

- The source writes the estimate as `\hat{v}` and the planted vector as `v_0`; this note writes $\hat v$ and $v^\star$.
- The loss is the one the source uses for every estimator it analyses: Theorem 1 bounds it from below and Theorem 2 from above, and Theorem 4 applies the same formula to the vectorized planted tensor of order $\lfloor k/2 \rfloor$.
- The source states the sign ambiguity for $k$ even, where the vector can be recovered only up to a sign flip; the definition is its own and applies to both parities.
