---
type: assumption
summary: The spherical-harmonic coefficients of the target below a level are deterministic and bounded, and those at and above the level are independent zero-mean random variables with prescribed variances.
axis: target
source: "[[hu2024asymptotics]]"
locator: "Assumption 2"
assumes: ["[[Inputs uniform on the sphere]]"]
review: draft
---

Let $s$ be an integer level and let $\{f^\star_d\}_{d \ge 1}$ be a sequence of targets in $L^2$ on the sphere of radius $\sqrt{d}$ ([[Inputs uniform on the sphere]]). Expand $f^\star_d$ in an orthonormal basis of spherical harmonics, with $N_k$ harmonics of degree $k$. The coefficients of degree below $s$ are deterministic, with

$$\lVert \Pi_{<s} f^\star_d \rVert_{L_2} \le C_0,$$

and the coefficients at every degree $k \ge s$ are independent zero-mean random variables with variance $F_k^2/N_k$ and fourth moment at most $C_0 F_k^4/N_k^2$, where $F_k$ are constants with

$$\mathbb{E}\lVert \Pi_{>s} f^\star_d \rVert_{L_2}^2 = \sum_{k \ge s+1} F_k^2 = F_{>s}^2 .$$

In particular, at degree $s$ the coefficients have total expected squared norm $F_s^2$, since their number is $N_s$ and each has variance $F_s^2/N_s$.

> [!notation]
> - $s$ — the level: the integer at which the deterministic low-degree part of the target ends and the Hermite expansion of the activation is cut.
> - $N_k$ — the number of spherical harmonics of degree $k$ in dimension $d$.
> - $F_k$ — the constant fixing the variance $F_k^2/N_k$ of each degree-$k$ coefficient; $F_{>s}$ is the constant with square $F_{>s}^2 = \sum_{k \ge s+1} F_k^2$.
> - $\Pi_{<s}$ — the orthogonal projection onto spherical harmonics of degree below $s$; $\Pi_{>k}$ is the projection onto spherical harmonics of degree above $k$.
> - $C_0$ — a positive constant independent of the dimension.

```quote
Consider a sequence of target functions $\{f_{*,d}\in L^{2}(\mathbb{S}^{d-1}(\sqrt{d}))\}_{d\geq 1}$. We assume that there exist constants $C,F_{\ell},F_{>\ell}$, such that for each $d\geq 1$, and writing the decomposition of $f_{*,d}$ in the orthonormal basis of spherical harmonics

$$f_{*,d}({\bm{x}})=\sum_{k=0}^{\ell-1}\sum_{s\in[N_{k}]}\beta^{*}_{d,ks}Y_{ks}({\bm{x}})+\sum_{k\geq\ell}\sum_{s\in[N_{k}]}\tilde{\beta}_{d,ks}Y_{ks}({\bm{x}})\,,$$

the following hold.

- (a)

The vector ${\bm{\beta}}^{*}_{d}=(\beta^{*}_{d,ks})_{k\in[\ell-1],s\in[N_{k}]}\in\mathbb{R}^{N_{\leq\ell-1}}$ is deterministic with $\|{\mathsf{P}}_{<\ell}f_{*,d}\|_{L^{2}}=\|{\bm{\beta}}^{*}_{d}\|_{2}\leq C$.

- (b)

The higher-degree coefficients $\tilde{\bm{\beta}}_{d}=(\tilde{\beta}_{d,ks})_{k\geq\ell,s\in[N_{k}]}$ are zero-mean independent random variables with

$$\mathbb{E}\left[\tilde{\beta}^{2}_{d,ks}\right]=\frac{F_{k}^{2}}{N_{k}}\,,\qquad\mathbb{E}\left[\tilde{\beta}^{4}_{d,ks}\right]\leq C\frac{F_{k}^{4}}{N_{k}^{2}}\,,$$

such that the coefficients $\{F_{k}\}_{k>\ell}$ satisfy

$$\mathbb{E}\left[\|{\mathsf{P}}_{>\ell}f_{*,d}\|_{L^{2}}^{2}\right]=\sum_{k\geq\ell+1}F^{2}_{k}=F_{>\ell}^{2}\,.$$
```

## Remarks

- The source states the assumption at a level `\ell` and writes the projections as `P_{<\ell}` and `P_{>\ell}`; this note writes $s$ for the level, because $\ell$ is the loss in this wiki's notation, and $\Pi$ for the projections. It also writes the number of harmonics as `N_k`, as the source does.
- The source uses this condition so that the asymptotic formulas converge in $L^2$ over the target and hold for typical functions in the class; a statement for every fixed deterministic target sequence is left open by the authors (Assumption 2 and the paragraph after it). When the two size exponents differ and neither is an integer, they note that [[mei2022hypercontractivity]] proves convergence pointwise for every deterministic target.
- The assumption allows random coefficients at degree $s$ itself, with total expected squared norm $F_s^2$, and prescribes the tail above $s$ only through the constants $F_k$ and the sum $F_{>s}^2$.
