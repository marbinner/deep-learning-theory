---
type: assumption
summary: The loss on one example is the exponential of minus an increasing convex function of the margin with bounded first and second derivatives, as the exponential and the logistic loss are.
axis: objective
source: "[[gronich2026implicit]]"
locator: "Appendix C.1"
review: draft
---

The training loss is the sum over the examples of $\psi(u)$, where $u$ is the margin of the example and

$$\psi(u) = \exp\bigl( - h(u) \bigr) .$$

The function $h$ is twice continuously differentiable on the whole line, with $0 < h'(u) \le C$ and $0 \le h''(u) \le C$ for some constant $C$ and every $u$.

> [!notation]
> - $\psi$ — the margin loss, a function of the margin $u$ of one example.
> - $u$ — the margin of one training example.
> - $h$ — the exponent of the loss: $h(u) = -\log \psi(u)$.
> - $C$ — a bound on the first two derivatives of $h$.

```quote
In this work we consider log-concave, exponentially-tailed losses. Namely, we consider a loss of the form

$$\mathcal{L}(\bm{\theta})=\sum_{i=1}^{m}\ell(y_{i}f(\mathbf{x}_{i};\bm{\theta}))~,$$

where $\ell(u)=e^{-\varphi(u)}$, and $\varphi\in C^{2}(\mathbb{R})$ with $\exists\Phi_{M}^{\prime},\Phi_{M}^{\prime\prime}>0:\forall u\in\mathbb{R}:0<\varphi^{\prime}(u)\leq\Phi_{M}^{\prime},0\leq\varphi^{\prime\prime}(u)\leq\Phi_{M}^{\prime\prime}$.
```

## Remarks

- The [[exponential loss]] is the case $h(u) = u$, and the [[logistic loss]] the case $h(u) = -\log \log (1 + \mathrm{e}^{-u})$.
- Since $h$ is convex and its slope is positive and bounded, the loss falls to zero as the margin grows, at an exponential rate that approaches a constant.
- [[Smooth decreasing loss with an exponential tail]] asks for a tail that is close to one exact exponential and does not ask for convexity of $h$. Neither condition contains the other.
