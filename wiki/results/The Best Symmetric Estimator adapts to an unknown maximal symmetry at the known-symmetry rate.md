---
type: result
summary: "A two-step M-estimator of the maximal invariant subgroup lets the symmetrized estimator attain, for each Hölder target on a compact space, the same rate as if the maximal subgroup were known."
rigor: proved
kind: theorem
provenance: published
source: "[[christie2024symmetry]]"
locator: "Theorem 4.5"
assumes: ["[[Nonparametric regression with iid design on a compact space]]", "[[Lipschitz group action and measure condition (Q1)]]", "[[Holder smooth regression function]]", "[[Fixed dimension and smoothness for nonparametric regression]]", "[[Base estimator satisfying the locality and optimality conditions]]", "[[Two-step estimator of the maximal symmetry]]", "[[Squared loss]]"]
independent-of: [architecture, initialization]
about: ["[[Learning unknown symmetries]]"]
review: draft
---

Let $\mathcal{X}$ be compact, let $\mathcal{G}$ be a locally compact Lie group acting smoothly, faithfully and properly with an $\Lambda$-Lipschitz action, and let the data follow the nonparametric regression model with iid design and independent mean-zero noise ([[Nonparametric regression with iid design on a compact space]], [[Lipschitz group action and measure condition (Q1)]]). Let the target $f^\star$ lie in the $(M,\beta)$-Hölder class $\mathcal{F}(M,\beta)$ ([[Holder smooth regression function]]), and let $G_{\max}(f^\star,\mathcal{G})$ be its unique maximal invariant subgroup. Assume the base estimator $f_n$ satisfies condition (E) ([[Base estimator satisfying the locality and optimality conditions]]) and the subgroup orbit dimensions satisfy $\kappa_G\le 2\beta$ ([[Fixed dimension and smoothness for nonparametric regression]]). Set the cover radius
$$\delta_n=\Lambda^{-1}\left(\frac{\psi_n^{\beta,d-\kappa_{\mathcal{G}}}}{2M^2}\right)^{1/(2\min(\beta,1))},$$
where $\psi_n^{\beta,d}:=n^{-2\beta/(2\beta+d)}$, and let $\hat G_\delta$ minimize the empirical squared error over a finite $\delta$-cover of closed connected subgroups as in [[Two-step estimator of the maximal symmetry]]. Then the Best Symmetric Estimator $P_{\rho(\hat G_{\delta_n})}f_n$ achieves
$$\sup_{f^\star\in\mathcal{F}(M,\beta)}\frac{\mathbb{E}\bigl[\lVert P_{\rho(\hat G_{\delta_n})}f_n-f^\star\rVert_{L_2}^2\bigr]}{\psi_n^{\beta,d-\kappa_{G_{\max}(f^\star,\mathcal{G})}}}\le 2\left(1+\sup_{G\in K(\mathcal{G})}C_G\right),$$
where $C_G$ is the constant of the known-symmetry risk bound for subgroup $G$ and $\mathcal{K}(\mathcal{G})$ is the class of closed subgroups of $\mathcal{G}$. Thus the estimator adapts to the unknown maximal symmetry at the rate of the known maximal subgroup, up to the constant $2(1+\sup_G C_G)$.

```quote
#### Theorem 4.5 .

Let $\mathcal{X}$ be a compact space. Let $\delta_{n}=L_{\mathcal{G}}^{-1}\big(\frac{\phi_{n}^{\beta,d-d^{\mathcal{G}}}}{2L^{2}}\big)^{1/2\min(\beta,1)}$. Let $\{G_{i}^{\ell}\}_{i=1}^{k_{\ell}}$ be a finite $\delta$-cover of the totally bounded sets $K_{\ell}(\mathcal{G})\subseteq K(\mathcal{G})$ for $\ell=0,\dots,\dim[x]_{\mathcal{G}}$. Let $\hat{G}_{\delta}$ be the minimiser of $\hat{\mathcal{E}}(f_{n,G})$ over $\cup_{\ell}\{G_{i}^{D}\}$. Then under assumptions (E) and (Q), the Best Symmetric Estimator $S_{\rho(\hat{G}_{\delta_{n}})}f_{n}$ achieves the rate:

$$\sup_{f\in\mathcal{F}(L,\beta)}\frac{\mathbb{E}_{f}\big(\|S_{\rho(\hat{G}_{\delta_{n}})}f_{n}-f\|_{2}^{2}\big)}{\phi_{n}^{\beta,d-d^{G_{\max}(f,\mathcal{G})}}}\leq 2(1+\sup_{G\in K(\mathcal{G})}C_{G})$$

(4.12)

Under many circumstances it is possible to bound $C_{G}$ uniformly over the subgroups in $K(\mathcal{G})$ as in the example below. For this to be true, it is sufficient that $c_{\star}(x)=c$ for all $x\in\mathcal{X}$ and $\mathbb{E}((R_{X}^{[X]_{G}})^{-d^{G}})<A$ for all $G\in K(\mathcal{G})$.
```

> [!notation]
> - $\mathcal{G}$ — the ambient locally compact Lie group of transformations.
> - $M$ — the Hölder radius of the target class; the source writes it `L`.
> - $\beta$ — the Hölder smoothness exponent.
> - $\kappa$ — the dimension of a principal orbit of a subgroup; $\kappa_G$ is its value for a subgroup $G$, written `d^G` in the source.
> - $\psi$ — the rate factor $n^{-2\beta/(2\beta+d)}$, written $\psi_n^{\beta,d}$.
> - $C$ — the constant in the known-symmetry risk bound for a subgroup; $C_G$ is its value for subgroup $G$.
> - $\mathcal{K}$ — the class of closed subgroups of $\mathcal{G}$.
> - $J$ — a candidate closed subgroup of $\mathcal{G}$.
> - $\alpha$ — the exponent $\min(\beta,1)$.
> - $\Delta$ — the Hausdorff distance between subgroups of $\mathcal{G}$.

## Proof

The proof is Section 4.3 of the source. The bias of a partially symmetrized estimator at a candidate subgroup $J$, evaluated at a target invariant under a maximal subgroup $G$, is bounded by $M \Lambda^{\alpha}\Delta(G,J)^\alpha$ with $\alpha=\min(\beta,1)$ (Proposition 4.2). The cover radius $\delta_n$ is chosen so that this bias is negligible compared with the known-symmetry rate, and the empirical risk on an independent sample selects a subgroup within the cover whose risk is comparable to that of the maximal subgroup. The source then writes the risk as the sum of the known-symmetry bound for the selected subgroup and the bias from the Hausdorff distance between the selected subgroup and the maximal one, and notes that the constants $C_G$ can often be bounded uniformly over the subgroup class (for example, for $SO(3)$ on the sphere in Example 4.6). The analogous local rate on a compact subset of a non-compact space is Theorem 4.7.
