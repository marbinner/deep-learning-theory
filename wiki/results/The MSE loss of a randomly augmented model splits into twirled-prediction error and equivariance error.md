---
type: result
summary: "For a group-invariant distribution and loss with random augmentation, mean-squared error splits exactly into the risk of the twirled prediction and the squared deviation of twisted predictions from their group mean."
rigor: proved
kind: proposition
provenance: published
source: "[[shen2025training]]"
locator: "Proposition 1"
assumes: ["[[Rotation-invariant joint distribution with randomized augmentation]]", "[[Rotation-invariant loss and randomized augmentation]]", "[[Mean squared error]]"]
independent-of: [architecture, initialization, algorithm, regime]
about: ["[[Learning unknown symmetries]]"]
review: draft
---

Let a compact group $G$ act on inputs and outputs, with joint distribution $p(x,y)$ and loss $\ell$ invariant under the action, and let training points be randomly transformed. Define the twirled prediction of a model $f$ by
$$\mu(x)=\mathbb{E}_{T\sim G}\bigl[(T^{-1}\circ f\circ T)(x)\bigr]$$
and the total loss by $\mathcal{L}(f)=\mathbb{E}_{x,y,T}[\ell((T^{-1}\circ f\circ T)(x),y)]$. If $\ell(z,y)=\frac{1}{D}\lVert z-y\rVert^2$ is the mean-squared error on outputs of dimension $D$, then
$$\mathcal{L}(f)=\mathbb{E}_{x,y}\bigl[\ell(\mu(x),y)\bigr]+\frac{1}{D}\mathbb{E}_{x,T}\Bigl[\bigl\lVert (T^{-1}\circ f\circ T)(x)-\mu(x)\bigr\rVert^2\Bigr].$$
The first term is the twirled-prediction error $R_{\mathrm{mean}}$; the second is the equivariance error $R_{\mathrm{equiv}}$, which is zero if and only if $f$ is equivariant.

```quote
#### Proposition 1 .

If $l(z,y)=\frac{1}{D}\|z-y\|^{2}$ is mean-squared error, then the total loss decomposes as:

$\mathcal{L}(f)=\mathbb{E}_{x,y}[l(\mu(x),y)]+\frac{1}{D}\mathbb{E}_{x,T}\left[\|(T^{-1}\circ f\circ T)(x)-\mu(x)\|^{2}\right]$.
```

> [!notation]
> - $G$ — the compact group of transformations of the task.
> - $T$ — a group transformation applied to inputs and outputs.
> - $\mu(x)$ — the twirled prediction, the group average of twisted predictions.
> - $D$ — the output dimension.

## Proof

The proof is Proposition 1 of the source. Expanding the squared norm in the definition of $\mathcal{L}(f)$ around $\mu(x)$ and using that the mean of the twisted random variable $(T^{-1}\circ f\circ T)(x)$ over $T$ is $\mu(x)$ gives the cross term equal to zero, leaving the squared norm of $\mu(x)-y$ plus the expected squared deviation of the twisted prediction from its mean. For a general non-negative convex loss the source defines the equivariance error as the difference between the total loss and the twirled-prediction loss, which is non-negative and vanishes for exactly equivariant models; the exact variance decomposition is stated for mean-squared error.
