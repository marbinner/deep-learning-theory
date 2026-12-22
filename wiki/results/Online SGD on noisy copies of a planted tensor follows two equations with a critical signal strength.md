---
type: result
summary: "At a learning rate of order 1/d the overlap and the orthogonal norm of SGD on fresh noisy copies of a rank-one tensor follow two equations, and the point of zero overlap is unstable only for matrices with enough signal."
rigor: proved
kind: proposition
provenance: published
source: "[[benarous2022highdimensional]]"
locator: "Propositions 3.1 and 3.3; Remark 4"
assumes: ["[[A fresh noisy copy of the planted tensor at every step]]", "[[One-pass SGD]]", "[[Learning rate of order one over the input dimension]]", "[[A number of online steps of order one over the learning rate]]", "[[Squared loss]]"]
proof-uses: ["[[Closed summary statistics of online SGD converge to a stochastic differential equation]]"]
models: ["[[Tensor PCA]]"]
about: ["[[Effective dynamics of summary statistics]]", "[[Computational cost of weak recovery]]"]
quantity: ["[[Order parameter]]"]
review: draft
---

Minimize $\lVert M_t - \theta^{\otimes k} \rVert^2$ by one step of SGD on each copy $M_t$, with $\eta = c_\eta/d$ and $c_\eta > 0$. Let $s = \theta^\top v^\star$ be the overlap with the planted vector and let $r = \lVert \theta \rVert^2 - s^2$ be the squared norm of the rest. If $(s, r)$ converges in law at the start, then on bounded intervals of the time $t = \eta \times$ steps it converges in law to the solution of

$$\frac{\mathrm{d}s}{\mathrm{d}t} = 2k s\bigl(\beta s^{k-2} - (s^2+r)^{k-1}\bigr), \qquad \frac{\mathrm{d}r}{\mathrm{d}t} = -4k\,(s^2+r)^{k-1}(r - c_\eta) .$$

Let $c_\eta = 1$. The equations then have these isolated fixed points $(s, r)$.

- $(0,0)$ is unstable.
- $(0,1)$ has zero overlap. For $k = 2$ it is stable if $\beta < 1$ and unstable if $\beta > 1$. For $k \ge 3$ it is stable for every finite $\beta$.
- For $k = 2$ and $\beta > 1$ there are two stable points $(\pm\sqrt{\beta-1}, 1)$. For $k \ge 3$ there is a critical value of $\beta$ above which there is a stable point $(s_1, 1)$ and an unstable point $(s_2, 1)$ with $0 < s_2 < s_1$. For even $k$ the points $(-s_1, 1)$ and $(-s_2, 1)$ are of the same kinds.

```quote
An unstable fixed point at $(0,0)$ and a fixed point at $(0,1)$; if $k=2$, $(0,1)$ is stable if $\lambda<\lambda_{c}(2)$ and unstable if $\lambda>\lambda_{c}(2)$; if $k>2$ $(0,1)$ is always stable.
[...]
If $\lambda>\lambda_{c}(k)$: when $k=2$, two stable fixed points at $(\pm m_{\star}(2),1)$. When $k\geq 3$, two unstable fixed points at $(\pm m_{\dagger}(k),1)$ and two stable fixed points at $(\pm m_{\star}(k),1)$.
```

> [!notation]
> - $s$ — the overlap of the weights with the planted vector.
> - $r$ — the squared norm of the part of the weights that is orthogonal to the planted vector.
> - $s_1$ — the overlap at the stable informative fixed points for $k \ge 3$.
> - $s_2$ — the overlap at the unstable fixed points for $k \ge 3$.

## Proof

Sections 7.1 and 7.2 of the source. The population loss is a function of $s$ and $r$. The term $4k(s^2+r)^{k-1}c_\eta$ is the effect of the noise in $d$ coordinates on the squared norm. The diffusion vanishes in the limit.

## Remarks

- **Warm starts can fail.** For $k \ge 3$ a start with an overlap below $s_2$ loses it, even though the signal is strong enough for the informative points to exist. The value $s_2$ goes to zero with $c_\eta$, so this barrier comes from the size of the learning rate and vanishes for smaller orders of the learning rate (Remark 4).
- **Random starts.** A random start has an overlap of order $1/\sqrt d$, which is zero in this limit. The equations then stay at $s = 0$ for every $T$. What happens on the smaller scale is in [[From a random start the overlap with a planted matrix follows a linear diffusion that turns unstable at a critical signal]].
- **The sign for odd orders.** The source writes the pairs $\pm s_1$ and $\pm s_2$ for every $k \ge 3$. At a fixed point with $s \ne 0$ the equations give $\beta s^{k-2} = (s^2 + 1)^{k-1}$. For odd $k$ this has positive solutions only, so this note gives the points with a minus sign for even $k$ only.
- For $c_\eta \ne 1$ and $k = 2$ the squared overlap at the stable points is $\beta - c_\eta$ if this is positive, by setting both right-hand sides to zero. [[Adam keeps the direction of a planted matrix at learning rates where SGD and momentum lose it]] compares this with other algorithms.
- The source writes the overlap as `m`, the orthogonal part as `r_⊥^2`, the signal-to-noise ratio as `λ`, the learning rate as `δ_n = c_δ/n` and the dimension as `n`.
