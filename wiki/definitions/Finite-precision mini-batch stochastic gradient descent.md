---
type: definition
kind: procedure
summary: "Gradient descent on a differentiable model that draws a fresh mini-batch at every step and updates with a clipped, rounded gradient."
axis: algorithm
source: "[[abbe2021power]]"
locator: "Section 2, Equations (1)-(3)"
review: draft
---

Let $f(x;\theta)$ be a differentiable model with $p$ parameters $\theta\in\mathbb{R}^p$, and let $\mathcal{D}$ be a distribution over examples $(x,y)$. A **finite-precision mini-batch stochastic gradient descent** method with $T$ steps, gradient precision $\rho>0$, batch size $B$, and stepsize $\eta>0$ starts from an initialization distribution over $\mathbb{R}^p$ and iterates, for $t=0,\dots,T-1$,

$$\theta_{t+1}=\theta_t-\eta\, g_t,$$

where $S_t=((x_{t,1},y_{t,1}),\dots,(x_{t,B},y_{t,B}))\sim\mathcal{D}^B$ is a fresh batch drawn independently at each step, the clipped empirical gradient is

$$\overline{\nabla}\mathcal{L}_{S_t}(f_{\theta_t})=\frac{1}{B}\sum_{i=1}^{B}\bigl[\nabla_\theta\ell(f(x_{t,i};\theta_t),y_{t,i})\bigr]_{[-1,1]^p},$$

and $g_t\in\rho\mathbb{Z}^p$ is any vector with $\lVert g_t-\overline{\nabla}\mathcal{L}_{S_t}(f_{\theta_t})\rVert_\infty\le 3\rho/4$, where $[\cdot]_{[-1,1]^p}$ denotes entry-wise clipping to $[-1,1]^p$. The method outputs $f(\cdot;\theta_T)$.

```quote
where the mini-batches $S_{t}=\left((x_{t,1},y_{t,1}),\ldots,(x_{t,b},y_{t,b})\right)\sim\mathcal{D}^{b}$ containing $b$ samples each are sampled independently at each iteration,
and $[\alpha]_{1}$ denotes entry-wise clipping of $\alpha$ to $[-1,1]$. We say that $u\in[-1,1]^{p}$ is a $\rho$-approximate rounding of $v\in[-1,1]^{p}$ if $u\in\rho\cdot\mathbb{Z}^{p}$ (namely, each entry of $u$ is an integral multiple of $\rho$), and $\left\lVert u-v\right\rVert_{\infty}\leq 3\rho/4$.
```

> [!notation]
> - $\rho$ — the grid spacing of the rounded gradient: the gradient precision, with $\rho=2^{-b}$ for $b$ bits.
> - $T$ — the number of gradient steps.
> - $g_t$ — the rounded gradient estimate used at step $t$.
> - $\mathbb{Z}$ — the integers; $\rho\mathbb{Z}^p$ is the grid of rounded gradients.
> - $\mathsf{bSGD}$ — the class of such methods, with parameters $(T,\rho,B,p)$ and a bound on the random bits of the initialization.

## Remarks

- The source writes the batch size as `b`, the model parameters as `w` and the stepsize as `\gamma`; this note writes $B$, $\theta$ and $\eta$, the wiki's symbols. Its `\rho` is kept as $\rho$, because the precision is not a learning rate.
- A $\rho$-approximate rounding on the grid $\rho\mathbb{Z}^p$ is the source's model of a gradient stored with $b=-\log_2\rho$ bits of precision (Section 2, "Precision, Rounding and Clipping"). The source clips to $[-1,1]^p$ so that a large gradient cannot buy precision; in its simulation constructions the loss gradient satisfies the clip automatically.
- The error of a method is the worst-case risk over all gradient estimates $g_t$ that satisfy the rounding condition, averaged over the initialization and the batches. The source calls this class $\mathsf{bSGD}(T,\rho,B,p)$; its randomized version uses some finite number of random bits for the initialization.
