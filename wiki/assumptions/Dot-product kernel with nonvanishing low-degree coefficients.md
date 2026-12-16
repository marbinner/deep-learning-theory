---
type: assumption
summary: A dot-product kernel on the unit sphere whose Legendre coefficients are square summable and nonzero through a fixed low degree.
axis: architecture
source: "[[xiao2022precise]]"
locator: "Section 2, Eqs. (1) and (2)"
review: draft
---

Let the inputs lie on the unit sphere $\mathbb{S}^{d-1}$ in $\mathbb{R}^d$ and let the kernel be a dot-product kernel, $K(x, x') = h(x^\top x')$ for a function $h$ on $[-1, 1]$. Write $P_k$ for the degree-$k$ Legendre polynomial in $d$ dimensions. Assume that

$$h(u) = \sum_{k=1}^{\infty} \hat h_k^2 P_k(u), \qquad \sum_{k=1}^{\infty} \hat h_k^2 < \infty,$$

where the sequence $\hat h_k$ is independent of $d$ and $\hat h_k \neq 0$ for every $k \le k_0$, with $k_0$ a sufficiently large fixed degree. Then the kernel expands in spherical harmonics as

$$K(x, x') = \sum_{k=1}^{\infty} \mu_k \sum_{l=1}^{N_k} Y_{k,l}(x) Y_{k,l}(x'),$$

where $Y_{k,l}$ are the degree-$k$ spherical harmonics orthonormal under the uniform measure, $N_k = d^k/k! + O(d^{k-1})$ is the number of them, and $\mu_k = \hat h_k^2/N_k$ is the eigenvalue shared by all degree-$k$ harmonics.

```quote
Let $K=K^{(d)}$ be a dot-product kernel defined on ${\mathbb{S}}_{d-1}\times{\mathbb{S}}_{d-1}$, i.e., $K({\bm{x}},{\bm{x}}^{\prime})=h({\bm{x}}^{\top}{\bm{x}}^{\prime})$ for some function $h\in[-1,1]\to\mathbb{R}$. We assume $h$ has the following decomposition

$\displaystyle h(t)=\sum_{k=1}^{\infty}\hat{h}_{k}^{2}P_{k}(t),\quad\mathrm{with}\quad\sum_{k=1}^{\infty}\hat{h}_{k}^{2}<\infty\,,$

(1)

where $P_{k}$ is the $k$-th order Legendre polynomials in $d$ dimensions.
For simplicity, we assume $\hat{\bm{h}}=(\hat{h}_{k})_{k\geq 1}$ is a sequence that is independent of $d$ and $\hat{h}_{k}\neq 0$ for all $k\leq k_{0}$ where $k_{0}$ is sufficiently large. As such, we can decompose the kernel function using sperical harmonics,

$\displaystyle K({\bm{x}},{\bm{x}}^{\prime})=\sum_{k=1}^{\infty}\sigma_{k}^{2}\sum_{l\in[N(d,k)]}Y_{k,l}({\bm{x}})Y_{k,l}({\bm{x}}^{\prime})=\sum_{k=1}^{\infty}\sigma_{k}^{2}Y_{k}({\bm{x}})^{\top}Y_{k}({\bm{x}}^{\prime})\,,$

(2)

where $Y_{k,l}$ is the $l$-th spherical harmonic of degree $k$, $N(d,k)=d^{k}/k!+O(d^{k-1})$ is the total number of degree $k$ spherical harmonics in $d$ dimensions,
$\sigma_{k}^{2}=\hat{h}_{k}^{2}/N(d,k)$ is the eigenvalue of $Y_{kl}$,
and $Y_{k}({\bm{x}})$ is the column vector $[Y_{k,l}({\bm{x}})]_{l\in[N(d,k)]}^{\top}$.
```

> [!notation]
> - $u$ — the argument of the radial profile: the inner product of two unit inputs.
> - $h$ — the radial profile of the kernel, $K(x, x') = h(x^\top x')$; $\hat h_k$ is the amplitude of the degree-$k$ Legendre coefficient $\hat h_k^2$, and $\hat h_{>j}$ is the tail amplitude above degree $j$ with square $\hat h_{>j}^2 = \sum_{k>j} \hat h_k^2$.
> - $k_0$ — the fixed degree through which the coefficients $\hat h_k$ are nonzero.
> - $P_k$ — the degree-$k$ Legendre polynomial in $d$ dimensions.
> - $Y_{k,l}$ — the $l$-th spherical harmonic of degree $k$.
> - $N_k$ — the number of spherical harmonics of degree $k$ in dimension $d$; the source writes it `N(d,k)`.
> - $\mu_k$ — the eigenvalue of the kernel shared by all degree-$k$ harmonics, $\mu_k = \hat h_k^2/N_k$; the source writes it `\sigma_k^2`.

## Remarks

- This is the source's decomposition for dot-product kernels on the unit sphere; it excludes kernels whose coefficients vanish at a fixed low degree, and it states the nonvanishing only up to a sufficiently large fixed degree $k_0$.
- The source writes the degree-$k$ eigenvalue as `\sigma_k^2` and the count of harmonics as `N(d,k)`; this note writes them $\mu_k$ and $N_k$, because $\sigma$ is a standard deviation in this wiki's notation.
- The nonvanishing coefficients are what makes each degree enter the learning curve at its own sample scale; the eigenvalue $\mu_k$ and the count $N_k \sim d^k/k!$ set that scale ([[xiao2022precise]], Section 2 and Section 4).
