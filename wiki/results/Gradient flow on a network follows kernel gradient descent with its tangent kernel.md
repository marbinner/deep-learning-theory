---
type: result
summary: Under gradient flow on the squared loss, the outputs of any network on the training inputs evolve by a linear equation whose matrix is the network's tangent kernel at the current parameters.
rigor: proved
kind: lemma
provenance: published
source: "[[arora2019exact]]"
locator: "Lemma 3.1"
assumes: ["[[Squared loss]]", "[[Gradient flow (definition)]]"]
uses: ["[[Neural tangent kernel (definition)]]"]
frameworks: ["[[Neural tangent kernel]]"]
about: ["[[Predicting the learned function from early training]]"]
review: draft
---

Let a network with a single output compute $f(\theta, x)$ with parameters $\theta \in \mathbb{R}^p$ — the source states the lemma for a single output and says the generalization to multiple outputs is straightforward (Section 3) — and train it by gradient flow on the total squared loss,

$$\ell(\theta) = \frac{1}{2}\sum_{i=1}^{n}\bigl(f(\theta, x_i) - y_i\bigr)^2, \qquad \frac{\mathrm{d}\theta_t}{\mathrm{d}t} = -\nabla_\theta \ell(\theta_t).$$

Write $f(\theta_t, X) = \left(f(\theta_t, x_i)\right)_{i \in [n]} \in \mathbb{R}^n$ for the outputs on the training inputs and $y = (y_i)_{i \in [n]}$. Then

$$\frac{\mathrm{d}}{\mathrm{d}t} f(\theta_t, X) = -\hat\Theta_t(X, X)\,\bigl(f(\theta_t, X) - y\bigr),$$

where $\hat\Theta_t(X, X)$ is the [[Neural tangent kernel (definition)|neural tangent kernel]] at time $t$, evaluated on the training inputs.

```quote
Lemma 3.1. Consider minimizing the squared loss $\ell(\bm{\theta})$ by gradient descent with infinitesimally small learning rate: $\frac{\mathrm{d}\bm{\theta}(t)}{\mathrm{d}t}=-\nabla\ell(\bm{\theta}(t))$. Let $\bm{u}(t)=\left(f(\bm{\theta}(t),\bm{x}_{i})\right)_{i\in[n]}\in\mathbb{R}^{n}$ be the network outputs on all $\bm{x}_{i}$’s at time $t$, and $\bm{y}=(y_{i})_{i\in[n]}$ be the desired outputs. Then $\bm{u}(t)$ follows the following evolution, where $\bm{H}(t)$ is an $n\times n$ positive semidefinite matrix whose $(i,j)$-th entry is $\left\langle\frac{\partial f(\bm{\theta}(t),\bm{x}_{i})}{\partial\bm{\theta}},\frac{\partial f(\bm{\theta}(t),\bm{x}_{j})}{\partial\bm{\theta}}\right\rangle$:

$$\frac{\mathrm{d}\bm{u}(t)}{\mathrm{d}t}=-\bm{H}(t)\cdot(\bm{u}(t)-\bm{y}).$$ (3)
```

## Proof

In the source, Appendix C: differentiate the outputs with respect to $t$ and apply the chain rule. The learning rate is one; with learning rate $\eta$ the right-hand side is multiplied by $\eta$.

## Remarks

- The source writes `H(t)` for the kernel matrix. This wiki's $H$ is the Hessian of the training objective, so the matrix is written $\hat\Theta_t(X, X)$ here.
- The equation is exact at every finite width and every time; what fails at finite width is that the matrix changes with $t$.
- On [[Predicting the learned function from early training]]: The equation holds for every single-output network and every finite width under the gradient flow of the problem's setting, and its matrix is the tangent kernel at the current parameters: the trajectory of the training outputs is a functional of the kernel along the path. The source itself draws the connection: if the kernel stayed equal to one fixed kernel for all $t$, the equation would become the linear one with that kernel, identical to kernel regression under gradient flow (Section 3, after Lemma 3.1); [[lee2019wide]] solves the linearized equation in closed form. [[The neural tangent kernel stays constant during training in the infinite-width limit]] is the infinite-width limit in which the kernel does not change along the run — it does not freeze the kernel at its initialization at finite width. That the kernel along the path is what the open problem's derivative measurements track is this wiki's reading; the source states no such question.
