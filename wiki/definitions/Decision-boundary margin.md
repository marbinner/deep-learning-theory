---
type: definition
kind: quantity
summary: "The distance from a correctly classified input to the decision boundary of its class, measured in the input space."
source: "[[xu2023exploring]]"
locator: "Section 3, Eq. (2)"
review: draft
---

For a classifier with parameters $\theta$ and a correctly classified input $(x,y)$, let $\Gamma_y(\theta)$ be the decision boundary for class $y$. The **decision-boundary margin** $\rho_\theta(x)$ is the distance from $x$ to $\Gamma_y(\theta)$, measured in the input space in a norm $\lVert \cdot \rVert$:

$$\rho_\theta(x) = \min_{\hat x} \left\{ \lVert \hat x - x \rVert : \hat x \in \Gamma_y(\theta) \right\}.$$

```quote
For a correctly classified point $(x,y)$, its margin $R_{\theta}(x)$ is defined to be the distance from $x$ to the decision boundary for class $y$. That is,

$$R_{\theta}(x)=\min_{\hat{x}}\|\hat{x}-x\|_{p}\quad\textrm{s.t.}\quad\phi_{\theta}^{y}(\hat{x})=0$$

(2)

where $\|\cdot\|_{p}$ is the $\ell_{p}$ norm with $1\leq p\leq\infty$.
```

> [!notation]
> - $\rho_\theta(x)$ — the decision-boundary margin of input $x$ under parameters $\theta$: the distance from $x$ to the decision boundary of its class.
> - $\Gamma_y(\theta)$ — the decision boundary for class $y$ under parameters $\theta$, the set of inputs at which the gap between the score of class $y$ and the largest score of another class is zero.
> - $\hat x$ — a point on the decision boundary.

## Remarks

- The source writes the margin as `R_{\theta}(x)` and the norm as `\ell_{p}`. This note writes the margin as $\rho_\theta(x)$ because $R$ is the risk in the wiki's notation, and writes the norm as $\lVert \cdot \rVert$ because $p$ is the number of parameters.
- The source distinguishes this input-space margin from the logit margin, the gap between the logits of the correct class and the largest other class ([[xu2023exploring]], Section 3), and notes that larger logit margin values do not necessarily correspond to larger margins ([[xu2023exploring]], Section 2). The wiki's [[Margin (definition)]] is the logit-type margin for a linear predictor.
