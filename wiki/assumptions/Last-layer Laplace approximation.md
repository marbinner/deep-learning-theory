---
type: assumption
summary: The Laplace approximation is taken over the weights of the output layer alone, with the weights of every earlier layer held at their fitted values.
axis: algorithm
source: "[[daxberger2021laplace]]"
locator: "Section 2, Four Components"
review: draft
---

The network has $L$ layers, and the posterior is taken over the weights $W^{(L)}$ of the output layer only. The weights of the first $L-1$ layers, the feature extractor, stay at their fitted values $\hat\theta$, so the approximation is a [[laplace approximation]] of a posterior on $W^{(L)}$ for the model

$$f(x; \theta) = W^{(L)} g(x) + b^{(L)}, \qquad g(x) = \varphi\bigl(W^{(L-1)} \cdots \varphi(W^{(1)} x + b^{(1)}) \cdots + b^{(L-1)}\bigr),$$

with the features $g(x)$ fixed by $\hat\theta$.

```quote
Another simple way to scale the LA to large NNs (without Hessian approximations) is the subnetwork LA [27], which only treats a subset of the model parameters probabilistically with the LA and leaves the remaining parameters at their MAP-estimated values. An important special case of this applies the LA to only the last linear layer of an $L$-layer NN, while fixing the feature extractor defined by the first $L-1$ layers at its MAP estimate [37, 28]. This last-layer LA is cost-effective yet compelling both theoretically and in practice [28].
```

> [!notation]
> - $g(x)$ — the features of the last hidden layer, computed with the fitted weights of every earlier layer.

## Remarks

- The features do not change after training, so the approximation is a posterior over a model that is linear in its parameters once trained; the source calls this case cost-effective and compelling both theoretically and in practice.
- The source notes that for the last-layer approximation the Hessian of the posterior coincides with the generalized Gauss-Newton matrix of the log likelihood, as in [[generalized gauss-newton posterior covariance]], so the approximation of the predictive obtained by linearizing the network at $\hat\theta$ is exact there.
- It leaves out everything that depends on the posterior spreading over the hidden layers: the covariance of the output is the Jacobian of the output layer times the posterior covariance times its transpose.