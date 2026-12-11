---
type: assumption
summary: Training runs AdaGrad, a diagonal preconditioning method that scales each coordinate's step by the inverse square root of the accumulated squared gradients.
axis: algorithm
source: "[[gunasekar2018characterizing]]"
locator: "Section 3.3"
review: draft
---

Training runs **[[AdaGrad (definition)|AdaGrad]]** with a fixed learning rate $\eta$: the update scales each coordinate by the inverse square root of the sum of the squared gradients seen so far,

$$w_{t+1} = w_t - \eta \, G_t^{-1/2} \, \nabla \mathcal{L}(w_t), \qquad G_t[i, i] = \sum_{s=0}^{t} \bigl(\nabla \mathcal{L}(w_s)[i]\bigr)^2 ,$$

where $G_t$ is a diagonal matrix and the square root and the division act on each coordinate. AdaGrad is a preconditioned gradient descent whose preconditioner adapts across iterations, and its preconditioner only grows.

```quote
AdaGrad updates described above correspond to a pre-conditioned gradient descent, where the pre-conditioning matrix $\mathbf{G}_{(t)}$ adapts across iterations. [...] Unfortunately, the following theorem shows that, the components of $\mathbf{G}_{(t)}$ matrix are bounded, and hence even for strict monotone losses, the initial conditions ${{w_{(0)}}},\mathbf{G}_{\left(0\right)}$ and step-size $\eta$ will have a non-vanishing contribution to the asymptotic behavior of $\mathbf{G}_{(t)}$ and hence to the limit direction [...]
```

> [!notation]
> - $G_t$ — the diagonal preconditioning matrix of AdaGrad at step $t$.
> - $s$ — an index over the steps whose gradients have been accumulated into $G_t$.

## Remarks

- The preconditioner $G_t$ is a sum of squares, so it only grows; whether it diverges or stays bounded decides whether the limit direction is robust to the initialization.
- [[gunasekar2018characterizing]] show that for the exponential loss on linearly separable data, with a fixed and bounded step size and the theorem's initialization conditions, the components of $G_t$ stay bounded (Theorem 7); the paper argues from this boundedness that the limit direction depends on the initialization, the initial preconditioner and the step size (Section 3.3).
- Adam is the variant that keeps an exponentially weighted moving average of the gradient and of its square instead of the full sum; its bias is studied in [[Adam on separable data does not converge to the maximum-margin direction]].