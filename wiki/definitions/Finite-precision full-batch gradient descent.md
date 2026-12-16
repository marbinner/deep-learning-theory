---
type: definition
kind: procedure
summary: "Gradient descent that uses the same fixed sample of examples at every step, with each gradient clipped and rounded to a fixed precision."
axis: algorithm
source: "[[abbe2021power]]"
locator: "Section 2, Equations (1)-(3) and the full-batch paragraph"
review: draft
---

Let $f(x;\theta)$ be a differentiable model with $p$ parameters $\theta\in\mathbb{R}^p$, and let $\mathcal{D}$ be a distribution over examples $(x,y)$. A **finite-precision full-batch gradient descent** method with $T$ steps, gradient precision $\rho>0$, sample size $n$, and stepsize $\eta>0$ draws one sample $S=((x_1,y_1),\dots,(x_n,y_n))\sim\mathcal{D}^n$ and iterates, for $t=0,\dots,T-1$,

$$\theta_{t+1}=\theta_t-\eta\, g_t,$$

where the clipped empirical gradient is computed on the same sample $S$ at every step,

$$\overline{\nabla}\mathcal{L}_{S}(f_{\theta_t})=\frac{1}{n}\sum_{i=1}^{n}\bigl[\nabla_\theta\ell(f(x_i;\theta_t),y_i)\bigr]_{[-1,1]^p},$$

and $g_t\in\rho\mathbb{Z}^p$ is any vector with $\lVert g_t-\overline{\nabla}\mathcal{L}_{S}(f_{\theta_t})\rVert_\infty\le 3\rho/4$. The method outputs $f(\cdot;\theta_T)$.

```quote
We also consider learning with full-batch Gradient Descent, i.e. gradient descent on an empirical loss, where the entire training set of size $m$ is used in each iteration. A method $\mathcal{A}$ is a ${\mathsf{fbGD}}(T,\rho,m,p,r)$ if it operates similarly to a ${\mathsf{bSGD}}(T,\rho,b=m,p,r)$ method with the only difference being that the same batch of samples is used at each iteration, namely $S_{t}=S$ for all $t$, where $S\sim\mathcal{D}^{m}$.
```

> [!notation]
> - $\rho$ — the grid spacing of the rounded gradient: the gradient precision, with $\rho=2^{-b}$ for $b$ bits.
> - $T$ — the number of gradient steps.
> - $g_t$ — the rounded gradient estimate used at step $t$.
> - $\mathbb{Z}$ — the integers; $\rho\mathbb{Z}^p$ is the grid of rounded gradients.
> - $\mathsf{fbGD}$ — the class of such methods, with parameters $(T,\rho,n,p)$ and a bound on the random bits of the initialization.
> - $r$ — the number of random bits of the initialization in the source's notation.

## Remarks

- The source writes the sample size as `m`, the parameters as `w`, the stepsize as `\gamma`, the random-bit count as `r`, and the class as $\mathsf{fbGD}(T,\rho,m,p,r)$; this note writes $n$, $\theta$, $\eta$ and suppresses the random-bit count.
- The source compares this with [[Finite-precision mini-batch stochastic gradient descent|\mathsf{bSGD}]]: full-batch descent uses $n$ examples in total, while $T$ steps of mini-batch descent with batch size $B$ use $TB$ examples overall.
- This is the model of a training run that reuses one finite sample at every step. The source's Section 6 also mentions mini-batches drawn from a fixed training set as a hybrid, but states no theorem for it.
