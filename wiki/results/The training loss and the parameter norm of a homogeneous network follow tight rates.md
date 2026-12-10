---
type: result
summary: For a homogeneous network trained by gradient flow or gradient descent with the exponential loss, the training loss falls and the parameter norm grows at tight rates that depend on the order of homogeneity.
rigor: proved
kind: theorem
provenance: published
source: "[[lyu2020gradient]]"
locator: "Theorem 4.3"
assumes: ["[[Homogeneous network training conditions]]", "[[No explicit regularization]]", "[[Gradient flow (definition)]]", "[[Gradient descent (definition)]]", "[[Small constant learning rate]]"]
independent-of: [data, target, initialization, regime]
uses: ["[[Smoothed normalized margin]]"]
about: ["[[Implicit bias of homogeneous networks]]"]
review: draft
---

Let $\Phi$ be a [[homogeneous network]] of order $L$ trained on data $(x_i, y_i)$ under the [[homogeneous network training conditions]]. For [[Gradient flow (definition)|gradient flow]], with a [[locally Lipschitz network output with a chain rule]], or for [[Gradient descent (definition)|gradient descent]] with a [[twice continuously differentiable network output]] and a [[small constant learning rate]], the training loss and the parameter norm satisfy the tight bounds

$$\mathcal{L}(\theta_t) \asymp \frac{1}{T (\log T)^{2-2/L}} \quad \text{and} \quad \lVert \theta_t \rVert \asymp (\log T)^{1/L},$$

up to constant factors, where $T = t$ for gradient flow and $T = \sum_{\tau = t_0}^{t-1} \eta(\tau)$ for gradient descent. The source writes the two bounds with $\Theta$; the wiki writes orders of growth with $\asymp$ only where both sides hold, so the statement above says each bound holds up to a constant factor in both directions.

> [!notation]
> - $T$ — the total time: $t$ under gradient flow, and the sum of the learning rates of the steps taken under gradient descent.
> - $\tau$ — the index of a step, over which the learning rates are summed.
> - $g$ — the inverse of the function that writes the loss in terms of the margin, for losses for which the source gives a general rate.

```quote
For gradient flow under assumptions (A1) - (A4) or gradient descent under assumptions (S1), (A2) - (A4), (S5), we have the following tight bounds for training loss and weight norm:

$$\mathcal{L}({\bm{\theta}}(t))=\Theta\left(\frac{1}{T(\log T)^{2-2/L}}\right)\qquad\text{and}\qquad\|{\bm{\theta}}(t)\|_{2}=\Theta\left((\log T)^{1/L}\right),$$

where $T=t$ for gradient flow and $T=\sum_{\tau=t_{0}}^{t-1}\eta(\tau)$ for gradient descent.
```

For gradient flow, at every large enough time $t$ the loss is of order $\frac{1}{t (\log t)^{2-2/L}}$ and the norm of order $(\log t)^{1/L}$. For a loss with a slower inverse, the source gives the general form $\mathcal{L}(\theta_t) \asymp \frac{g(\log t)^{2/L}}{t (\log t)^2}$ with $g$ the inverse of the function that writes the loss (its Theorem A.10).

## Remarks

- The source states the two bounds with $\Theta$ and calls them tight, so each holds up to constant factors in both directions. It gives no lower-bound construction for the network rates; the only matching construction it cites is the linear one in [[soudry2018implicit]].
- The rates depend on the order of homogeneity $L$: the norm grows like $(\log T)^{1/L}$ and the loss is bounded by $\frac{1}{T (\log T)^{2-2/L}}$. Reading the bounds, a larger $L$ gives a slower-growing norm and a smaller bound on the loss, though the source states no such comparison. For a linear predictor, $L = 1$, the bounds give the rates [[soudry2018implicit]] prove for the linear case: the loss falls at least as fast as $1/t$ and the norm grows like $\log t$ up to an $O(\log\log t)$ residual.
- The rates hold once the training loss is below the separation threshold, because they are proved from the monotonicity of the smoothed normalized margin, which holds from that time on.
- The statement covers both algorithms in one note because the source states the two bounds in one theorem, under the assumptions of each algorithm.
- The statement is about any training set with labels in $\{-1, 1\}$ and any starting point from which training reaches the separation threshold. The training loss is the sum of the losses alone, so there is [[no explicit regularization]].
