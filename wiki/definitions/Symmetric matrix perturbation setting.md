---
type: definition
kind: object
aliases: [Matrix perturbation setting, The perturbation setting]
summary: "Two symmetric matrices of one size, a population matrix and its perturbed version, with their eigenvalues ordered decreasingly: the setting the Davis–Kahan theorems bound the eigenvectors of."
source: "[[yu2014useful]]"
locator: "Theorem 1 and Theorem 2"
review: draft
---

Let $\Sigma$ and $\hat\Sigma$ be symmetric $n \times n$ matrices with eigenvalues $\mu_1 \ge \dots \ge \mu_n$ and $\hat\mu_1 \ge \dots \ge \hat\mu_n$. The pair $(\Sigma, \hat\Sigma)$ is the **symmetric matrix perturbation setting**: $\Sigma$ is the matrix whose eigenvectors are to be recovered and $\hat\Sigma$ is the perturbed one, from which they are estimated. In statistics the pair arises as a population quantity and its sample version, such as a covariance matrix and the covariance estimated from the training sample, but the definition restricts nothing about how $\hat\Sigma$ arises: the bounds below hold for any such pair.

Fix $1 \le r \le s \le n$ and write $q = s - r + 1$ for the number of eigenvalues in the block between them. The matrices $V = (v_r, v_{r+1}, \dots, v_s)$ and $\hat V = (\hat v_r, \hat v_{r+1}, \dots, \hat v_s)$ have orthonormal columns and satisfy $\Sigma v_j = \mu_j v_j$ and $\hat\Sigma \hat v_j = \hat\mu_j \hat v_j$ for $j = r, r+1, \dots, s$: $V$ and $\hat V$ are the eigenvectors of the two matrices belonging to the block of indices from $r$ to $s$. The single-index case is $r = s$: one eigenvalue of each matrix, and the eigenvectors of the two matrices that belong to it.

```quote
Let $\Sigma,\hat{\Sigma}\in\mathbb{R}^{p\times p}$ be symmetric, with eigenvalues $\lambda_{1}\geq\ldots\geq\lambda_{p}$ and $\hat{\lambda}_{1}\geq\ldots\geq\hat{\lambda}_{p}$ respectively. Fix $1\leq r\leq s\leq p$, let $d:=s-r+1$, and let $V=(v_{r},v_{r+1},\ldots,v_{s})\in\mathbb{R}^{p\times d}$ and $\hat{V}=(\hat{v}_{r},\hat{v}_{r+1},\ldots,\hat{v}_{s})\in\mathbb{R}^{p\times d}$ have orthonormal columns satisfying $\Sigma v_{j}=\lambda_{j}v_{j}$ and $\hat{\Sigma}\hat{v}_{j}=\hat{\lambda}_{j}\hat{v}_{j}$ for $j=r,r+1,\ldots,s$. [...] The main contribution of this paper is to give a variant of the Davis–Kahan theorem in Theorem 2 in Section 2 below, where the only eigen-gap condition is on the population eigenvalues, by contrast with the definition of $\delta$ in Theorem 1 above.
```

> [!notation]
> - $\hat\Sigma$ — the perturbed matrix of the pair, whose eigenvectors are the estimates.
> - $\mu_j$, $\hat\mu_j$ — the $j$-th largest eigenvalue of $\Sigma$ and of $\hat\Sigma$.
> - $v_j$ — the unit eigenvector of $\Sigma$ with eigenvalue $\mu_j$.
> - $\hat v_j$ — the unit eigenvector of $\hat\Sigma$ with eigenvalue $\hat\mu_j$.
> - $V$, $\hat V$ — the matrices whose columns are the eigenvectors of the block of indices from $r$ to $s$, of $\Sigma$ and of $\hat\Sigma$.
> - $r$, $s$ — the first and last index of the block of eigenvalues that the bound concerns.
> - $q$ — the number $s - r + 1$ of eigenvalues in the block.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.

## Remarks

- The source writes the size of the matrices as `p`, the block size as `d` and the eigenvalues as `\lambda`; this wiki writes the size as $n$, because $p$ is the number of trainable parameters, the block size as $q$ and the eigenvalues as `\mu` and `\hat\mu`, because $\lambda$ is the penalty strength throughout the wiki and the BBP notes already write a sample eigenvalue as `$\nu$`. The source's norms $\lVert\cdot\rVert$ and $\lVert\cdot\rVert_{\mathrm{F}}$ are the wiki's operator norm $\lVert \cdot \rVert$ and $\lVert \cdot \rVert_{\mathrm{F}}$.
- The eigenvalues are listed in decreasing order, so the largest eigenvector is the first. The bounds of [[The Davis-Kahan bound with a population eigen-gap]] concern a block of consecutive eigenvalues, from index $r$ to $s$, anywhere in the spectrum; the definition says nothing about which block is meant.
- The definition says what the objects are, not how the perturbation was made. The [[Spiked covariance model (definition)|spiked covariance model]] is one way that a population matrix and its sample version come as such a pair, with the perturbation the difference between the sample covariance and the population one.
- A repeated eigenvalue makes the eigenvectors non-unique: any orthonormal basis of the eigenspace will do. The bounds below are about the space spanned by the columns of $V$ and $\hat V$, so this non-uniqueness is harmless there.

## See also

- [[Principal angles between subspaces]] — the distance the Davis–Kahan bounds measure.
- [[Eigenvalue gap]] — the separation of the block from the rest of the spectrum.
- [[Weyl's inequality]] — how far the eigenvalues can move under a perturbation.
- [[The Davis-Kahan bound with a population eigen-gap]] — the eigenvector bound for the pair.