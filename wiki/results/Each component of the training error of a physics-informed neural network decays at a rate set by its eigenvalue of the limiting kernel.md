---
type: result
summary: "Under gradient flow in the infinite-width limit on the one-dimensional Poisson model problem, each component of the training error of a physics-informed neural network decays at a rate set by its eigenvalue of the limiting kernel."
rigor: proved
kind: proposition
provenance: published
source: "[[wang2022when]]"
locator: "Section 5"
assumes: ["[[Width to infinity with the learning rate to zero]]", "[[Bounded parameters, residuals and integrals along the training path of a physics-informed neural network]]", "[[Activation with four bounded derivatives]]"]
uses: ["[[The neural tangent kernel of a physics-informed neural network]]", "[[Average convergence rate of a kernel matrix]]", "[[The neural tangent kernel of a physics-informed neural network stays constant during training in the infinite-width limit]]"]
shows: ["[[Spectral bias]]"]
independent-of: [target]
architectures: ["[[Physics-informed neural networks]]"]
review: draft
---

Consider a fully connected physics-informed neural network of one hidden layer, with the [[NTK parameterization]] and the [[Activation with four bounded derivatives]], trained by gradient flow on the [[The residual loss of a physics-informed neural network|residual loss]] for the one-dimensional Poisson equation, under [[Bounded parameters, residuals and integrals along the training path of a physics-informed neural network]]. In the limit of [[Width to infinity with the learning rate to zero]], the kernel stays constant at its deterministic limit $\mathbf{K}^\star$ ([[The neural tangent kernel of a physics-informed neural network stays constant during training in the infinite-width limit]]), and the training error decomposes along the eigenvectors of $\mathbf{K}^\star$: writing $\mathbf{K}^\star = \mathbf{Q}^\top \mathbf{\Lambda} \mathbf{Q}$ with the orthogonal $\mathbf{Q}$ and the diagonal $\mathbf{\Lambda}$ of the eigenvalues $\lambda_i \ge 0$, the component of the error along the $i$-th eigendirection decays at the rate

$$\mathrm{e}^{-\lambda_i t} .$$

The eigenvalues of the residual block $\mathbf{K}_{\mathrm{rr}}$ are much greater than those of the data block $\mathbf{K}_{\mathrm{uu}}$ — by the [[Average convergence rate of a kernel matrix|average convergence rate]], $\mathbf{K}_{\mathrm{rr}}$ dominates $\mathbf{K}_{\mathrm{uu}}$ — so the residual of the equation converges much faster than the boundary data is fitted, which the source reads as one of the key reasons why physics-informed neural networks often fail to train and yield accurate predictions. The eigenvalues of $\mathbf{K}^\star$ decay rapidly with frequency, as with a standard fully connected network, so the high-frequency components of the target converge slowly: physics-informed neural networks suffer from the [[Spectral bias]] too.

```quote
This implies that the $i$-th component of the left hand side in equation 5.3 will decay approximately at the rate $e^{-\lambda_{i}t}$. In other words, the eigenvalues of the kernel characterize how fast the absolute training error decreases. [...] From Figure 1, one can observe that the eigenvalues of the NTK of PINNs decay rapidly. This results in extremely slow convergence to the high-frequency components of the target function. Thus we may conclude that PINNs suffer from the spectral bias either. [...] Another key observation here is that the eigenvalues of $\bm{K}_{rr}$ are much greater than $\bm{K}_{uu}$, namely $\bm{K}_{rr}$ dominates $\bm{K}_{uu}$ by definition 5.1. As a consequence, the PDE residual converges much faster than fitting the PDE boundary conditions, which may prevent the network from approximating the correct solution. [...] We believe that such a discrepancy between $\bm{K}_{uu}$ and $\bm{K}_{rr}$ is one of the key fundamental reasons behind why PINNs can often fail to train and yield accurate predictions.
```

> [!notation]
> - $\mathbf{K}^\star$ — the deterministic limiting kernel, as in [[The neural tangent kernel of a physics-informed neural network stays constant during training in the infinite-width limit]].
> - $\mathbf{Q}$ — the orthogonal matrix of the eigenvectors of $\mathbf{K}^\star$, as the source's Section 5 writes it.
> - $\mathbf{\Lambda}$ — the diagonal matrix of the eigenvalues $\lambda_i$ of $\mathbf{K}^\star$, as the source's Section 5 writes it; $\lambda_i$ is the $i$-th eigenvalue, the rate at which the $i$-th component of the training error decays.
> - $x_{\mathrm{r}}^{i}$ — the $i$-th residual point of the training loss, as in [[The residual loss of a physics-informed neural network]]; the subscript `r` of the kernel blocks marks the residual of the equation.

## Proof

In the source, Section 5: the constant kernel turns the evolution equation of Lemma 3.1 into a linear system whose solution is the spectral formula above, and the eigenvalue comparison is measured on the model problem (its Figure 1), with the trace identity of Section 5 separating the two blocks.

## Remarks

- The decay-rate statement is the limit's linear dynamics, not a theorem about a finite network; the domination of $\mathbf{K}_{\mathrm{rr}}$ over $\mathbf{K}_{\mathrm{uu}}$ is an observation of the source on its model problem, stated as such ("from the authors' experience", "we believe"), and the source notes that in some cases $\mathbf{K}_{\mathrm{uu}}$ can dominate $\mathbf{K}_{\mathrm{rr}}$.
- The source connects the rapid decay of the eigenvalues to the known fact that the eigenvectors of the neural tangent kernel of a fully connected network with larger eigenvalues are lower frequency, citing the spectral-bias literature; the mechanism is the one of [[In the lazy regime, gradient descent learns each neural tangent kernel eigenfunction at a rate set by its eigenvalue]] applied to the kernel of the residual loss.
- The source's own reading is that the distribution of the eigenvalues looks similar for targets of different frequency, which heuristically explains why physics-informed neural networks tend to learn all frequencies almost simultaneously, against the source's Figure 1.
- The adaptive weights of [[wang2022when]] (its Algorithm 1) are built to correct the discrepancy: they rescale the two terms of the loss so that the average convergence rates of the two blocks are of similar magnitude.