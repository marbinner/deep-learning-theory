---
type: paper
title: "On the Sample Complexity of Learning under Geometric Stability"
aliases: ["On the Sample Complexity of Learning under Invariance and Geometric Stability"]
authors: ["Alberto Bietti", "Luca Venturi", "Joan Bruna"]
year: 2021
venue: "Advances in Neural Information Processing Systems 34 (NeurIPS 2021)"
arxiv: "2106.07148"
summary: "Kernel ridge regression of an invariant function on the sphere: an invariant kernel beats the plain one by a factor that tends to the size of the group as the sample size grows, and small deformations give the same kind of gain."
review: draft
---

## What it shows

- Theorem 5: for kernel ridge regression of a $G$-invariant target $f^\star$ on the sphere with the uniform measure, under a capacity condition (A1), a source condition (A2) of smoothness $r$, and a conditional noise bound (A4), the excess risk of the invariant kernel is at most $C(\nu_d(\ell_n)/n)^{2\alpha r/(2\alpha r+1)}$ while the non-invariant kernel reaches $C n^{-2\alpha r/(2\alpha r+1)}$ with the same constants: the invariant estimator behaves as if it had $n/\nu_d(\ell_n)$ samples, where $\nu_d(\ell)=\sup_{k\geq\ell}\gamma_d(k)$ and $\gamma_d(k)$ is the fraction of degree-$k$ spherical harmonics that are $G$-invariant.
- The asymptotics of $\gamma_d(k)$: for every non-identity permutation $\tau$, $\gamma_{d,\tau}(k)\to 0$ as $k\to\infty$ (Proposition 6, Corollary 7), so $\gamma_d(k)\to 1/|G|$, and the asymptotic gain $\nu_0=1/|G|$ is reached at a rate $\beta$ set by the spectral properties of the permutations in $G$ (Corollary 8). Examples: the cyclic translation group on $d$ points gains $d$ (Example 9); a block-cyclic group with blocks of size $s$ in $d=sr$ points gains $s^r$, exponential in $d$ for small $s$, but converges slowly (Example 10); the full symmetric group gains up to $d!$ with slow convergence (Example 11).
- Appendix B.6: the bound with the asymptotic gain of a factor $1/|G|$ is asymptotically minimax optimal over the class of invariant targets satisfying assumption (A2), for the kernel constructed in that argument.
- Theorem 13 and Section 5: the same gain extends to targets that are only stable under a set $G$ of permutations with weights $h(\tau)$ (not a group, not necessarily closed under composition), with the factor $\nu_d(\ell_n)^{1/\alpha}$ instead of $\nu_d(\ell_n)$; the example set $\Phi_2$ of near-identity permutations of the discrete cube has size at least $\tau^d$ with $\tau\approx 1.714$, so small deformations already give a gain exponential in the dimension (Proposition 14).
- Section 6: numerical experiments on synthetic data with 5,000 samples on the sphere show the invariant kernel beating the non-invariant one, with the largest gain for the permutation-invariant kernel, and the gain arriving later for block-cyclic groups with smaller blocks, matching the decay rates of $\gamma_d$.

> [!notation]
> - $G$ — the group of transformations of the results: a subgroup of the permutations of $d$ coordinates.
> - $\gamma_d(k)$ — the fraction of degree-$k$ spherical harmonics that are $G$-invariant.
> - $\nu_d(\ell)$ — the effective inverse sample-complexity gain at resolution $\ell$.
> - $\alpha$ — the capacity exponent: the kernel eigenvalues decay as $k^{-\alpha}$.
> - $r$ — the smoothness exponent of the source condition.
> - $\beta$ — the rate at which the effective gain approaches its asymptotic value.
> - $s$ — the block size of the block-cyclic group of Example 10.
> - $h$ — the weight of a permutation in the stable-averaging operator of Section 5.
> - $\Phi_2$ — the set of near-identity permutations of the discrete cube of Proposition 14.
> - $T_K$ — the integral operator of the kernel $K$.
> - $C$ — a constant that depends only on the parameters of the assumptions.
> - $\tau$ — a permutation of the coordinates of the sphere.
> - $g$ — the function to which the source condition applies the kernel operator.

## Limits

- The analysis is for target functions on the sphere $\mathbb{S}^{d-1}$ with the uniform measure and dot-product kernels, in the regime of fixed dimension $d$ and $n\to\infty$; a companion high-dimensional regime is covered by earlier work only for translation groups and polynomial targets.
- The target must be exactly invariant (assumption A3) or of the smoothed form $f^\star=S_G^r T_K^r g$ (assumption A6); the paper does not bound a target with a small but unstructured deviation.
- The gain $\nu_d(\ell_n)$ is achieved only at large $n$: equation (15) shows the approach to the asymptotic value $1/|G|$ carries a factor $\nu_0^{2\alpha r}n$ that is small for large groups, so the visible gain at a finite sample size depends on the group through $\beta$.
- The bound is for kernel ridge regression; the numerical experiments illustrate the kernel result and do not train a neural network.
- The dimension in the rate still carries a curse of dimensionality through $\alpha$ and $d$ for general $\beta$; only the asymptotic factor $|G|$ is dimension-free.