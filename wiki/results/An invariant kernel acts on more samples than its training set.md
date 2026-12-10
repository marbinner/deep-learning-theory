---
type: result
summary: "On the sphere, kernel ridge regression of an invariant target with the invariant kernel has an excess risk smaller by the factor ν_d(ℓ_n) than the plain kernel, which behaves as if the sample size were n/ν_d(ℓ_n)."
rigor: proved
kind: theorem
provenance: published
source: "[[bietti2021sample]]"
locator: "Theorem 5"
assumes: ["[[Group-invariant target]]", "[[Source condition on the target]]", "[[Conditional noise bound on the label]]", "[[Inputs uniform on the unit sphere]]"]
independent-of: [initialization]
about: ["[[Sample complexity of invariance]]"]
models: ["[[Kernel ridge regression]]"]
review: draft
---

Let $K$ be a positive-definite dot-product kernel on the sphere $\mathbb{S}^{d-1}$ with eigenvalues decaying as $k^{-\alpha}$ (capacity condition), and let the target $f^\star$ be $G$-invariant and satisfy the source condition $f^\star = T_K^r g$ with $r > \frac{\alpha-1}{2\alpha}$ and $\lVert g \rVert_{L^2} \leq C$. Assume (A1–A4), let $\nu_d(\ell)$ be as in Lemma 4 or an upper bound thereof, and assume $\nu_0 := \inf_{\ell \geq 0} \nu_d(\ell) > 0$, where $\gamma_d(k)$ is the fraction of degree-$k$ spherical harmonics that are invariant under $G$ and $\nu_d(\ell) = \sup_{k \geq \ell} \gamma_d(k)$. For every sample size $n \geq \max\{\lVert f^\star\rVert_\infty^2/\sigma_\rho^2,\, (C_1/\nu_0)^{\alpha/(2\alpha r+1-\alpha)}\}$, kernel ridge regression with the invariant kernel $K_G(x, x') = \frac{1}{|G|}\sum_{\tau \in G} \kappa(\langle \tau \cdot x, x' \rangle)$ and penalty $\lambda = C_3(\nu_d(\ell_n)/n)^{\alpha/(2\alpha r+1)}$ achieves

$$\mathbb{E}\bigl[R(\hat f_\lambda) - R(f^\star)\bigr] \leq C_4 \Bigl(\frac{\nu_d(\ell_n)}{n}\Bigr)^{\frac{2\alpha r}{2\alpha r + 1}},$$

while the non-invariant kernel $K$ with $\lambda = C_3 n^{-\alpha/(2\alpha r+1)}$ achieves $\mathbb{E}[R(\hat f_\lambda) - R(f^\star)] \leq C_4 n^{-\frac{2\alpha r}{2\alpha r + 1}}$ with the same constants $C_3, C_4$. The invariant estimator thus behaves as if it had $n/\nu_d(\ell_n)$ samples, and since $\nu_d$ is decreasing and $\nu_d \leq 1$ the improvement is always present and grows with $\ell_n$.

> [!notation]
> - $\gamma_d(k)$ — the fraction of degree-$k$ spherical harmonics that are $G$-invariant.
> - $\nu_d(\ell)$ — the effective inverse sample-complexity gain at resolution $\ell$: $\nu_d(\ell) = \sup_{k \geq \ell} \gamma_d(k)$; the resolution reached at sample size $n$, written $\nu_d$ with the subscript $\ell_n$, is the largest resolution whose invariant count $D(\ell)$ fits the budget $n^{1/(2\alpha r+1)}$.
> - $g$ — the function to which the source condition applies the kernel operator: $f^\star = T_K^r g$.
> - $C$ — a constant that depends only on the parameters of the assumptions.
> - $C_4$ — the constant of the two excess-risk bounds of Theorem 5: the same for the invariant and the non-invariant kernel.
> - $\rho$ — the data distribution on input-label pairs $(x, y)$.
> - $\kappa$ — the kernel function of the dot-product kernel, the function of the inner product that the kernel evaluates.
> - $D(\ell)$ — the number of invariant spherical harmonics of degree below $\ell$.
> - $\hat f_\lambda$ — the kernel ridge regression estimator with penalty $\lambda$, written as $\hat f$ with the subscript $\lambda$.
> - $\beta$ — the rate at which $\nu_d(\ell_n)$ approaches its asymptotic value $1/|G|$.
> - $C_3$ — the penalty constant of the source's Theorem 5: the invariant kernel uses $\lambda = C_3(\nu_d(\ell_n)/n)^{\alpha/(2\alpha r+1)}$ and the non-invariant one $\lambda = C_3 n^{-\alpha/(2\alpha r+1)}$, with $C_3$ the same for both; $C_4$ the corresponding constant of the two bounds, also the same for both.

```quote
Theorem 5 (Generalization of invariant kernel.) . Assume (A1-4). Let $\nu_{d}(\ell)$ be as in Lemma 4, or an upper bound thereof, and assume $\nu_{0}:=\inf_{\ell\geq 0}\nu_{d}(\ell)>0$. [...] We then have, for $\lambda=C_{3}(\nu_{d}(\ell_{n})/n)^{\alpha/(2\alpha r+1)}$, [...] $$\E[R(\hat{f}_{\lambda})-R(f^{*})]\leq C_{4}\left(\frac{\nu_{d}(\ell_{n})}{n}\right)^{\frac{2\alpha r}{2\alpha r+1}}.$$ [...] In the same setting, KRR with kernel $K$ and $\lambda=C_{3}n^{\frac{-\alpha}{2\alpha r+1}}$ achieves $\E[R(\hat{f}_{\lambda})-R(f^{*})]\leq C_{4}n^{\frac{-2\alpha r}{2\alpha r+1}}$, where $C_{3},C_{4}$ are the same constants as for the invariant kernel. [...] The theorem shows that the generalization error for the invariant kernel behaves as if it effectively had access to $n/\nu_{d}(\ell_{n})$ samples, so that $\nu_{d}(\ell_{n})$ plays the role of an effective inverse sample complexity gain at sample size $n$.
```

## Proof

[[bietti2021sample]], Theorem 5 and Appendix B. The proof compares the invariant and non-invariant kernels degree by degree: they have the same eigenvalues, with the invariant harmonics and all harmonics of degree $k$ counted by the source (Lemma 3), the approximation errors agree on an invariant target, and the degrees of freedom of the invariant kernel are bounded by $D(\ell) + \nu_d(\ell)\mathcal{N}_K(\lambda)$ (Lemma 4), so the effective dimension falls by the factor $\nu_d(\ell_n)$.

## Remarks

- The asymptotic value of the factor $\nu_d(\ell_n)$ is $1/|G|$: for every non-identity permutation the degree-$k$ coefficients decay (Proposition 6 and Corollary 7 of the source), so $\gamma_d(k) \to 1/|G|$, and the asymptotic gain is the group size, which may grow exponentially in $d$ (Examples 9–11); at a finite sample size $\nu_d(\ell_n)$ approaches it at the rate $\beta$ of equation (15).
- The approach to the asymptotic gain is slow for large groups: equation (15) of the source shows the correction to $\nu_0$ carries the factor $\nu_0^{2\alpha r} n$, small for large groups, and the exponent $\beta$ of the correction is set by the spectral properties of the permutations in $G$.
- The gain is proved for the sphere with the uniform measure and fixed dimension $d$, in the regime $n \to \infty$; the source contrasts it with earlier work that treats a high-dimensional regime, focusing on translation groups.
- The rate still has a curse of dimensionality: when $\beta \ll d$, both exponents of $n$ in equation (15) display it, and it goes away as $\beta$ grows; the gain factor $|G|$ itself does not grow with $n$ or $d$.
- The source proves in Appendix B.6 that the bound with the asymptotic gain $1/|G|$ is asymptotically minimax optimal over the class of invariant targets satisfying assumption (A2), for the kernel constructed there.