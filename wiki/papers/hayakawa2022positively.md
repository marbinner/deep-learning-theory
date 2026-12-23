---
type: paper
title: "Positively Weighted Kernel Quadrature via Subsampling"
authors: [Satoshi Hayakawa, Harald Oberhauser, Terry Lyons]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2107.09597"
summary: "Draws many random points and keeps a few of them with nonnegative weights that preserve the means of chosen test functions, and bounds the largest integration error over the unit ball of a reproducing kernel Hilbert space."
review: draft
---

## What it shows

- **Setting.** A probability measure $\mu$ is replaced by $k$ points $z_i$ with weights $c_i\ge0$ that sum to one. The paper writes `n` for this $k$. The worst-case error $\mathcal{E}$ is the largest difference between $\sum_ic_if(z_i)$ and $\int f\,\mathrm{d}\mu$ over all functions $f$ of norm at most one in the reproducing kernel Hilbert space of a kernel $K$.
- **Recombination** (Remark 1). For $k-1$ functions and a probability measure on more than $k$ points, there is a probability measure on $k$ of these points that gives the functions the same means. This follows from Carathéodory's theorem, and the paper cites fast algorithms for it.
- **Theorem 1.** Let $\int K(x,x)\,\mathrm{d}\mu(x)$ be finite. Let $K_0$ be a kernel for which $K-K_0$ is a kernel too and whose Hilbert space has a dimension below $k$. From $N$ independent draws of $\mu$, a fixed procedure chooses $k$ of the draws and weights $c_i\ge0$ with sum one, such that
$$\mathbb{E}\,\mathcal{E}^2\le8\int\bigl(K(x,x)-K_0(x,x)\bigr)\,\mathrm{d}\mu(x)+\frac2N\Bigl(\int K(x,x)\,\mathrm{d}\mu(x)-\iint K(x,x')\,\mathrm{d}\mu(x)\,\mathrm{d}\mu(x')\Bigr).$$
The expectation is over the draws.
- **What is exact.** Let $\psi_1,\dots,\psi_{k-1}$ be functions whose span contains the Hilbert space of $K_0$. Their means over the $k$ weighted points are equal to their means over the $N$ draws, and not to their integrals with respect to $\mu$. In addition, the mean of $K(x,x)-K_0(x,x)$ over the weighted points is at most that over the draws (Eq. 6). The bound follows from these two conditions (Theorem 7).
- **How the points are found** (Algorithm 1). Recombination of the $N$ draws, with the $k-1$ functions and $K(x,x)-K_0(x,x)$ as test functions, leaves at most $k+1$ points. The weights are then moved in a direction that keeps their sum and the means of the $\psi_j$ and does not increase the mean of $K(x,x)-K_0(x,x)$, until one weight is zero. This takes $O\bigl(kN+k^3\log(N/k)\bigr)$ steps if one value of a test function takes constant time.
- **Two choices of $K_0$.** Let $s_1\ge s_2\ge\dots$ be the eigenvalues of the integral operator of $K$ for $\mu$. With the first $k-1$ terms of the Mercer decomposition of $K$, the first term of the bound is $8\sum_{j\ge k}s_j$ (Corollary 2). With a Nyström approximation from $q$ further draws, the eigenfunctions need not be known. Then the first term is, with high probability over these draws, at most $8\bigl(ks_k+\sum_{j>k}s_j\bigr)$ plus a term of the order $k/\sqrt q$ (Corollary 4).
- **Exact integrals for $\mu$ itself.** There are $k$ points with weights $c_i\ge0$ that integrate all functions in the Hilbert space of $K_0$ exactly with respect to $\mu$ and satisfy the second condition for $\mu$ (Theorem 8). For such points $\mathcal{E}^2\le4\int\bigl(K(x,x)-K_0(x,x)\bigr)\,\mathrm{d}\mu(x)$ (Theorem 5). To find them, the integrals of the test functions have to be known, and the procedure with random draws can fail (Section 2.4, Algorithm 2).

## Limits

- The test functions and the measure are fixed. The paper is about integrals and does not treat the training of a network, or functions that change with time.
- Weights can be zero, so $k$ is the largest number of points that are kept.
- A rule that starts from $N$ draws keeps an error term of the order $1/N$ (Section 2.4).
- The authors call the bound for the Nyström choice "far from competitive" because of the term $k/\sqrt q$, although they report that the method outperforms others in experiments. The Mercer choice needs the eigenfunctions of $K$ for $\mu$.
- What is said here was read in version 4 on arXiv, of October 2022: Sections 1, 2 and 4, Appendices B.1, B.2 and C.1 to C.4, and Algorithm 2 in Appendix D. The proof for the Nyström approximation (Theorem 3) and the results of the experiments were not read.

> [!notation]
> - $\mu$ — the probability measure that is integrated against.
> - $z_i$ — the points that are kept.
> - $c_i$ — their weights.
> - $\mathcal{E}$ — the worst-case error over the unit ball of the Hilbert space of $K$.
> - $K_0$ — the kernel that approximates $K$; the paper writes `k` for $K$.
> - $N$ — the number of random draws from which the points are chosen.
> - $\psi_j$ — the test functions.
> - $s_j$ — the eigenvalues of the integral operator of $K$ for $\mu$, in decreasing order.
> - $q$ — the number of draws in the Nyström approximation.
