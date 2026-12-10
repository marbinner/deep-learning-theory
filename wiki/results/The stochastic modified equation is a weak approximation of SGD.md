---
type: result
summary: The order-one and order-two stochastic modified equations approximate the distributions of the SGD iterates to the same order in the learning rate, over a fixed time interval.
rigor: proved
kind: theorem
provenance: published
source: "[[li2017stochastic]]"
locator: "Theorem 1"
assumes: ["[[Lipschitz gradient of the training objective]]", "[[Small constant learning rate]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [data, target, architecture, initialization, regime]
about: ["[[Stochastic differential equation approximations of SGD]]"]
review: draft
---

Let the objective be $\mathcal{L}(\theta)=\frac{1}{n}\sum_{i=1}^{n}\ell_i(\theta)$, with $\ell_i$ the loss on training example $i$, and let $\mathcal{L}$ and each $\ell_i$ satisfy the [[Lipschitz gradient of the training objective|Lipschitz gradient]] condition. The source states three further conditions: $\mathcal{L}$, the $\ell_i$ and their partial derivatives up to order seven are of polynomial growth; $\nabla_\theta\mathcal{L}$ and the $\nabla_\theta\ell_i$ grow at most linearly; and the test function $h$ of the [[order of weak approximation]] and its partial derivatives up to order six are of polynomial growth.

Under [[Small constant learning rate|a small constant learning rate]] and [[Stochastic gradient descent (definition)|stochastic gradient descent]], for every fixed terminal time $T>0$ and for both $\alpha=1$ and $\alpha=2$, the [[stochastic modified equation]] of order $\alpha$ is an order-$\alpha$ [[order of weak approximation|weak approximation]] of the iterates: for every $h$ in $G$ there is a constant $c$, independent of $\eta$ but allowed to depend on $h$, such that for every $k=0,1,\dots,\lfloor T/\eta\rfloor$,

$$\bigl|\mathbb{E}\,h(\tilde\theta_{k\eta})-\mathbb{E}\,h(\theta_k)\bigr|\le c\eta^{\alpha}.$$

In particular, the first-order equation, with drift $-\nabla_\theta\mathcal{L}$ and noise coefficient $(\eta C)^{1/2}$, is a first-order weak approximation, and the second-order equation, with drift $-\nabla_\theta\bigl(\mathcal{L}+\frac{\eta}{4}\lVert\nabla_\theta\mathcal{L}\rVert^2\bigr)$, is a second-order one.

```quote
Let $\alpha\in\{1,2\}$, $0<\eta<1$, $T>0$ and set $N=\lfloor T/\eta\rfloor$. Let $x_{k}\in\mathbb{R^{d}}$, $0\leq k\leq N$ denote a sequence of SGD iterations defined by (2). Define $X_{t}\in\mathbb{R}^{d}$ as the stochastic process satisfying the SDE [...] Then, there exists a constant $C>0$ independent of $\eta$ such that for all $k=0,1,\dots,N$, we have [...] That is, the equation (56) is an order $\alpha$ weak approximation of the SGD iterations.
```

## Proof

The source proves the theorem in Appendix C. It checks the one-step moment conditions of Milstein's theorem for weak convergence of discretizations, showing that the moments of one step of the equation and of one SGD step agree up to order $\eta^{\alpha+1}$, and Milstein's theorem turns the local agreement into the global error of order $\eta^\alpha$.

## Remarks

- The source writes the iterates as `x_k`, the continuous-time process as `X_t`, the objective as `f`, its per-example terms as `f_i` and the gradient noise covariance as `$\Sigma$`; they are $\theta_k$, $\tilde\theta_t$, $\mathcal{L}$, $\ell_i$ and $C$ here.
- The constant $c$ may depend on the terminal time, on the objective and on the dimension; it does not depend on the learning rate.
- The result is about the distributions over a fixed time interval. It says nothing about convergence to a minimum, about the loss at the end of training, or about times that grow as the learning rate falls.
