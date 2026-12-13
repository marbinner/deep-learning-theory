---
type: definition
kind: procedure
summary: The evolution of a function under the negative kernel gradient of a functional cost, in the function space of the source.
axis: algorithm
source: "[[jacot2018neural]]"
locator: "Section 3"
review: draft
---

Let $K$ be a kernel and consider the total squared loss on $n$ training examples. **Kernel gradient descent** with learning rate $\eta$ is the evolution

$$\partial_t f_t(x) = -\eta \sum_{i=1}^{n} K(x, x_i)\,\bigl(f_t(x_i) - y_i\bigr).$$

On the training inputs it is the linear system $\partial_t f_t(X) = -\eta\, K(X, X)\,\bigl(f_t(X) - y\bigr)$, whose solution is

$$f_t(X) = y + \exp\bigl(-\eta t\, K(X, X)\bigr)\bigl(f_0(X) - y\bigr).$$

```quote
The kernel gradient $\nabla_{K}C|_{f_{0}}\in\mathcal{F}$ is defined as $\Phi_{K}\left(\partial_{f}^{in}C|_{f_{0}}\right)$. In contrast to $\partial_{f}^{in}C$ which is only defined on the dataset, the kernel gradient generalizes to values $x$ outside the dataset thanks to the kernel $K$: [...] A time-dependent function $f(t)$ follows the kernel gradient descent with respect to $K$ if it satisfies the differential equation $$\partial_{t}f(t)=-\nabla_{K}C|_{f(t)}.$$
```

## Remarks

- The source defines the descent for a functional cost of any kind, "such as a regression or cross-entropy cost", and asks positive definiteness of the kernel only for convergence: convergence to a critical point of the cost is guaranteed if the kernel is positive definite with respect to the norm of the input distribution, and then, if the cost is convex and bounded from below, the function converges to a global minimum (lines 105 and 129-131).
- The source averages over the sample, writes `C` for the cost, `N` for the number of training points, and `d|_{f_0}` for the function that represents the derivative of the cost; this page uses the total loss, which differs by the factor $n$ in the learning rate. In the source the kernel gradient at a point $x$ is the average over the training points of $K(x,x_{j})$ times $d|_{f_{0}}(x_{j})$; for the squared loss $d|_{f_0}(x_i)$ is $f_0(x_i) - y_i$ on the training points.
- In the language of kernel methods this evolution is gradient descent in the [[Kernel methods|reproducing kernel Hilbert space]] of $K$; the source does not say this — it works in the function space $\mathcal{F}$ of the paper, on which the cost is convex.
- The solution is exact only while the kernel is fixed. It is the point of [[Neural tangent kernel]] that a wide network has a fixed kernel in the limit.
