---
type: result
summary: At a minimum of a one-hidden-layer rectified network with a nonzero Hessian, rescaling the two layers by opposite factors leaves the function unchanged and can make the spectral norm of the Hessian as large as one likes.
rigor: proved
kind: theorem
provenance: published
source: "[[dinh2017sharp]]"
locator: "Theorem 4; Theorem 5 for deeper networks"
assumes: ["[[Bias-free fully connected ReLU network]]", "[[A minimum with a nonzero Hessian]]"]
independent-of: [data, target, initialization, algorithm, regime]
about: ["[[Flat minima]]"]
review: draft
---

Let $f$ be a [[Bias-free fully connected ReLU network]] with one hidden layer and a linear output layer, $f(x;\theta) = \varphi(\theta_1 x)\,\theta_2$ with parameters $\theta = (\theta_1, \theta_2)$. At a local minimum $\theta$ of the training objective at which the Hessian is not zero, for every $M > 0$ there is a factor $s > 0$ such that the parameters $(s\theta_1, s^{-1}\theta_2)$ compute the same function as $\theta$ and the Hessian of the objective at them has spectral norm at least $M$.

> [!notation]
> - $s$ — the factor by which the first layer's weights are multiplied and the second layer's divided.
> - $M$ — the lower bound that the spectral norm of the Hessian is made to exceed.
> - $D$ — the block-diagonal matrix that multiplies the first layer's block by $s^{-1}$ and the second layer's block by $s$.
> - $\gamma$ — a nonzero diagonal entry of the Hessian at the minimum.
> - $r$ — the rank of the Hessian at the minimum.

```quote
Theorem 4. For a one-hidden layer rectified neural network of the form $$y=\phi_{rect}(x\cdot\theta_{1})\cdot\theta_{2},$$ and critical point $\theta=(\theta_{1},\theta_{2})$ being a minimum for $L$, such that $(\nabla^{2}L)(\theta)\neq 0$, $\forall M>0,\exists\alpha>0,{\left|\kern-1.07639pt\left|\kern-1.07639pt\left|(\nabla^{2}L)\big(T_{\alpha}(\theta)\big)\right|\kern-1.07639pt\right|\kern-1.07639pt\right|}_{2}\geq M$ where ${\left|\kern-1.07639pt\left|\kern-1.07639pt\left|(\nabla^{2}L)\big(T_{\alpha}(\theta)\big)\right|\kern-1.07639pt\right|\kern-1.07639pt\right|}_{2}$ is the spectral norm of $(\nabla^{2}L)\big(T_{\alpha}(\theta)\big)$.
```

## Proof

In the source, from the non-negative homogeneity of the rectified activation: $\varphi(s\theta_1 x)\,s^{-1}\theta_2 = s\varphi(\theta_1 x)\,s^{-1}\theta_2 = f(x;\theta)$, so the rescaled parameters compute the same function. Differentiating the identity $\mathcal{L}(\theta_1, \theta_2) = \mathcal{L}(s\theta_1, s^{-1}\theta_2)$ twice gives the Hessian at the rescaled point as $D \nabla_\theta^2 \mathcal{L}(\theta) D$, where $D$ multiplies the block of the first layer by $s^{-1}$ and the block of the second by $s$. A nonzero positive semidefinite Hessian, as at a minimum, has a positive diagonal entry, so the Frobenius norm of the rescaled Hessian is at least $s^{-2}\gamma$ for some $\gamma > 0$, and since all norms are equivalent in finite dimension the spectral norm exceeds $M$ for $s$ small enough.

## Remarks

- The source proves the same conclusion for a network with several hidden layers as Theorem 5: at a minimum whose Hessian has rank $r$, a rescaling that preserves the function gives an observationally equivalent parameter with $r - \min_k n_k$ eigenvalues of the Hessian larger than $M$, where $n_k$ is the number of parameters in layer $k$.
- The result is stated for the spectral norm of the Hessian; the source draws the same conclusion for the trace in the text after the theorem. The source treats the neighbourhood measure of [[keskar2016large]] separately, in Section 4.3, and says it has not shown the corresponding problem for the random-subspace version of that measure.
- The function computed does not change, so the result does not say that the rescaled parameter generalizes differently; the source states that its scale transformation does not affect generalization because the behaviour of the function is identical. What the result says is that the sharpness of a minimum is not a property of the function alone.
- The source writes `\alpha` for the rescaling factor, which is written $s$ here.
