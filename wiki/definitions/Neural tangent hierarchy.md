---
type: definition
kind: object
summary: "A sequence of kernels for gradient flow in which the change of each kernel is given by the next kernel summed against the training residuals."
source: "[[huang2020dynamics]]"
locator: "Section 2, Equations (2.1), (2.2) and (2.7) of the arXiv version"
uses: ["[[Neural tangent kernel (definition)]]", "[[Gradient flow (definition)]]", "[[Squared loss]]"]
review: draft
---

The **neural tangent hierarchy** describes [[Gradient flow (definition)|gradient flow]] on half the mean [[Squared loss|squared error]] by coupling the prediction to kernels of successively higher order. The kernel with two arguments is the finite-width [[Neural tangent kernel (definition)|neural tangent kernel]]. Its change depends on a kernel with three arguments, and so on.

For scalar predictions on training inputs, put $r_i=f_t(x_i)-y_i$ and $\Gamma_{2,t}=\hat\Theta_t$. The equations for the output and the kernel of order $k\geq2$ are

$$\frac{\mathrm{d}f_t(x_j)}{\mathrm{d}t}=-\frac1n\sum_{i=1}^n\Gamma_{2,t}(x_j,x_i)r_i,$$

$$\frac{\mathrm{d}}{\mathrm{d}t}\Gamma_{k,t}(z_1,\ldots,z_k)
=-\frac1n\sum_{i=1}^n\Gamma_{k+1,t}(z_1,\ldots,z_k,x_i)r_i.$$

The truncation at a given order starts all retained kernels at their actual initial values and keeps the highest one fixed while evolving the rest.

```quote
the continuous time gradient descent dynamic is given by an infinite hierarchy of ordinary differential equations, i.e., the NTH,
```

> [!notation]
> - $\Gamma_{k,t}$ — kernel of order $k$ at time $t$.
> - $z_j$ — training input in the $j$-th argument of a kernel.
> - $r_i$ — current prediction minus label on example $i$.

## Remarks

The first equation uses the kernel only through its action on the current residual vector. Equation (2.11) of [[huang2020dynamics]] describes the corresponding truncation with a new input in the first argument.
