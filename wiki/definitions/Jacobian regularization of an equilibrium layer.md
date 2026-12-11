---
type: definition
kind: procedure
summary: A training penalty that estimates the squared Frobenius norm of the layer Jacobian at the equilibrium; the Frobenius norm bounds its spectral radius and stabilizes the fixed-point solve.
axis: objective
source: "[[bai2021stabilizing]]"
locator: "Section 4.2, Eq. (4)"
review: draft
---

**Jacobian regularization of an equilibrium layer** adds to the training objective of a [[Deep equilibrium model]] the term $\gamma \lVert u^\top J_{f_\theta}(z^\star)\rVert_2^2$, divided by the dimension of the hidden state, where $J_{f_\theta}(z^\star)$ is the Jacobian of the layer with respect to the hidden state at the equilibrium, $u \sim \mathcal{N}(0, I)$ is a Gaussian probe vector, and $\gamma$ is the strength of the penalty. The probe term is an unbiased Monte-Carlo estimate of the squared Frobenius norm of the Jacobian, and the Frobenius norm bounds its spectral radius from above.

> [!notation]
> - $J_{f_\theta}(z^\star)$ — the Jacobian of the layer $f_\theta$ with respect to the hidden state, evaluated at the equilibrium $z^\star$.
> - $u$ — a Gaussian probe vector drawn from $\mathcal{N}(0, I)$.
> - $\gamma$ — the strength of the Jacobian penalty.
> - $\rho$ — the spectral radius of a matrix: the largest absolute value of its eigenvalues.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.

```quote
These connections between $J_{f_{\theta}}(\mathbf{z}^{\star})$ (which characterizes the shape of the transformation $f_{\theta}$ around $\mathbf{z}^{\star}$) and the forward/backward pass dynamics of DEQs motivate us to append a soft and auxiliary Jacobian term $\rho(J_{f_{\theta}}(\mathbf{z}^{\star}))$ to the training objective in order to regularize the model’s conditioning. [...] Instead, we propose to regularize the Jacobian through its Frobenius norm since
```

## Remarks

- The source justifies the penalty by the fact that the spectral radius of a matrix is at most its spectral norm, which is at most its Frobenius norm (Section 4.2). This note writes the probe vector $u$ where the source writes `\epsilon`, and writes the hidden-state dimension in words where the source writes `d`.
- The source applies the penalty stochastically, with a probability that increases over training, and says that too strong a penalty hurts accuracy (Section 5 and Table 3).
