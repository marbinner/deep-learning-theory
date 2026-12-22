---
type: result
summary: "Along gradient descent on a sample proportional to the dimension, a block of the training Hessian has an outlying negative eigenvalue whose eigenvector correlates with the hard directions exactly above a computable sample ratio."
rigor: proved
kind: theorem
provenance: published
source: "[[montanari2026phase]]"
locator: "Theorems 1 and 2"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Multi-index target with a non-trivial hard subspace]]", "[[Fixed non-negative readout and bounded activation derivatives]]", "[[Loss with bounded first two derivatives in the prediction]]", "[[Trained hidden weights started uniformly on the unit sphere]]", "[[Full-batch training]]", "[[Proportional growth of the sample and the input dimension]]", "[[A fixed number of gradient steps as the dimension grows]]"]
uses: ["[[Hard subspace of a multi-index target]]"]
proof-uses: ["[[Gradient descent on a reused sample stays uncorrelated with the hard directions for any fixed number of steps]]"]
frameworks: ["[[Dynamical mean-field theory]]", "[[High-dimensional asymptotics]]"]
models: ["[[Multi-index models]]", "[[Two-layer network]]"]
about: ["[[Data reuse in multi-index learning]]", "[[Learning the last hidden direction]]"]
review: draft
---

Train the first layer of a two-layer network by full-batch gradient descent on one sample with $n/d \to \omega$. For hidden unit $j$ and a fixed step $t$, let

$$A_j(t) = \frac1n \sum_{i=1}^n g_i\, \varphi''\bigl(w_j^\top x_i + b_j\bigr)\, x_i x_i^\top ,$$

where $g_i$ is the derivative of the loss on example $i$ in the prediction, all taken at step $t$ on the training sample itself. Up to a constant this is the block of unit $j$ in the training Hessian, without the part that comes from the curvature of the loss. Suppose that in the mean-field limit the target directions and all weight vectors up to step $t$ are linearly independent, and so are the derivatives of the loss up to step $t$.

There is a threshold $\omega_j(t) \in [0, \infty]$, given by a scalar equation in the mean-field process, with the following property.

- If $\omega > \omega_j(t)$, then $A_j(t)$ has at least one eigenvalue that converges to a value below zero and below the bulk of the spectrum. The squared projection of its eigenvector on the hard directions, summed over the eigenvalues with the same limit, converges to a positive constant.
- If $\omega < \omega_j(t)$, then for every fixed $k$ the eigenvector of the $k$-th smallest eigenvalue has a projection on the hard directions that converges to zero.

If in addition [[The limiting process of gradient descent converges in mean square]], the same holds with a threshold $\omega_j(\infty)$ in the limit $t \to \infty$, taken after $n, d \to \infty$.

```quote
This subsection characterizes the isolated eigenvalues (outliers) that detach from the bulk, as well as the alignment of the associated eigenvectors with the hard subspace. We establish a phase transition at a computable threshold $\delta^{*}_{j}(t)$.
```

> [!notation]
> - $g_i$ — the derivative of the loss on example $i$ with respect to the prediction.
> - $A_j(t)$ — the part of the training Hessian of hidden unit $j$ at step $t$ that contains the second derivative of the activation, up to a constant factor.
> - $\omega_j(t)$ — the threshold for the ratio of examples to dimension at step $t$; $\omega_j(\infty)$ is the threshold for long times.

## Proof

Section 5 of the source gives the outline and Appendix C the proof. The dependence of the weights on the data is removed by conditioning on the projections of the data matrix that the algorithm has used. What remains is a Gaussian matrix plus a term of fixed rank, and the outlying eigenvalues solve a determinant equation of fixed size.

## Remarks

- **What is not proved.** That gradient descent then moves along this direction. For a fixed number of steps it does not ([[Gradient descent on a reused sample stays uncorrelated with the hard directions for any fixed number of steps]]). The source's picture is that the run comes close to a saddle point in a bounded number of steps. Above the smallest of the $\omega_j(\infty)$ it leaves the saddle along the negative direction, within order $\log d$ steps, and learns the hard directions. It calls this a hypothesis, supports it by simulations and names the proof as an open problem (Sections 1 and 6).
- **Dependence on the network.** The threshold depends on the activation, the loss, the learning rate and the law of the start. If all directions of the target are hard, it is at least the threshold of the best spectral method, because the matrix is one particular weighting of the examples (Section 3.4).
- **From the block to the whole Hessian.** For a network with one hidden unit the theorem also holds for the whole Hessian, with the curvature of the loss (Section 3.1). For a convex loss and a large width, the smallest eigenvalue of the whole Hessian times the width is the smallest eigenvalue of these blocks, each multiplied by its readout weight, up to $O(1/m)$ (Lemma 2.3). For a small width above one the blocks do not settle it (Section 6).
- The source writes the ratio $n/d$ as `δ`, the matrix as `H_j(t)` and the thresholds as `δ_j^*(t)`.
