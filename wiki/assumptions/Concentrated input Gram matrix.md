---
type: assumption
summary: The Gram matrix of the training inputs divided by the input dimension is close in maximum norm to a multiple of the identity, and the input matrix has bounded operator norm.
axis: data
source: "[[schroder2023deterministic]]"
locator: "Assumption A.8"
models: ["[[Random features model]]"]
review: draft
---

Let $X_0 \in \mathbb{R}^{d \times n}$ be the matrix whose columns are the $n$ training inputs in $\mathbb{R}^d$. For a positive constant $r_1$, the normalized Gram matrix satisfies

$$\left\lVert \frac{X_0^\top X_0}{d} - r_1 I_n \right\rVert_{\max} \prec \frac{1}{\sqrt{n}}, \qquad \left\lVert \frac{X_0}{\sqrt{d}} \right\rVert \prec 1,$$

in the sense of stochastic domination as $n$ and $d$ grow.

```quote
We consider a one-layer random feature model, with a scalar function $\sigma_{1}(x)$ applied entrywise.

$$\sigma_{1}\Bigl(\frac{W_{1}X_{0}}{\sqrt{d}}\Bigr),\quad X_{0}\in\mathbb{R}^{d\times n},\quad W_{1}\in\mathbb{R}^{k_{1}\times d}.$$

(68)

[...]

#### Assumption A.8 (Orthogonal and bounded data) .

For a positive constant $r_{1}$, $X_{0}$ satisfies

$\displaystyle\norm{\frac{X_0^\top X_0}{d} - r_1 I}_{\max}\prec\frac{1}{\sqrt{n}},\quad\norm{\frac{X_0}{\sqrt{d}}}_{\text{op}}\prec 1.$

(69)
```

> [!notation]
> - $X_0$ — the matrix whose columns are the training inputs, in $\mathbb{R}^{d \times n}$.
> - $r_1$ — the positive constant that the normalized Gram matrix approaches.

## Remarks

- The condition allows a general covariance of the inputs, not only the identity: the normalized Gram matrix is close to a scalar multiple of the identity, which is the trace of the covariance over the dimension.
- The source notes that the condition holds, for instance, for independent columns with zero mean and covariance whose trace is $r_1$ times the dimension, together with mild fourth-moment conditions.
