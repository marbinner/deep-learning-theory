---
type: definition
kind: procedure
aliases: [FGSM]
summary: The adversarial example $x + \varepsilon \, \mathrm{sign}(\nabla_x \ell)$, from the linearization of the loss in the input, with one evaluation of the gradient.
axis: algorithm
source: "[[goodfellow2015explaining]]"
locator: "Section 4"
review: draft
---

Let $\ell(\theta, x, y)$ be the cost that training minimizes, evaluated at the parameters $\theta$, the input $x$ and the label $y$. The **fast gradient sign method** (FGSM) perturbs the input by

$$\tilde x = x + \varepsilon \, \mathrm{sign}\bigl(\nabla_x \ell(\theta, x, y)\bigr),$$

the sign of the gradient of the cost with respect to the input, scaled by $\varepsilon$. It is the maximizer of the linearization of the cost in $\delta$ over the ball $\lVert \delta \rVert_\infty \le \varepsilon$, and it costs one backpropagation. Kurakin et al. call it the fast method and note that it does not require an iterative procedure.

> [!notation]
> - $\tilde x$ — the adversarial example that the procedure returns: the input $x$ with the perturbation added.
> - $\varepsilon$ — the radius of the perturbation set $\mathcal{S}$: the maximum change allowed to the input.
> - $\mathcal{S}$ — the set of allowed perturbations around an input: the norm ball of radius $\varepsilon$ around $x$ that the adversary may move the input in, written $x + \mathcal{S}$ for the ball itself.
> - $\delta$ — the perturbation added to the input $x$ to make the adversarial example.
> - $\mathrm{sign}$ — the sign function, applied to a vector coordinate by coordinate: $+1$ for a positive entry, $-1$ for a negative one.

```quote
We can linearize the cost function around the current value of ${\bm{\theta}}$, obtaining an optimal max-norm constrained pertubation of $${\bm{\eta}}={\epsilon}{\text{sign}}\left(\nabla_{\bm{x}}J({\bm{\theta}},{\bm{x}},y)\right).$$ We refer to this as the “fast gradient sign method” of generating adversarial examples. Note that the required gradient can be computed efficiently using backpropagation.
```

## Remarks

- The source writes the cost as `J` and the perturbation as `η` (for the max-norm ball); this page writes the cost as $\ell$, in line with [[Cross-entropy loss]], and the perturbation as $\varepsilon \, \mathrm{sign}(\cdot)$ inside the adversarial example $\tilde x$. The gradient is with respect to the input, not the parameters.
- For logistic regression the method is exact: it gives the most damaging adversarial example in the $\ell_\infty$ box, not an approximation ([[goodfellow2015explaining]], Figure 2). For a non-linear model it linearizes, and [[madry2019towards]] read it as a one-step scheme for maximizing the inner problem of adversarial training.
- [[Projected gradient descent adversary]] is the iterative version: many small steps of the same sign, clipped back into the ball after each step.
