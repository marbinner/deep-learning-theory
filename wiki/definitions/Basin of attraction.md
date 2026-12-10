---
type: definition
kind: object
summary: The set of initial states of a dynamical system whose trajectories converge to a fixed point or to another attractor.
source: "[[lee2016gradient]]"
locator: "Section 2, Definition 2.3"
review: draft
---

The **basin of attraction** of a fixed point of a dynamical system is the set of initial states from which the trajectory of the system converges to that fixed point. For one step of [[Gradient descent (definition)|gradient descent]] on a training objective $\mathcal{L}$, the map of one step is $F(\theta) = \theta - \eta \nabla_\theta \mathcal{L}(\theta)$ with the learning rate $\eta$, and the basin of attraction of a [[Critical point|critical point]] $\theta^\star$ is

$$\mathcal{W}(\theta^\star) = \bigl\{\theta_0 : \lim_{t} F^{t}(\theta_0) = \theta^\star \bigr\} ,$$

the set of initializations from which the iterates converge to it. The source calls this set the **global stable set** of the critical point; a point converges to the critical point if and only if some iterate of it lies in the local stable set, so the global stable set is the union of the preimages of the local stable set under the map.

> [!notation]
> - $\mathcal{W}(\theta^\star)$ — the basin of attraction of the critical point $\theta^\star$: the initializations from which the iterates converge to it. The source writes it `W^{s}(x^{*})`.
> - $F$ — the map of one step of gradient descent: $F(\theta) = \theta - \eta \nabla_\theta \mathcal{L}(\theta)$.

```quote
The global stable set $W^{s}(x^{*})$ of a critical point $x^{*}$ is the set of initial conditions of gradient descent that converge to $x^{*}$:

$\displaystyle W^{s}(x^{*})=\{x:\lim_{k}g^{k}(x)=x^{*}\}.$
```

## Remarks

- The basin can be small: for the non-convex quadratic of the source's Section 3 the basin of the saddle at the origin is the span of the eigenvectors of the positive eigenvalues, a proper subspace, and for the function $\tfrac12 x^2 + \tfrac14 y^4 - \tfrac12 y^2$ it is the $x$-axis. In both examples the basin has measure zero, which is why an initialization drawn from an absolutely continuous distribution misses the saddle with probability one.
- [[Gradient descent converges to a local minimizer almost surely]] says that at a strict saddle the basin has measure zero under a small constant step size, and [[Gradient descent from almost every initialization avoids strict saddles without assuming isolated critical points]] says the same under a bound on the Hessian, without isolated critical points.
- The word is also used for the basin of an attractor that is not a fixed point, a limit cycle or a chaotic attractor; the dynamics of a network can settle to one of those instead of to a fixed point ([[kadmon2015transition]], Section III.3).
- The source writes the critical point `x^{*}`, the initial condition `x` and the map `g`; this wiki writes them $\theta^\star$, $\theta_0$ and $F$.