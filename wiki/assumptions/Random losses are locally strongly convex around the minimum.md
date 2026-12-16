---
type: assumption
summary: The objective has a local minimum at the origin, each random loss is strongly convex in a ball around it, and the random gradients at the origin are uniformly bounded with the ball wide enough for confinement.
axis: objective
source: "[[feng2019uniform]]"
locator: "Assumption 1"
review: draft
---

Without loss of generality, the objective $\mathcal{L}$ has a local minimum at the origin, $\theta^\star=0$. Each random loss $F_\xi:\mathbb{R}^p\to\mathbb{R}$ is in $C^{3}(\mathbb{R}^{p})$. There are a local strong convexity constant $\mu_{\mathrm{loc}}>0$, a gradient bound $q>0$ and a radius $r_1>r_0:=16q/(3\mu_{\mathrm{loc}})$ such that, for every random draw $\xi$:

- the random loss $F_\xi$ is $\mu_{\mathrm{loc}}$-strongly convex on the ball $\lVert\theta\rVert<r_1$, in the sense that $F_\xi(\theta)-\frac{1}{2}\mu_{\mathrm{loc}}\lVert\theta\rVert^2$ is convex there; and
- the random gradients at the origin are uniformly bounded, $\sup_\xi\lVert\nabla_\theta F_\xi(0)\rVert\le q$.

```quote
Without loss of generality, assume $f$ has a local minimum at the origin $x_{*}=0$. Gradients of the random functions $\left\{f(\cdot;\xi)\in C^{3}(\mathbb{R}^{d})\mid\xi\in\Xi\right\}$ provide unbiased estimates for the gradient of $f$, i.e.,
$\mathbb{E}_{\xi}\left[\nabla f\left(x;\xi\right)\right]=\nabla f\left(x\right)$ for all
$x\in\mathbb{R}^{d}$. Moreover, we assume the following hold
for the random functions. There exists $R_{1}>0$ such that

- (1)

Each random function $f\left(\cdot;\xi\right)$ is
$\gamma$-strongly convex in $B(x_{*},R_{1})$, i.e., $f(\cdot;\xi)-\frac{1}{2}\gamma\|\cdot\|^{2}$ is convex for all $\xi\in\Xi$; [...] The random gradients at $x_{*}=0$ are uniformly
bounded:
[...] for some $b>0$ and more over
$$\displaystyle R_{1}>\frac{16b}{3\gamma}=:R_{0}.$$
```

> [!notation]
> - $\theta^\star$ — the local minimum, taken at the origin without loss of generality.
> - $\mu_{\mathrm{loc}}$ — the local strong convexity constant of each random loss.
> - $q$ — the uniform bound on the norm of the random gradients at the origin.
> - $r_1$ — the radius of the ball on which each random loss is strongly convex.
> - $r_0$ — the threshold radius $16q/(3\mu_{\mathrm{loc}})$ that $r_1$ must exceed.
> - $F_\xi(\theta)$ — the random loss at parameters $\theta$ for a draw $\xi$.
> - $C^3(\mathbb{R}^p)$ — the class of functions on $\mathbb{R}^p$ with three continuous derivatives, the source's $C^3(\mathbb{R}^d)$.
> - $\xi$ — the random argument of the random loss.

## Remarks

- The source writes the local strong convexity constant as `\gamma`, the radii as `R_1` and `R_0`, the random loss as `f(\cdot;\xi)` and the parameters as `x`; the wiki writes $\mu_{\mathrm{loc}}$, $r_1$, $r_0$, $F_\xi$ and $\theta$, so that `\gamma` is not shared with the Hölder exponent of [[nguyen2019first]].
- The source also assumes that the random gradients are unbiased estimates of the gradient of the objective, which the wiki records separately as [[The stochastic gradient is unbiased]].
