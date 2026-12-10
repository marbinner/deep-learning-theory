---
type: result
summary: For linearly separable data and an exponential-tail loss, stochastic gradient descent with a small fixed learning rate converges in direction to the maximum-margin classifier.
rigor: proved
kind: theorem
provenance: published
source: "[[nacson2019stochastic]]"
locator: "Theorem 2"
assumes: ["[[Linearly separable data]]", "[[Linear predictor]]", "[[Smooth decreasing loss with an exponential tail]]", "[[No explicit regularization]]", "[[Stochastic gradient descent (definition)]]", "[[Small constant learning rate]]", "[[Infinite training time]]"]
independent-of: [initialization]
uses: ["[[Maximum-margin classifier]]"]
shows: ["[[Implicit bias]]"]
review: draft
---

Let the data be [[linearly separable data]], and let the loss $\psi$ satisfy [[smooth decreasing loss with an exponential tail]]. Run [[stochastic gradient descent (definition)|stochastic gradient descent]] on the training loss of a [[linear predictor]],

$$\mathcal{L}(w) = \sum_{i=1}^n \psi(y_i w^\top x_i),$$

with minibatches of $B$ distinct examples and a fixed learning rate $\eta$. The minibatches are drawn either uniformly with replacement or so that every epoch visits every example once, and $\eta$ is below the bound that the source states for the scheme. Then, for almost every dataset and any initial weight $w_0$, there is a bounded vector $\xi_t$ such that

$$w_t = \hat w \log\left(\frac{\eta t}{n}\right) + \xi_t,$$

where $\hat w$ is the [[maximum-margin classifier]]. Consequently,

$$\lim_{t\to\infty} \frac{w_t}{\lVert w_t \rVert} = \frac{\hat w}{\lVert \hat w \rVert},$$

and the distance between the two directions is $O(1/\log t)$.

> [!notation]
> - $\xi_t$ — the residual of the iterates from $\hat w \log(\eta t/n)$.

```quote
For almost all datasets for which the assumptions of Theorem 1 hold, if $-\ell^{\prime}(u)$ has a tight exponential tail (Assumption 4), then the iterates of SGD, for any ${\mathbf{w}}(0)$, will behave as:

$${\mathbf{w}}(t)=\hat{\mathbf{w}}\log\left(\frac{\eta}{B}\cdot\frac{t}{K}\right)+\boldsymbol{\rho}(t),$$

(9)

where $\hat{\mathbf{w}}$ is the following $L_{2}$ max margin separator:

$$\hat{\mathbf{w}}=\underset{\mathbf{\mathbf{w}}\in\mathbb{R}^{d}}{\mathrm{argmin}}\left\lVert\mathbf{w}\right\rVert^{2}\,\,\mathrm{s.t.}\,\,\mathbf{w}^{\top}\mathbf{x}_{n}\geq 1,$$

(10)

and the residual $\|\boldsymbol{\rho}(t)\|$ is bounded almost surely in the first case of Theorem 1 (random sampling with replacement), or surely in the second case (sampling without replacement).
```

## Proof

In the source, Appendix B.1. The proof reduces the SGD iterates to the gradient descent iterates of [[soudry2018implicit]] plus a term that stays bounded, and uses the fact that only the gradients of the support vectors remain significant as the loss falls.

## Remarks

- The source writes the iterates as `w(t)` and the logarithm as `\log(η t / (B K))`, with `K = N/B` minibatches per epoch. Since $B K = n$, this page writes the same argument as $\eta t/n$.
- The largest learning rate for which the loss converges is proportional to $B$ when the minibatches are drawn with replacement, so the bound on $\eta/B$ does not depend on the batch size in that case.
- The rate is the same as for gradient descent. The source also shows that when the learning rate is kept proportional to $B$, the rate in epochs does not depend on $B$ if the support vectors span the data.
