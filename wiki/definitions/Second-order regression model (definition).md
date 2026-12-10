---
type: definition
kind: object
summary: A model whose output is a quadratic function of the parameters, the second-order expansion of a network in its weights, trained with the squared loss.
axis: [objective, architecture]
source: "[[agarwala2022second]]"
locator: "Section 2.1, Eq. (1); Section 3.1, Eq. (19)"
review: draft
---

A **second-order regression model** is a model of a training run whose output is a quadratic function of the parameters,

$$z(\theta)=\zeta+G^\top\theta+\frac{1}{2}\mathcal{Q}(\theta,\theta),$$

where $\zeta$ is a vector, $G$ a matrix and $\mathcal{Q}$ a tensor symmetric in its last two indices, trained with the squared loss $\mathcal{L}=\frac{1}{2}\lVert z\rVert^2$. It is the second-order expansion of a network's output in its parameters, so it is the first correction to the linearized model of the [[neural tangent kernel]]. With one output, $G=0$ and $\zeta=-\frac{1}{2}E$, it reduces to

$$z=\frac{1}{2}\left(\theta^\top Q\theta-E\right),$$

with $Q$ a symmetric matrix and $E$ a scalar fixed by the data, and the loss $\mathcal{L}=z^2/2$ is a quartic function of the parameters.

```quote
We consider the optimization of the quadratic loss function $\mathcal{L}(\bm{\theta})=z^{2}/2$, where $z$ a quadratic function on the $P\times 1$-dimensional parameter vector $\bm{\theta}$ and $\mathbf{Q}$ is a $P\times P$ symmetric matrix: [...] This can be interpreted either as a model in which the predictive function is quadratic in the input parameters, or as a second-order approximation to a more complicated non-linear function such as a deep network.
```

> [!notation]
> - $z$ — the output of the model, or the residual of a network on a training point.
> - $\zeta$ — the constant part of the output, the value of the expansion at the reference point.
> - $G$ — the linear coefficient of the output, the Jacobian of the expansion at the reference point.
> - $\mathcal{Q}$ — the symmetric tensor of second derivatives of the output at the reference point.
> - $Q$ — the symmetric matrix of the one-output model, the second derivative of $z$ in the parameters.
> - $E$ — the scalar fixed by the data in the one-output model.

## Remarks

- The source writes the parameters as `θ`, the output as `z`, the tensor as `Q` and the conserved scalar as `E`; this page writes the tensor $\mathcal{Q}$ and the one-output matrix $Q$ to keep the two apart.
- The general model of the source has several outputs and parameters, and the source studies the limit in which their numbers grow with a fixed ratio; the one-output model is the case of a single output (Section 3.1).
- With $\mathcal{Q}=0$ the model is the linearized network of the [[neural tangent kernel]], in which the output is linear in the parameters and the Jacobian is constant; the quadratic term is the first correction to it (Section 3.1).
