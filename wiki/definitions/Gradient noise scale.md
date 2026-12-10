---
type: definition
kind: quantity
summary: The batch size at which the progress of one step is half of what a step on the true gradient makes, computed from the gradient, the Hessian and the covariance of the per-example gradient.
source: "[[mccandlish2018empirical]]"
locator: "Section 2.2, Eq. (2.8)"
review: draft
---

The **gradient noise scale** is

$$\mathcal{B}_{\mathrm{noise}} = \frac{\operatorname{tr}(H \Gamma)}{G^\top H G},$$

where $G$ is the gradient of the loss at the parameters, $H$ its Hessian, and $\Gamma$ the covariance of the per-example gradient over the data distribution. The source defines it so that the improvement in the loss from one step of the best size is $\Delta L_{\max}/(1 + \mathcal{B}_{\mathrm{noise}}/B)$ for a batch of size $B$, which makes it the batch size at which that improvement is half of $\Delta L_{\max}$, the improvement of a step on the true gradient.

```quote
Above, we have defined the noise scale as: $$\mathcal{B}_{{\rm noise}}=\frac{{\rm tr}\left(H\Sigma\right)}{G^{T}HG},$$ (2.8) Note that our definition of the noise scale is independent of the size of the full training set.
```

> [!notation]
> - $\mathcal{B}_{\mathrm{noise}}$ — the gradient noise scale.
> - $G$ — the gradient of the loss at the parameters; $\lVert G \rVert$ is its Euclidean norm.
> - $\Gamma$ — the covariance of the per-example gradient over the data distribution.
> - $\Delta L_{\max}$ — the improvement in the loss from one step on the true gradient.

## Remarks

- The source writes the covariance of the per-example gradient `$\Sigma$`; the wiki reserves $\Sigma$ for the covariance of the inputs, so this note writes it $\Gamma$.
- When the Hessian is a multiple of the identity the scale reduces to the simplified noise scale $\mathcal{B}_{\mathrm{simple}} = \operatorname{tr}(\Gamma) / \lVert G \rVert^2$ (Equation 2.9), which is what the source measures on most of its tasks.
- The source notes that the definition is independent of the size of the full training set, and that the variance of the batch gradient falls as $1/B$ only when the examples are drawn independently; batches drawn without replacement from a set of size $n$ give a variance that scales like $1/B - 1/n$ (Section 2.2).
