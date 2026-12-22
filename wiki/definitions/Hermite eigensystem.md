---
type: definition
kind: object
summary: The list of eigenvalues and Hermite polynomials that an input covariance and the Taylor coefficients of a dot-product kernel determine, proposed as an approximation to the eigenvalues and eigenfunctions of the kernel.
source: "[[karkada2026predicting]]"
locator: "Definition 4, Eqs. (3) to (5)"
models: ["[[Kernel ridge regression]]"]
review: draft
---

Let the inputs have a positive definite covariance $\Sigma$ with eigenvalues $\gamma_1, \dots, \gamma_d$ and orthonormal eigenvectors $u_1, \dots, u_d$. Let $z_i = u_i^\top x / \sqrt{\gamma_i}$ be the $i$-th principal component of the input, rescaled to unit variance. Let $c_0, c_1, \dots \ge 0$ be a sequence of **level coefficients**, one for each polynomial degree. For a multi-index $\alpha = (\alpha_1, \dots, \alpha_d)$ of integers $\alpha_i \ge 0$, write $|\alpha| = \sum_i \alpha_i$. The **Hermite eigensystem** of $\Sigma$ and $(c_k)$ is the set of all pairs

$$\mu_\alpha = c_{|\alpha|} \prod_{i=1}^d \gamma_i^{\alpha_i}, \qquad h_\alpha(x) = \prod_{i=1}^d h_{\alpha_i}(z_i),$$

where $h_k$ is the normalized Hermite polynomial of degree $k$.

```quote
Given a data covariance matrix ${\bm{\Sigma}}={\bm{U}}{\bm{\Gamma}}{\bm{U}}^{\top}$ and a sequence of level coefficients $(c_{\ell})$, we define the $({\bm{\Sigma}},(c_{\ell}))-$Hermite eigensystem to be the set of (scalar, function) pairs $$\mathcal{H\mkern-1.0muE}({\bm{\Sigma}},(c_{\ell}))=\{(\lambda_{\bm{\alpha}},\phi_{\bm{\alpha}})\text{ for all }{\bm{\alpha}}\in\mathbb{N}_{0}^{d}\}$$ (4) where for each multi-index ${\bm{\alpha}}$ the proposed eigenvalue and eigenfunction are constructed as $$\lambda_{\bm{\alpha}}=c_{|{\bm{\alpha}}|}\cdot\prod_{i=1}^{d}\gamma_{i}^{\alpha_{i}}\quad\text{and}\quad\phi_{\bm{\alpha}}=h_{\bm{\alpha}}^{({\bm{\Sigma}})},$$ (5) where $|{\bm{\alpha}}|=\sum_{i}\alpha_{i}$ and $h_{\bm{\alpha}}^{({\bm{\Sigma}})}$ is the multivariate Hermite polynomial given in Equation 3.
```

> [!notation]
> - $\gamma_i$ — the $i$-th eigenvalue of the input covariance $\Sigma$: the variance of the inputs along the $i$-th principal direction.
> - $u_i$ — the unit eigenvector of $\Sigma$ with eigenvalue $\gamma_i$.
> - $z_i$ — the $i$-th principal component of the input, rescaled to unit variance.
> - $\alpha$ — a multi-index: $\alpha_i$ is the degree of the polynomial in the $i$-th principal component, and $|\alpha|$ the total degree.
> - $c_k$ — the level coefficient of degree $k$: $k!$ times the $k$-th Taylor coefficient of the kernel as a function of $x^\top x'$.
> - $\mu_\alpha$ — the eigenvalue that the eigensystem assigns to the multi-index $\alpha$; the source writes it `λ_α`.
> - $h_k$ — the Hermite polynomial of degree $k$ with unit variance under the standard normal distribution: $h_0 = 1$, $h_1(z) = z$, $h_2(z) = (z^2 - 1)/\sqrt{2}$. With a multi-index, $h_\alpha$ is the product of the polynomials $h_{\alpha_i}(z_i)$ over the principal components.

## Remarks

- For a kernel that depends on its inputs only through their norms and their inner product, the source takes for $c_k$ the coefficients of the kernel on the sphere whose radius is the root-mean-square norm $\operatorname{tr}(\Sigma)^{1/2}$ of the inputs. There the kernel is a function of the inner product alone, $K(x, x') = \sum_k c_k (x^\top x')^k / k!$ (Definition 3).
- The paper calls the claim that the eigensystem of such a kernel on real data is close to this list the Hermite eigenstructure ansatz. It says that the claim is not a provable fact but "a falsifiable claim that may hold well or poorly in any given setting" (Section 4).
- An eigenvalue falls when the degree rises, through $c_{|\alpha|}$ and through the extra factor $\gamma_i$, and when the polynomial uses directions of small variance. A linear function of a direction with little variance can therefore have a smaller eigenvalue than a product of two directions with large variance.
- For Gaussian inputs the polynomials $h_\alpha$ are orthonormal. For other inputs they are not, and the source orthogonalizes them on the sample before it measures the coefficients of a target (Section 5).
