---
type: result
summary: Along the distributional dynamics of a two-layer network the mean-field risk never increases, and a distribution is a fixed point exactly when the potential's gradient vanishes on its support.
rigor: proved
kind: proposition
provenance: published
source: "[[mei2018mean]]"
locator: "Proposition 2"
assumes: ["[[Wasserstein gradient flow]]", "[[Smooth potentials of the mean-field risk]]"]
independent-of: ["data", "target", "architecture", "initialization", "regime"]
uses: ["[[Mean-field limit (definition)]]", "[[The mean-field risk is convex in the distribution of neurons]]"]
models: ["[[Two-layer network]]"]
about: ["[[Global convergence in the mean-field regime]]"]
review: draft
---

Consider the two-layer network of [[Mean-field limit (definition)]] with unit $\upsilon$, and write its population risk as the functional $R(\rho)$ of the distribution of the neurons of [[The mean-field risk is convex in the distribution of neurons]]. Write the potential of a neuron at $\theta$ when the distribution is $\rho$ as

$$\Psi(\theta;\rho)=V(\theta)+\int U(\theta,\theta')\,\rho(\mathrm{d}\theta') .$$

Let $\rho_t$ solve the distributional dynamics

$$\partial_t\rho_t=2\nabla_\theta\cdot\bigl(\rho_t\,\nabla_\theta\Psi(\theta;\rho_t)\bigr) ,$$

which is the [[Wasserstein gradient flow]] of $R$ in the 2-Wasserstein geometry ([[mei2018mean]], Section 1.1). Assume [[Smooth potentials of the mean-field risk|that V and U are differentiable with bounded gradient]]. Then $R(\rho_t)$ is non-increasing in $t$, and a probability distribution $\rho$ is a fixed point of the dynamics if and only if

$$\operatorname{supp}(\rho)\subseteq\bigl\{\theta\in\mathbb{R}^D : \nabla_\theta\Psi(\theta;\rho)=0\bigr\} .$$

Every global minimizer of $R$ is a fixed point, but the set of fixed points is in general larger than the set of minimizers.

> [!notation]
> - $\Psi(\theta;\rho)$ — the potential seen by a neuron at $\theta$ when the distribution is $\rho$.
> - $\operatorname{supp}(\rho)$ — the support of the distribution $\rho$: the smallest closed set that carries all of its mass.

```quote
Assume $V(\,\cdot\,),U(\,\cdot\,,\,\cdot\,)$ to be differentiable with bounded gradient. If $\rho_{t}$ is a solution of the PDE (7), then $R(\rho_{t})$ is non-increasing. Further, probability distribution $\rho$ is a fixed point of the PDE (7) if and only if $\displaystyle{\rm supp}(\rho)\subseteq\Big\{\,{\bm{\theta}}\,:\;\;\;\nabla_{{\bm{\theta}}}\Psi({\bm{\theta}};\rho)={\mathbf{0}}\,\Big\}\,.$ [...] Note that global optimizers of $R(\rho)$, defined by condition (17), are fixed points, but the set of fixed points is, in general, larger than the set of optimizers.
```

## Proof

In the source, the supplementary information of [[mei2018mean]], Section 7. The risk decreases because its derivative along the flow is minus the squared norm of the velocity field, and the fixed points are read off the continuity equation: a distribution is fixed exactly when the velocity vanishes on its support.

## Remarks

- The statement is a characterization of the stationary distributions of the flow, not a convergence statement. It says where the flow can stop, and that this is a larger set than the minimizers of the risk; [[A separating Wasserstein gradient flow of a partially one-homogeneous model converges to a global minimizer]] gives conditions under which a flow that converges cannot stop at one of the extra points.
- The statement holds for any unit $\upsilon$ whose potentials satisfy the smoothness condition, and for any data distribution: the data enter only through $V$ and $U$. It is therefore the architecture, the data and the target that the note lists as parts on which the result does not depend. The regime is listed there too, because the statement is about the continuum flow itself and has no size in it.
- The source writes the time-change function of the step size, $\xi(t)$, as a positive factor in front of the right-hand side of the PDE (7). It is set to one here: a positive factor that depends on time alone does not change the fixed points, and the statement is about them.
- The source writes the width as `N`, the distribution as `\rho` and the potential as `\Psi`, and its fixed point condition (20) is the one displayed above.
