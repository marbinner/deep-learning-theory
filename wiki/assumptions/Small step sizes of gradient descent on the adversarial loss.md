---
type: assumption
summary: Gradient descent on the adversarial loss starts at the origin and takes step sizes of order one over the product of a constant, the dimension and the sample size, times the quantity M set by the margins and the radius.
axis: algorithm
source: "[[chen2021benign]]"
locator: "Assumption 4.3"
review: draft
---

The [[Gradient descent (definition)|gradient descent]] that minimizes the adversarial loss of [[Adversarial training on a sub-Gaussian mixture with label flips]] starts at $\theta_0 = 0$ and uses step sizes $\alpha_0 = 1/(G d n)$ at the first step and $\alpha_t = \alpha \le 1/(G d n M)$ afterwards, for a constant $G$ and

$$M = \max\bigl\{ \bigl[ 2d + \varepsilon (q-1) d^{\frac{3q-2}{2q-2}} / \bar\gamma \bigr] \exp\bigl( -\gamma^2/(Gd) + \varepsilon/G \bigr),\ 1 \bigr\},$$

with $\bar\gamma$ and $\gamma$ the standard and adversarial margins of the training sample and $q$ the conjugate exponent of the perturbation norm.

```quote
Assumption 4.3. The gradient descent starts at $\mathbf{0}$, and the step sizes are set as $\alpha_{0}=1/(Gdn)$, $\alpha_{t}=\alpha\leq 1/(GdnM)$ for $M=\max\{[2d+\epsilon(q-1)d^{\frac{3q-2}{2q-2}}/\gamma]\exp(-\gamma^{2}/(Gd)+\epsilon/G),1\}$ and a constant $G$.
```

> [!notation]
> - $G$ — the constant that fixes the step sizes of gradient descent on the adversarial loss: the smaller $G$, the larger the steps.
> - $q$ — the conjugate exponent of the perturbation norm: $1/p + 1/q = 1$, where $p$ is the norm of the perturbation ball.
> - $\varepsilon$ — the radius of the perturbation ball, as in [[Adversarial training]]; the source writes it with the short epsilon.
> - $M$ — the quantity that the later step sizes of gradient descent on the adversarial loss are bounded by, through the margins and the perturbation radius.
> - $\bar\gamma$, $\gamma$ — the standard and adversarial margins of the training sample: the smallest margin over the unit-norm weight vectors, with and without the worst-case perturbation inside each ball.
> - $\alpha$, $\alpha_0$ — the step sizes of gradient descent on the adversarial loss, at the first step and afterwards.

## Remarks

- The condition is one assumption about the algorithm in [[wang2022convergence]], which proves convergence for the whole family of step-size rules; here the source needs the step sizes small enough for its own proof, and says they are "inspired by Li et al. (2020)" (Section 4.1).
- The origin start $\theta_0 = 0$ is what the margins of the training sample are measured against: at zero the loss is the same for every example, and the first steps move the weight vector in the direction of the class means.
- The source notes that in practice the parameters are initialized with a small random vector (footnote of Algorithm 1), and this assumption replaces that by the origin "for the ease of theoretical analysis".