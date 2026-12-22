---
type: result
summary: "Started with weight vectors of unit length, a two-layer network learns a sum over orthogonal directions in three stages at separate times: the mean, the quadratic part that gives their span, and then all higher degrees."
rigor: proved
kind: theorem
provenance: published
source: "[[zhou2026learning]]"
locator: "Theorem 3.1, Section 3"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Target that sums the activation of the network over orthonormal directions]]", "[[Two-homogeneous network with an even activation of nonzero even Hermite coefficients]]", "[[Gaussian weight vectors of about unit length]]", "[[Squared loss]]", "[[Gradient flow with weight decay and one short stretch of faster steps for the large units]]", "[[Polylogarithmically many target directions with width and sample above the cube of the dimension]]"]
uses: ["[[Population risk]]"]
about: ["[[Multi-index models]]", "[[Saddle-to-saddle dynamics]]"]
models: ["[[Two-layer network]]", "[[Multi-index models]]"]
review: draft
---

Train a [[Two-homogeneous network with an even activation of nonzero even Hermite coefficients|two-layer network with an even activation]] on $n$ [[Isotropic Gaussian covariates|isotropic Gaussian inputs]] with [[Target that sums the activation of the network over orthonormal directions|labels]] $f^\star(x) = \sum_{k=1}^{r} \varphi(v_k^\top x)$ for orthonormal directions. The weights start as [[Gaussian weight vectors of about unit length|Gaussian vectors of length about one]] and follow [[Gradient flow with weight decay and one short stretch of faster steps for the large units|gradient flow with weight decay, sped up in one short interval]]. The numbers $r$, $m$ and $n$ are in the range of [[Polylogarithmically many target directions with width and sample above the cube of the dimension]].

Let $R$ be half the expected squared error on a new input, and let $E_{\ge k}$ be half the expected square of the part of $f^\star$ of Hermite degree at least $k$. Then with probability at least $1 - 1/r$ there are three times, with a small constant $\kappa > 0$:

- $\tau_0$, of order $1/r$ up to logarithms. During a vanishing first fraction of it the error stays above $(1 - \kappa) E_{\ge 0}$, and at $\tau_0$ it is at most $(1 + \kappa) E_{\ge 2}$ plus a fraction $\kappa$ of the energy of the mean.
- $\tau_2$, of order one up to logarithms. From $\tau_0$ until a time $(1 - o(1)) \tau_2$ the error stays above $(1 - \kappa) E_{\ge 2}$, and at $\tau_2$ it is at most $(1 + \kappa) E_{\ge 4}$ plus a fraction $\kappa$ of the lower parts.
- $\tau_4$, of order $r$ up to logarithms. From $\tau_2$ until a time $(1 - o(1)) \tau_4$ the error stays above $(1 - \kappa) E_{\ge 4}$, and at $\tau_4$ it is at most $\varepsilon$.

This holds for every target error $\varepsilon > \mathrm{e}^{-\log^2 r}$. When the activation is the absolute value, every $\varepsilon > 0$ is reached by a time of order $r / \varepsilon$, with a sample that also grows as $1/\varepsilon^2$. The time is that of gradient flow, scaled by the width so that each unit moves at a speed of order one. The theorem covers the whole of training up to the error $\varepsilon$.

```quote
Under Assumption 1, consider the dynamics given in (3) to learn target $f_{*}$ with $\log^{2}d<r/\log^{2}r<r\log^{2}r<\log^{3}d$. Then for any given target error ${\varepsilon}>e^{-\log^{2}r}$, there exists proper choice of weight decay $\lambda_{t}$ and stepsize $\gamma_{t}$, width $d^{3}\leq m\leq\mathrm{poly}(d)$ and sample size $n=\Theta\!\left(d^{3+c}\right)$ for any fixed small constant $c$, such that with probability $1-1/r$ we have test loss [...] Moreover, the loss decreases sequentially according to the Hermite expansion of the target:
```

> [!notation]
> - $E_{\ge k}$ — half the expected square of the part of the target of Hermite degree at least $k$.
> - $\tau_0$, $\tau_2$, $\tau_4$ — the ends of the three stages.
> - $\kappa$ — a small positive constant.
> - $\varepsilon$ — the error that training reaches.

## Proof

In the source, Sections 4 to 6 and the appendices. A network with the symmetries of the target is followed first. In it the sum of the squared weights is fixed by the mean, and the mass moves to the span of the directions and then to the units nearest to one direction. The trained network of finite width is then shown to stay close to it.

## Remarks

- The first stage fits the mean, the second finds the span of the directions, and the third finds each of them. The quadratic part cannot tell directions in one span apart.
- The degrees from four on are learned in one stage in the theorem. It is not a staircase with one step for each degree.
- The stages here do not come from a small initialization, unlike those of [[Saddle-to-saddle dynamics in a diagonal linear network]]. The output of the network is of the order of one from the start, and the units act on each other through it.
- Whether plain gradient flow does the same is open. The source sees the stages in a run of gradient descent without the change of the steps.
- The source writes the number of directions as `r`, the three times as `\tau_0`, `\tau_2`, `\tau_4` and the constant as `\eta`.
