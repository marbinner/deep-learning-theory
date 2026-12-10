---
type: result
summary: For a smooth homogeneous network trained by gradient descent with the exponential loss, a smoothed normalized margin never decreases once the training loss is below the separation threshold.
rigor: proved
kind: theorem
provenance: published
source: "[[lyu2020gradient]]"
locator: "Theorem 4.2"
assumes: ["[[Homogeneous network training conditions]]", "[[Twice continuously differentiable network output]]", "[[No explicit regularization]]", "[[Gradient descent (definition)]]", "[[Small constant learning rate]]"]
independent-of: [data, target, initialization, regime]
uses: ["[[Smoothed normalized margin]]"]
quantity: ["[[Smoothed normalized margin]]"]
about: ["[[Implicit bias of homogeneous networks]]"]
review: draft
---

Let $\Phi$ be a [[homogeneous network]] of order $L$ with a [[twice continuously differentiable network output]], trained on data $(x_i, y_i)$ by [[Gradient descent (definition)|gradient descent]] with a [[small constant learning rate]], under the [[homogeneous network training conditions]]. Then there is a $(1 - O(1/\log \frac{1}{\mathcal{L}}))$-multiplicative approximation of the [[smoothed normalized margin]], $\hat\gamma(\theta)$, such that for every $t > t_0$:

- $\hat\gamma(\theta_{t+1}) \ge \hat\gamma(\theta_t)$;
- either $\hat\gamma(\theta_{t+1}) > \hat\gamma(\theta_t)$ or the direction $\theta_{t+1} / \lVert \theta_{t+1} \rVert$ does not change;
- the training loss $\mathcal{L}(\theta_t) \to 0$ and the parameter norm $\lVert \theta_t \rVert \to \infty$ as $t \to \infty$, and so $\lvert \bar\gamma(\theta_t) - \hat\gamma(\theta_t) \rvert \to 0$.

The function $\hat\gamma$ is technical: it is built from the training loss through an integral that cancels the error a finite learning rate makes at each step (the source's Appendix E).

> [!notation]
> - $\hat\gamma$ — the smoothed normalized margin for gradient descent, which approximates the normalized margin multiplicatively.

```quote
Under assumptions (S1), (A2) - (A4), (S5), there exists an $(1-O(1/(\log\frac{1}{\mathcal{L}})))$-multiplicative approximation function $\hat{\gamma}({\bm{\theta}})$ for the normalized margin such that the following statements are true for gradient descent:

- 1.

For all $t>t_{0}$, $\hat{\gamma}({\bm{\theta}}(t+1))\geq\hat{\gamma}({\bm{\theta}}(t))$;

- 2.

For all $t>t_{0}$, either $\hat{\gamma}({\bm{\theta}}(t+1))>\hat{\gamma}({\bm{\theta}}(t))$ or $\frac{{\bm{\theta}}(t+1)}{\|{\bm{\theta}}(t+1)\|_{2}}=\frac{{\bm{\theta}}(t)}{\|{\bm{\theta}}(t)\|_{2}}$;

- 3.

$\mathcal{L}({\bm{\theta}}(t))\to 0$ and $\|{\bm{\theta}}(t)\|_{2}\to\infty$ as $t\to+\infty$; therefore, $\lvert\bar{\gamma}({\bm{\theta}}(t))-\hat{\gamma}({\bm{\theta}}(t))\rvert\to 0$.
```

## Proof

In the source, Theorem 4.2, which is a corollary of its Theorem E.2. The proof follows the one for gradient flow, with a discrete correction that the finite step makes necessary.

## Remarks

- The discreteness of the steps is why the smoothed margin for gradient descent is not the one for gradient flow: the source defines $\hat\gamma$ so that it grows slightly slower than the gradient-flow margin, cancelling the discretization error (its Appendix E.2).
- The multiplicative approximation means $\hat\gamma$ underestimates the normalized margin by a factor that tends to one as the loss falls; the gradient-flow margin underestimates it additively.
- The same statement holds for [[Gradient flow (definition)|gradient flow]] with the additive margin: [[Gradient flow increases the smoothed normalized margin on a homogeneous network]].
- The source states the condition on the learning rate informally, as its (S5), and gives in its Appendix E.1 a bound that lets the learning rate grow as the loss falls.
- The statement is about any training set with labels in $\{-1, 1\}$ and any starting point from which training reaches the separation threshold. The training loss is the sum of the losses alone, so there is [[no explicit regularization]].
