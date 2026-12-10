---
type: definition
summary: Online SGD on a two-layer network in two phases, the first on projected first-layer weights and the second on the ridge-penalized output weights.
kind: procedure
axis: algorithm
source: "[[abbe2023leap]]"
locator: "Algorithm 1; Eqs. (6)--(10)"
review: draft
---

**Layerwise projected online SGD** trains the two-layer network

$$f(x; \theta) = \sum_{j=1}^{m} v_j \varphi(w_j^\top x + c_j)$$

on a fresh sample at every step, on the [[squared loss]], in two phases. At initialization $v_j$ is drawn uniformly from $\{\pm\kappa\}$, $c_j$ uniformly from $[-\rho, \rho]$, and each entry of $w_j$ uniformly from $\{\pm 1/\sqrt{d}\}$.

- **First phase.** The biases $c_j$ and the output weights $v_j$ are frozen. Each $w_j$ takes a stochastic gradient step with the gradient restricted to the sphere of its *small* coordinates, those whose magnitude has stayed below a threshold $\delta$ at every step; those coordinates are then projected onto the unit sphere, and the remaining coordinates are projected onto the $\ell_\infty$ ball of radius $\Delta$.
- **Second phase.** The first layer and the biases are frozen. The output weights $v_j$ take stochastic gradient steps on the squared loss with a ridge penalty of strength $\lambda$ on their squared norm, and the first layer is not trained again.

The source calls the two phases the training of the first layer and of the second layer, and freezes the biases throughout. Its Algorithm 1 also names the learning rates $\eta_1$ and $\eta_2$ and the step counts of the two phases; they are hyperparameters of a run and are stated with each result that uses them.

```quote
Algorithm 1 Layerwise online-SGD with init scales $\kappa,\rho>0$, learning rates $\eta_{1},\eta_{2}>0$, step counts $\overline{T}_{1},\overline{T}_{2}>0$, second-layer ridge-regularization $\lambda_{a}>0$, and projection params $r,\Delta>0$ [...] We project these coordinates on the unit sphere using the operator ${\mathsf{P}}^{t}_{j}$ defined by [...] In order to keep the “large” coordinates $i\not\in S_{j,t}$ from growing too large, we project them onto the $\ell_{\infty}$ ball of radius $\Delta$ for some $\Delta>r$, and denote this projection by ${\mathsf{P}}_{\infty}$.
```

> [!notation]
> - $v_j$ — the output weight of unit $j$.
> - $c_j$ — the bias of unit $j$.
> - $\kappa$ — the initialization scale of the output weights.
> - $\rho$ — the initialization scale of the biases.
> - $\delta$ — the threshold below which a first-layer coordinate counts as small and is kept on the unit sphere.
> - $\Delta$ — the radius of the $\ell_\infty$ ball onto which the large first-layer coordinates are projected.

## Remarks

- The source writes the output weight as `a_j`, the bias as `b_j`, the projection threshold as `r`, the bias initialization scale as `rho`, and the ridge penalty as `λ_a`; this note writes $v_j$, $c_j$, $\delta$ and $\rho$, because `a` is an index in the result on the mean-field regime, `b` is a bias vector in this wiki's notation and `r` is the number of relevant directions of a target.
- The source says these modifications are not needed in practice for SGD to learn, and reports experiments in which both layers are trained together with plain SGD on the same targets, without the projections, and the saddle-to-saddle behaviour still appears (Figure 1 and Appendix A).
- The second phase is ordinary online SGD on a model that is linear in the output weights.
