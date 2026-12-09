---
type: definition
kind: procedure
summary: The evolution of a function under the negative gradient of a loss measured with a kernel, which is gradient descent in the reproducing kernel Hilbert space of that kernel.
axis: algorithm
source: "[[jacot2018neural]]"
locator: "Section 3"
review: draft
---

Let $K$ be a positive-definite kernel and consider the total squared loss on $n$ training examples. **Kernel gradient descent** with learning rate $\eta$ is the evolution

$$\partial_t f_t(x) = -\eta \sum_{i=1}^{n} K(x, x_i)\,\bigl(f_t(x_i) - y_i\bigr).$$

On the training inputs it is the linear system $\partial_t f_t(X) = -\eta\, K(X, X)\,\bigl(f_t(X) - y\bigr)$, whose solution is

$$f_t(X) = y + \exp\bigl(-\eta t\, K(X, X)\bigr)\bigl(f_0(X) - y\bigr).$$

## Remarks

- The evolution is gradient descent on the objective in the [[Kernel methods|reproducing kernel Hilbert space]] of $K$: the kernel decides which directions of function space are cheap to move along.
- The source averages over the sample and writes `C` for the cost; this page uses the total loss, which differs by the factor $n$ in the learning rate.
- The solution is exact only while the kernel is fixed. It is the point of [[Neural tangent kernel]] that a wide network has a fixed kernel in the limit.
