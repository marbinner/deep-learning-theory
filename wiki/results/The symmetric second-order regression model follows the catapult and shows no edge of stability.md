---
type: result
summary: In the second-order regression model with one output and a curvature matrix of eigenvalues minus one and one, the rescaled curvature moves away from four and the model does not settle at the edge of stability.
rigor: proved
kind: proposition
provenance: published
source: "[[agarwala2022second]]"
locator: "Section 2.2.1, Eqs. (10) and (11)"
assumes: ["[[Second-order regression model (definition)]]", "[[Gradient descent (definition)]]"]
independent-of: ["data", "target", "initialization"]
excludes: ["[[Edge of stability]]"]
about: ["[[Catapult mechanism]]"]
models: ["[[Quadratic models of training]]"]
review: draft
---

Let the objective be the [[Second-order regression model (definition)|second-order regression model]] with one output, $z(\theta)=\frac{1}{2}\left(\theta^\top Q\theta-E\right)$ and $\mathcal{L}=z^2/2$, with $Q$ a symmetric $2\times2$ matrix, $E=0$, and eigenvalues $-1$ and $1$ (the source rescales $\tilde z$ so that the two eigenvalues have magnitude one). Write $\tilde z_t=\eta z_t$ and $T_t(0)=\eta\lVert J_t\rVert^2$, where $J_t=\partial z/\partial\theta$ at $\theta_t$. Then [[Gradient descent (definition)|gradient descent]] with step size $\eta$ satisfies

$$\tilde z_{t+1}-\tilde z_t=-\tilde z_tT_t(0)+\tilde z_t^3,\qquad T_{t+1}(0)-T_t(0)=\tilde z_t^2\left(T_t(0)-4\right).$$

Hence $T_t(0)$ decreases while it is below $4$ and increases while it is above $4$: the curvature is driven away from $4$, and no trajectory that starts far from $T(0)=2$ ends up near it. The model is the one-sample linear network of the catapult phase, and the source reports that it shows neither progressive sharpening nor edge-of-stability behaviour.

```quote
If the eigenvalues of $\mathbf{Q}$ are $\{-\omega,\omega\}$, and $E=0$, the model becomes equivalent to a single hidden layer linear network with one training datapoint (Appendix A.1) - also known as the catapult phase dynamics. This model doesn’t exhibit sharpening or edge-of-stability behavior [...] For $E=0$, we can see that $\sign(\Delta T(0))=\sign(T_{t}(0)-4)$, as in Lewkowycz et al. (2020) - so convergence requires strictly decreasing curvature.
```

> [!notation]
> - $\tilde z_t$ — the residual at step $t$, rescaled by the step size, $\tilde z_t=\eta z_t$.
> - $T_t(0)$ — the rescaled squared norm of the Jacobian at step $t$, $T_t(0)=\eta\lVert J_t\rVert^2$, the curvature of the model.
> - $J_t$ — the Jacobian $\partial z/\partial\theta$ at $\theta_t$.

## Proof

In the source, Appendix B.1 derives Eqs. (10) and (11) from the gradient descent update of the one-output model by writing the dynamics in the conserved quantity $E$ and the curvature $T(0)$; they are the case $\lambda=-1$ of the general Eqs. (53) and (54) after the rescaling of $\tilde z$. The sign of $T_{t+1}(0)-T_t(0)$ is the sign of $T_t(0)-4$. The equivalence with the one-sample linear network is in Appendix A.1, and the absence of edge-of-stability behaviour follows from the sign: a trajectory below $4$ has a decreasing curvature and one above $4$ an increasing one, so the curvature does not settle at the smaller value $2/\eta$.

## Remarks

- The source first states the equivalence for eigenvalues `{-ω,ω}` and then assumes without loss of generality that they are `{-1,1}`, which it achieves by rescaling $\tilde z$; Eqs. (10) and (11) are written in that normalization. For general `ω` the dynamics has the extra terms of Eqs. (53) and (54), so this page states the result for eigenvalues $-1$ and $1$.
- The source writes the curvature as $T(0)=\eta JJ^\top$, a scalar because the output is one-dimensional; this page writes it $T_t(0)=\eta\lVert J_t\rVert^2$ and declares $J_t$ as the Jacobian.
- The source calls the equivalent network the catapult phase dynamics of [[lewkowycz2020large]]: one hidden layer of linear units, one training point, and the loss $\mathcal{L}=z^2/2$ (Appendix A.1).
- The condition is on the eigenvalues of $Q$, not on a network: the model is the second-order expansion, and the statement says nothing about a network whose expansion it is.
- For $E\ne0$ the source reports a region in which the curvature can increase, but still no edge-of-stability behaviour (Appendix B.1).
