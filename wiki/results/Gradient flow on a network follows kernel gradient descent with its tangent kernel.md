---
type: result
summary: Under gradient flow on the squared loss, the outputs of any network on the training inputs evolve by a linear equation whose matrix is the network's tangent kernel at the current parameters.
rigor: proved
kind: lemma
provenance: published
source: "[[arora2019exact]]"
locator: "Lemma 3.1"
uses: ["[[Neural tangent kernel (definition)]]"]
frameworks: ["[[Neural tangent kernel]]"]
review: draft
---

Let a network compute $f(\theta, x)$ with parameters $\theta \in \mathbb{R}^p$, and train it by gradient flow on the total squared loss,

$$\ell(\theta) = \frac{1}{2}\sum_{i=1}^{n}\bigl(f(\theta, x_i) - y_i\bigr)^2, \qquad \frac{\mathrm{d}\theta_t}{\mathrm{d}t} = -\nabla_\theta \ell(\theta_t).$$

Write $f(\theta_t, X) = \left(f(\theta_t, x_i)\right)_{i \in [n]} \in \mathbb{R}^n$ for the outputs on the training inputs and $y = (y_i)_{i \in [n]}$. Then

$$\frac{\mathrm{d}}{\mathrm{d}t} f(\theta_t, X) = -\hat\Theta_t(X, X)\,\bigl(f(\theta_t, X) - y\bigr),$$

where $\hat\Theta_t(X, X)$ is the [[Neural tangent kernel (definition)|neural tangent kernel]] at time $t$, evaluated on the training inputs.

## Proof

In the source, Appendix C: differentiate the outputs with respect to $t$ and apply the chain rule. The learning rate is one; with learning rate $\eta$ the right-hand side is multiplied by $\eta$.

## Remarks

- The source writes `H(t)` for the kernel matrix. This wiki's $H$ is the Hessian of the training objective, so the matrix is written $\hat\Theta_t(X, X)$ here.
- The equation is exact at every finite width and every time; what fails at finite width is that the matrix changes with $t$.
