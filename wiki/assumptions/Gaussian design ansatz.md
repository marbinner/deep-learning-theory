---
type: assumption
aliases: [Gaussian eigenfunctions, Gaussian feature design]
summary: The kernel eigenfunctions of the data are Gaussian, or the expected test risk is unchanged when they are replaced by Gaussian ones.
axis: data
source: "[[zhou2023agnostic]]"
locator: "Assumption 1"
review: draft
---

When the data $(x, y)$ is drawn from the distribution $\mathcal{D}$, the eigenfunctions of the kernel with respect to the marginal distribution of the inputs are either Gaussian in the sense that $\psi(x) \sim \mathcal{N}(0, \operatorname{diag}(\{\nu_i\}))$, or else the expected test risk is unchanged when $\psi(x)$ is replaced by a Gaussian $\tilde{\psi}(x)$ of this form, where $\psi$ is the vector of the kernel eigenfunctions scaled by the square roots of the eigenvalues and the $\nu_i$ are the eigenvalues of the kernel with respect to that distribution, in decreasing order.

```quote
When sampling $(x,\cdot)\sim\mathcal{D}$, the eigenfunctions are either Gaussian in the sense that $\psi(x)\sim\mathcal{N}(0,\text{diag}(\{\lambda_{i}\}))$,
or else we have Gaussian universality in the sense that the expected test risk is unchanged if we replace
$\psi(x)$ with $\tilde{\psi}(x)$, where $\tilde{\psi}$ is Gaussian in this manner.
```

> [!notation]
> - $\psi(x)$ — the feature vector of the kernel at the input $x$: the eigenfunctions of the kernel with respect to the marginal of the inputs, scaled by the square roots of the eigenvalues $\nu_i$, which [[Effective rank of a covariance]] declares for a covariance and which here are those of the feature covariance $\operatorname{diag}(\{\nu_i\})$.

## Remarks

- The source assumes this and moves on; it reports that predictions computed under the Gaussian design agree with kernel regression experiments on real datasets, citing earlier work.
- This is the assumption under which the closed-form risk estimates of Hastie et al. (2019), Wu & Xu (2020), Jacot et al. (2020), Canatar et al. (2021), Loureiro et al. (2021), Mel & Ganguli (2021) and Richards et al. (2021) are derived, and about which the theorems of [[zhou2023agnostic]] are proved: the omniscient risk estimate is adopted from those works and called non-rigorous there, and the source treats it as an equivalence and proves facts about it, not the estimate itself.
- The source writes the eigenvalues as `\lambda_{i}`, the diagonal matrix with `\text{diag}` and the eigenfunctions as `\phi_{i}`. This note writes the eigenvalues $\nu_i$, as [[Effective rank of a covariance]] does, because $\lambda$ is the ridge penalty in this wiki; it writes the diagonal matrix with the wiki's `\operatorname{diag}`; and the eigenfunctions are the $\psi_i$ of [[In the lazy regime, gradient descent learns each neural tangent kernel eigenfunction at a rate set by its eigenvalue]], which this note's $\psi(x)$ collects. The source writes the whole feature vector as `\psi(x)`, and so does this note.