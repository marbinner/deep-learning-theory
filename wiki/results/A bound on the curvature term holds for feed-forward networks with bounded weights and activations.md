---
type: result
summary: For classification with cross-entropy loss on a feed-forward network with bounded weights and inputs and activations with bounded first and second derivatives, the curvature term of task arithmetic is bounded uniformly in the step size.
rigor: proved
kind: theorem
provenance: published
source: "[[zhou2025vectors]]"
locator: "Theorem 2, Section 2.3 and Appendix A.2"
assumes: ["[[Full-batch gradient descent on empirical task losses]]", "[[Bounded weights and activations of a feed-forward network]]"]
independent-of: [data, target, initialization, objective, regime]
about: ["[[Task arithmetic and model merging]]"]
uses: ["[[Task arithmetic (definition)]]"]
review: draft
---

Under [[Full-batch gradient descent on empirical task losses|full-batch gradient descent]], for classification tasks with the cross-entropy loss on a depth-$L$ feed-forward network whose weight matrices satisfy $\lVert W^{(\ell)} \rVert_2 \leq s_\ell$ and whose inputs satisfy $\lVert x \rVert_2 \leq M_x$, with activations whose first and second derivatives are bounded by two constants, the curvature term $C$ of [[Task arithmetic approximates multitask training up to a second-order term]] obeys

$$\bigl\lVert C \bigr\rVert_2 \;\leq\; N\, \frac{(h+1)(h+2)}{2}\, \lvert \alpha N + 1 \rvert\, H_{\max}\, G_{\max},$$

with the explicit bounds $G_{\max} \leq \sqrt{2}\, M_x\, \Pi\, \beta^{L-1}$ and $H_{\max} \leq 2\, \gamma\, M_x^2\, \Pi^2\, \beta^{2L-2}$, where $N$ is the number of tasks, $\Pi = \prod_\ell s_\ell$, $h$ is the number of epochs, and $\beta$, $\gamma$ bound the first and second derivatives of the activation. For [[Rectified linear activation|ReLU]] activations, $\gamma = 0$ and the bound simplifies to $N\, \frac{(h+1)(h+2)}{2}\, \lvert \alpha N + 1 \rvert\, \frac{1}{2}\sqrt{2}\, M_x^3\, \Pi^3\, \beta^{3L-3}$.

```quote
We also assume that the network is a depth-$L$ feed-forward network with weight matrices $W^{(1)},\dots,W^{(L)}$, with the property that there exist constants $s_{\ell}>0$ such that $\lVert W^{(\ell)}\rVert_{2}\leq s_{\ell}$. [...] We also assume that every input vector satisfies $\lVert x\rVert_{2}\leq M_{x}$. We assume that the activation functions have bounded first and second derivatives: there are $\beta_{\phi},\gamma_{\phi}>0$ such that $\sup_{z}|\phi^{\prime}(z)|\leq\beta_{\phi}\quad\text{and}\quad\sup_{z}|\phi^{\prime\prime}(z)|\leq\gamma_{\phi}.$ For the ReLU activation we have $\gamma_{\phi}=0$.

$\bigl\lVert C(\{\theta^{(j)}_{\mathrm{MT}}\}_{j=1}^{h})\bigr\rVert_{2}\;\leq\;T\,\frac{(h+1)(h+2)}{2}\,\lvert\alpha T+1\rvert\,H_{\max}\,G_{\max},$
```

> [!notation]
> - $\Pi$ — the product of the weight-norm bounds $\prod_\ell s_\ell$.
> - $N$ — the number of tasks; the source writes `T` for it.
> - $\beta$, $\gamma$ — the bounds on the first and second derivatives of the activation.
> - $H_{\max}$, $G_{\max}$ — bounds on the Hessian and the gradient terms of the curvature coefficient.
> - $h$ — the number of epochs, as in the source's theorem.

## Remarks

- The tasks are classification tasks with the cross-entropy loss; the source states this in the theorem it restates in Appendix A.2.
- The bound grows with the number of epochs as $h^2$ and with the number of tasks as $N^2$, and with the product of the weight-norm bounds; it says the gap between task arithmetic and multitask training is of order $\eta^2$ when the step size is small, though the source does not run the bound numerically on the trained networks.