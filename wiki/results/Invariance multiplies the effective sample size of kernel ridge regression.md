---
type: result
summary: "For kernel ridge regression of an invariant target on a compact manifold, the excess risk has the rate of the quotient space: a finite group multiplies the effective sample size by its order."
rigor: proved
kind: theorem
provenance: published
source: "[[tahmasebi2023exact]]"
locator: "Theorem 4.1"
assumes: ["[[Group-invariant target]]", "[[Inputs uniform on a compact manifold]]", "[[Conditional noise bound on the label]]"]
independent-of: [initialization]
about: ["[[Sample complexity of invariance]]"]
models: ["[[Kernel ridge regression]]"]
review: draft
---

Let $\mathcal{M}$ be a smooth compact boundaryless Riemannian manifold and $G$ a compact Lie group acting smoothly and isometrically on it. Consider kernel ridge regression with the invariant Sobolev space $\mathcal{H}^{s}_{\mathrm{inv}}(\mathcal{M})$, $s > d/2$, where $d = \dim(\mathcal{M}/G)$ is the dimension of the quotient space, and let the target $f^\star$ lie in the invariant Sobolev space $\mathcal{H}^{s\vartheta}_{\mathrm{inv}}(\mathcal{M})$ of smoothness $\vartheta s$, $\vartheta \in (0,1]$, with $s = \frac{d}{2}(\kappa+1)$ for a positive $\kappa$. Then the excess risk of the estimator $\hat f$ satisfies

$$\mathbb{E}\bigl[\mathcal{R}(\hat f) - \mathcal{R}(f^\star)\bigr] \leq 32 \Bigl(\frac{1}{\kappa\vartheta}\frac{\omega_d}{(2\pi)^d}\frac{\sigma^2\,\mathrm{vol}(\mathcal{M}/G)}{n}\Bigr)^{\vartheta s/(\vartheta s + d/2)} \lVert f^\star \rVert_{\mathcal{H}^{s\vartheta}_{\mathrm{inv}}(\mathcal{M})}^{d/(\vartheta s + d/2)},$$

with $\omega_d$ the volume of the unit ball in $\mathbb{R}^d$ and the optimal penalty as in the source. Setting $G$ to the trivial group recovers the bound without invariance, with $\dim(\mathcal{M})$ in place of $d$ and $\mathrm{vol}(\mathcal{M})$ in place of $\mathrm{vol}(\mathcal{M}/G)$, so the gain of the symmetry is twofold: the dimension in the exponent falls to that of the quotient, and the number of samples is multiplied by $\frac{\omega_{\dim(\mathcal{M})}/(2\pi)^{\dim(\mathcal{M})}}{\omega_d/(2\pi)^d}\cdot\frac{\mathrm{vol}(\mathcal{M})}{\mathrm{vol}(\mathcal{M}/G)}$, which reduces to the group size $|G|$ when $G$ is finite and acts efficiently; a sample then conveys the information of $|G|$ data points, effectively $n \times |G|$ samples.

```quote
Theorem 4.1 (Convergence rate of KRR with invariances) . Consider KRR with invariances with respect to a Lie group $G$ on the Sobolev space $\mathcal{H}_{\inv}^{s}(\mathcal{M})$, $s>d/2$, with $d=\dim(\mathcal{M}/G)$. Assume that $f^{\star}\in{\mathcal{H}^{s\theta}_{\inv}(\mathcal{M})}$ for some $\theta\in(0,1]$, and let $s=\frac{d}{2}(\kappa+1)$ for a positive $\kappa$. Then, [...] $\displaystyle\mathbb{E}\Big[\mathcal{R}(\hat{f})-\mathcal{R}(f^{\star})\Big]\leq\penalty\ 32\Big(\frac{1}{\kappa\theta}\frac{\omega_{d}}{(2\pi)^{d}}\frac{\sigma^{2}\vol(\mathcal{M}/G)}{n}\Big)^{\theta s/(\theta s+d/2)}\|f^{\star}\|^{d/(\theta s+d/2)}_{\mathcal{H}^{s\theta}_{\inv}(\mathcal{M})},$ [...] Setting $G=\{\text{id}_{G}\}$ (i.e., the trivial group) recovers the standard generalization bound without group invariances. In particular, without invariances, the dimension $d$ becomes $\dim(\mathcal{M})$, and the volume $\vol(\mathcal{M}/G)$ becomes $\vol(\mathcal{M})$. Hence, group invariance can lead to a two-fold gain: [...] Exponent: the dimension $d$ in the exponent can be much smaller than the corresponding $\dim(\mathcal{M})$. [...] Effective number of samples: the number of samples is multiplied by $\displaystyle\frac{\omega_{\dim(\mathcal{M})}/(2\pi)^{\dim(\mathcal{M})}}{\omega_{d}/(2\pi)^{d}}.\frac{\vol(\mathcal{M})}{\vol(\mathcal{M}/G)}.$ [...] The quantity (7) reduces to $|G|$ if $G$ is a finite group that efficiently acts on $\mathcal{M}$ (i.e., if any group element acts non-trivially on the manifold). Intuitively, any sample conveys the information of $|G|$ data points, which can be interpreted as having effectively $n\times|G|$ samples (compared to non-invariant KRR with $n$ samples).
```

> [!notation]
> - $\mathcal{M}$ — the input manifold: the compact boundaryless Riemannian space the inputs lie on.
> - $G$ — the compact Lie group acting on $\mathcal{M}$.
> - $\mathcal{H}^{s}_{\mathrm{inv}}(\mathcal{M})$ — the invariant Sobolev space: functions on $\mathcal{M}$ with square-integrable derivatives up to order $s$ that are $G$-invariant.
> - $\vartheta$ — the smoothness exponent of the target relative to the kernel: $f^\star$ lies in $\mathcal{H}^{s\vartheta}_{\mathrm{inv}}(\mathcal{M})$.
> - $\kappa$ — the constant that sets the kernel smoothness $s$ in terms of the quotient dimension $d$.
> - $\omega_d$ — the volume of the unit ball in $\mathbb{R}^d$.
> - $\mathrm{vol}$ — the volume of a set on the manifold, as of the quotient space.
> - $\mathcal{R}$ — the population risk, the expected squared error.
> - $s$ — the smoothness of the invariant Sobolev space of the kernel.
> - $\hat f$ — the kernel ridge regression estimator of the source.
> - $N(\lambda;G)$ — the number of $G$-invariant Laplace–Beltrami eigenfunctions with eigenvalue at most $\lambda$.

## Proof

[[tahmasebi2023exact]], Theorem 4.1 and Appendix B. The proof is a dimension count: a smooth $G$-invariant function is a smooth function on the quotient space $\mathcal{M}/G$, so the bound follows from the eigenvalue counting function $N(\lambda;G)$ of the Laplace–Beltrami operator on invariant functions, proved to obey the Weyl law of the quotient with a Neumann boundary condition induced by the fixed points of the action (Theorem 4.4 of the source).

## Remarks

- The assumption that $G$ acts isometrically is without loss of generality: the source replaces the metric by its average over the Haar measure of $G$, and under the new metric $G$ acts isometrically (Section 3).
- The quotient space is not always a manifold; the source defines its dimension and volume on the principal part $\mathcal{M}_0/G$, the open dense piece where the action is free, and shows the fixed points show up as a Neumann boundary condition rather than as a loss of functions (Section 4, Appendix A).
- The bound holds for the Sobolev kernel and, through Theorem 4.6 and Corollary 4.7, for finite-dimensional invariant RKHSs with the same gain.
- The gain is asymptotic in $n$: the theorem states the rate, not the sample size at which the invariant estimator overtakes the non-invariant one at a given accuracy.
- The rate keeps a curse of dimensionality in $d = \dim(\mathcal{M}/G)$: for a finite group the dimension falls only by $\dim(G)$, and for the examples of Section 5 the exponent is $\vartheta s/(\vartheta s + d/2)$ with the quotient dimension $d$.