---
type: result
summary: Trained by gradient flow on the squared loss, a linearized network's outputs follow a linear equation whose solution is an explicit function of the tangent kernel at initialization and the initial outputs.
rigor: proved
kind: proposition
provenance: published
source: "[[lee2019wide]]"
locator: "Section 2.2, Equations (7) to (11)"
assumes: ["[[Linearized network (definition)]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
independent-of: [data, target, regime]
about: ["[[Linearized networks]]", "[[Predicting the learned function from early training]]"]
review: draft
---

Let $q_t$ be the output of the [[Linearized network (definition)|linearized network]] at the initialization $\theta_0$ of a network $f$, let $X$ be the $n$ training inputs and $y$ the labels, and write $q_t(X) = (q_t(x_i))_{i \in [n]}$. Let $\hat\Theta_0$ be the [[Neural tangent kernel (definition)|neural tangent kernel]] at initialization, with $\hat\Theta_0(X, X)$ its $n \times n$ matrix on the training inputs, and suppose that $\hat\Theta_0(X, X)$ is invertible. Train the linearized network by [[Gradient flow (definition)|gradient flow]] on the [[Squared loss]],

$$\mathcal{L}(q) = \frac{1}{2}\sum_{i=1}^{n}\bigl(q(x_i) - y_i\bigr)^2 ,$$

so that the parameter displacement follows $\mathrm{d}\theta_t / \mathrm{d}t = -\nabla_\theta \mathcal{L}(q_t)$. Then the outputs on the training inputs solve the linear equation

$$\frac{\mathrm{d}}{\mathrm{d}t} q_t(X) = -\hat\Theta_0(X, X)\,\bigl(q_t(X) - y\bigr),$$

and for every $t \ge 0$ they are

$$q_t(X) = \bigl(I - \exp(-t\,\hat\Theta_0(X, X))\bigr)\,y + \exp(-t\,\hat\Theta_0(X, X))\,q_0(X).$$

At any input $x$, the output is

$$q_t(x) = q_0(x) + \hat\Theta_0(x, X)\,\hat\Theta_0(X, X)^{-1}\bigl(I - \exp(-t\,\hat\Theta_0(X, X))\bigr)\bigl(y - q_0(X)\bigr).$$

The training dynamics are therefore determined by two quantities computed before training starts, the tangent kernel at initialization and the outputs at initialization.

```quote
In the case of an MSE loss, i.e., $\ell(\hat{y},y)=\frac{1}{2}\|\hat{y}-y\|_{2}^{2}$, the ODEs have closed form solutions [...] Therefore, we can obtain the time evolution of the linearized neural network without running gradient descent.
```

## Proof

In the source, Section 2.2: the parameter displacement is Equation (8) and the outputs on the training inputs are Equation (9), with Equations (10) and (11) for an arbitrary input. The equation for the linearized outputs is linear because the gradient of the linearized network with respect to the parameters is constant, and its solution is the matrix exponential above.

## Remarks

- The source writes the learning rate `\eta` in the flow; this wiki's [[Gradient flow (definition)|gradient flow]] has no learning rate, and this note takes it to be one, so time is measured in units of the learning rate. A flow with learning rate $\eta$ is the flow above at time $\eta t$.
- The source writes the total over the training set of the per-example loss $\frac{1}{2}\lVert\hat y - y\rVert^2$, and this note writes the same total. The factor in front of the objective only rescales the learning rate.
- The source states the solution for a fully connected network of Section 2.1, but the derivation uses only that the gradient of the linearized network is its gradient at initialization, so the form holds for any differentiable network. The statement names no architecture for that reason.
- As a consequence of Equation (9) of the source, when $\hat\Theta_0(X, X)$ is invertible the exponential tends to zero as $t \to \infty$, because the tangent kernel is positive semi-definite by construction and an invertible one is positive definite; the outputs on the training inputs then tend to the labels and the output at $x$ tends to $q_0(x) + \hat\Theta_0(x, X)\hat\Theta_0(X, X)^{-1}(y - q_0(X))$. The source states an infinite-time limit only for the distribution in the infinite-width limit (Section 2.3, Equation (16)), not for the finite-width linearized network; the limit above is read off Equations (9), (10) and (11) of the source — the training-input outputs and the two terms at an arbitrary input — which are the closed form in the statement.
- The statement is about the linearized network, not about the network it comes from: it says how the linearization trains, and says nothing by itself about how close the network stays to it.
- On [[Predicting the learned function from early training]]: For the linearized network under gradient flow on the squared loss, the closed form makes the output at any input at every time $t$, including at convergence, an explicit function of the tangent kernel $\hat\Theta_0$ at initialization and the initial outputs $q_0$: within this setting the learned function is determined by quantities computed before training starts. That this is the setting in which the open problem's question is exactly answerable from the initial kernel and outputs is this wiki's reading; the source states no such question.