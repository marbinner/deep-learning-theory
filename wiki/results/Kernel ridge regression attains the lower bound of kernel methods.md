---
type: result
summary: Kernel ridge regression with any penalty below an explicit threshold has test error equal to the squared norm of the part of the target above a polynomial degree, matching the lower bound of kernel methods pointwise in the target.
rigor: proved
kind: theorem
provenance: published
source: "[[ghorbani2021linearized]]"
locator: "Theorem 4"
assumes: ["[[Inputs uniform on the sphere]]", "[[Gaussian label noise]]", "[[Squared loss]]", "[[Kernel ridge regression (definition)]]", "[[Exact minimizer of the training objective]]", "[[Sample size below a power of the input dimension]]"]
independent-of: [initialization]
uses: ["[[Rotational invariance (definition)]]"]
about: ["[[Limitations of the kernel regime]]"]
models: ["[[Kernel ridge regression]]"]
review: draft
---

Let the inputs be [[inputs uniform on the sphere]] of radius $\sqrt{d}$ and the labels $y_i = f^\star(x_i) + \varepsilon_i$ with [[Gaussian label noise]] of variance $\sigma^2$, independent of the inputs. Let $K$ be a [[Rotational invariance (definition)|rotationally invariant]] kernel, and let $\hat f_\lambda$ be the [[Kernel ridge regression (definition)|kernel ridge regression]] fit with the [[exact minimizer of the training objective|exact minimizer]] of the penalized [[squared loss]]. Let $k$ be an integer and $\gamma > 0$, and suppose the sample size satisfies

$$d^{k} \log d \ll n \le d^{k+1-\gamma}$$

for $d$ large, and that the kernel satisfies the source's Assumption 3 at level $k$: its radial function is square integrable, and the eigenvalues $\nu_j$ of the kernel integral operator on the spaces of spherical harmonics of degree $j$ — one eigenvalue per degree, the whole degree-$j$ eigenspace — satisfy $d^{k} \min_{j \le k} \nu_j \big/ \sum_{j > k} \nu_j \, \mathrm{dim}_j \ge c_k$ for a constant $c_k > 0$, where $\mathrm{dim}_j$ is the dimension of the space of spherical harmonics of degree $j$. If the kernel has zero mean, assume further that the target is centered. Then with probability tending to one as $d \to \infty$, for every penalty $\lambda$ below the threshold

$$\lambda_\star = d^{k} \min_{j \le k} \nu_j ,$$

and every $\varepsilon > 0$, the test error $R$ of the fit satisfies

$$\bigl| R - \lVert P_{> k} f^\star \rVert_{L_2}^2 \bigr| \le \varepsilon \left( \lVert f^\star \rVert_{L_2}^2 + \sigma^2 \right),$$

where $P_{> k}$ is the projection onto the polynomials of degree greater than $k$ on the sphere. The error is, up to a term that vanishes with the dimension, the squared norm of the part of the target that regression on polynomials of degree at most $k$ cannot represent: the fit resolves the target only up to degree $k$.

```quote
Assume $\omega_{d}(d^{\ell}\log d)\leq n\leq O_{d}(d^{\ell+1-\delta})$ for some integer $\ell$ and $\delta>0$.
[...]
Let $\{h_{d}\}_{d\geq 1}$ be a sequence of kernels
satisfying Assumption 3 at level $\ell$. Further define
$$\lambda_{*}(d,\ell):=d^{\ell}\min_{k\leq\ell}\xi_{d,k}(h_{d})\,.$$
[...]
Let ${\bm{X}}=({\bm{x}}_{i})_{i\in[n]}$ with $({\bm{x}}_{i})_{i\in[n]}\sim{\sf Unif}(\mathbb{S}^{d-1}(\sqrt{d}))$ independently, and $y_{i}=f_{d}({\bm{x}}_{i})+\varepsilon_{i}$ and $\varepsilon_{i}\sim_{iid}{\sf N}(0,\tau^{2})$.
Then for any $\varepsilon>0$, and any regularization parameter $\lambda\in(0,\lambda_{*})$ with high probability we have
$$|R_{{\sf KR}}(f_{d},{\bm{X}},\lambda)-\|{\mathsf{P}}_{>\ell}f_{d}\|_{L^{2}}^{2}|\leq\varepsilon(\|f_{d}\|_{L^{2}}^{2}+\tau^{2}).$$
```

> [!notation]
> - $\nu_j$ — the eigenvalue of the kernel integral operator on the whole degree-$j$ eigenspace of spherical harmonics, one eigenvalue per degree; the source writes it as a symbol of its own.
> - $\mathrm{dim}_j$ — the dimension of the space of spherical harmonics of degree $j$ on the sphere of radius $\sqrt{d}$; the source writes it as a symbol of its own.
> - $\lambda_\star$ — the threshold on the penalty below which the error is the high-degree part of the target.
> - $\varepsilon$ — any positive error allowed in the bound.
> - $c_k$ — the constant of Assumption 3 at level $k$.
> - $\gamma$ — a positive constant, however small.
> - $P$ — the orthogonal projection onto the polynomials of a given degree on the sphere, $P_{\le k}$ onto degree at most $k$ and $P_{> k}$ onto degree greater than $k$.

## Proof

In the source, Section 10: the kernel matrix is compared with the operator of the kernel on the spherical harmonics, the eigenvalues below degree $k+1$ are bounded below by $\lambda_\star$ up to a vanishing term, and the error is written in the basis of the harmonics.

## Remarks

- The source writes the target as `f_d`, the degree as `\ell`, the kernel matrix as `H`, the test error as `R_{\sf KR}`, the eigenvalues of the kernel on the harmonics as `\xi_{d,k}(h_d)` and their dimension as `B(d,k)`; this note writes $f^\star$, $k$, $K(X, X)$, $R$, $\nu_j$ and $\mathrm{dim}_j$, because $H$ is the Hessian and $\ell$ is the loss in this wiki's notation.
- The lower bound this note matches is [[Kernel methods need polynomially many samples in the degree of the target]], Theorem 3 of the source: at a sample size $n \le d^{k+1-\gamma}$ the error of every kernel method differs from the error of regression on polynomials of degree at most $k$ by, up to a relative term, the squared norm of the part of the target above degree $k$ — so no kernel method's error falls below that high-degree part. Together the two theorems say that, pointwise in the target, kernel ridge regression attains this bound at sample sizes $d^{k} \log d \ll n \le d^{k+1-\gamma}$: its error is the squared norm of the high-degree part of the target, up to a term that vanishes with the dimension.
- The sample-size window is the source's: $n$ between $d^{k} \log d$ and $d^{k+1-\gamma}$, stated in Theorem 4 without a reason for either end. The proof uses the lower end to make an error term $o_{d,\mathbb{P}}(1)$ (Section 10 of the source).
- The threshold $\lambda_\star$ is explicit: by Remark 3.1 of the source, for a kernel that converges to a limit $h$ with its derivatives, $\nu_j = d^{-j} h^{(j)}(0) + o(d^{-j-1})$, so $\lambda_\star$ is bounded away from zero as long as $h^{(j)}(0) > 0$ for every $j \le k$. For the random features kernel of Remark 3.2, for an activation $\sigma \in L_2(\mathbb{R}, \gamma)$ independent of $d$, $\nu_j$ is the squared $j$-th Hermite coefficient of $\sigma$ times $d^{-j}$, up to a smaller term, and the assumption holds as soon as that coefficient is non-zero for every $j \le k$.
- The result is pointwise in the target: it holds for a given $f^\star$, not uniformly over a class. It says nothing about a target whose high-degree part is zero, for which the error is zero at every sample size.
- The source states the same theorem for the neural tangent kernel of a fully connected network with Gaussian initialization, whose kernel is rotationally invariant, and uses it with Theorem 3 to separate kernel methods from networks trained by gradient descent on a single-neuron target ([[A single-neuron target that a linearized network cannot learn without many samples]], Section 3.3 of the source).