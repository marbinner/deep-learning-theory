---
type: result
summary: "For all three agnostic reward models, the features maximizing expected regularized return are the top eigenvectors of the weighted advantage kernel, up to inverse-temperature-squared error."
rigor: proved
kind: corollary
provenance: published
source: "[[ollivier2025which]]"
locator: "Section 5, Corollary 9, Equation (27)"
assumes: ["[[Discounted Markov decision process]]", "[[All stationary policies]]", "[[Agnostic downstream reward models]]"]
independent-of: [data, initialization, objective, algorithm, regime]
about: ["[[Generalization across reward functions]]"]
uses: ["[[Regularized successor features]]", "[[Advantage kernel]]"]
proof-uses: ["[[Expected regularized return of successor features depends on a trace term]]"]
review: draft
---

Let $M$ be a finite [[Discounted Markov decision process]] with reference policy $g_0$, stationary state-action distribution $\nu$ and temperature $T$. Let $\mathcal{A}_{g_0}$ be the [[Advantage kernel]] of $g_0$ and let $D_\nu$ be the diagonal matrix of the stationary probabilities. For any of the three [[Agnostic downstream reward models]], the features that bring maximal [[Expected regularized return of successor features depends on a trace term|expected regularized return]] up to $O(1/T^2)$ are the $m$ largest eigenvectors of $D_\nu^{-1}\mathcal{A}_{g_0}$, equivalently the $m$ largest extremal directions of $x^\top\mathcal{A}_{g_0}x/\lVert x\rVert_{L^2(\nu)}^2$. For those features,

$$\operatorname{tr}\!\left(\Xi^\top\mathcal{A}_{g_0}\Xi\right)=\sum_{i=1}^m\kappa_i,$$

where $\kappa_1,\dots,\kappa_m$ are the $m$ largest eigenvalues of $D_\nu^{-1}\mathcal{A}_{g_0}$.

```quote
#### Corollary 9 (Optimal features for regularized successor features).

For any of the three reward models of Section 3, the
features $\varphi$ that bring maximal regularized return up to $O(1/T^{2})$ are
the largest $d$ eigenvectors of $\grave{\rho}^{-1}\mathcal{A}_{\pi_{0}}$, or equivalently
the
largest $d$ extremal directions of
$x^{\!\top}\!\mathcal{A}_{\pi_{0}}x/\left\lVert x\right\rVert^{2}_{L^{2}(\rho)}$.
In that case we have

$$\Tr(\varphi^{\!\top}\!\mathcal{A}_{\pi_{0}}\varphi)=\sum_{i=1}^{d}\lambda_{i}$$

(27)

where $\lambda_{1},\ldots,\lambda_{d}$ are the largest $d$ eigenvalues of
$\grave{\rho}^{-1}\mathcal{A}_{\pi_{0}}$. 77
7

The operator $\grave{\rho}^{-1}\mathcal{A}_{\pi_{0}}$ is
self-adjoint in $L^{2}(\rho)$, so it is diagonalizable. Its eigenvalues are
the same as those of the symmetric matrix $\grave{\rho}^{-1/2}\mathcal{A}_{\pi_{0}}\grave{\rho}^{-1/2}$.
```

> [!notation]
> - $g_0$ — the fixed reference policy.
> - $\nu$ — the stationary state-action distribution of $g_0$.
> - $D_\nu$ — the diagonal matrix whose entries are the probabilities of $\nu$.
> - $T$ — the KL temperature.
> - $\mathcal{A}_{g_0}$ — the advantage kernel of $g_0$.
> - $\Xi$ — the design matrix whose rows are the feature vectors.
> - $\kappa_i$ — the $i$-th largest eigenvalue of $D_\nu^{-1}\mathcal{A}_{g_0}$.

## Proof

By [[Expected regularized return of successor features depends on a trace term]], the leading feature-dependent gain for each of the three reward models is maximized by maximizing $\operatorname{tr}(\Xi^\top\mathcal{A}_{g_0}\Xi)$ over $L^2(\nu)$-orthonormal columns. The source applies the Ky Fan variational characterization of the trace of a self-adjoint operator to show that the maximizer consists of the top $m$ eigenfunctions of $D_\nu^{-1}\mathcal{A}_{g_0}$, with trace equal to the sum of the top $m$ eigenvalues.

## Remarks

- The source writes the features as `\varphi`, the stationary state-action distribution as `\rho`, the reference policy as `\pi_0` and the eigenvalues as `\lambda_i`; this note writes $\xi$, $\nu$, $g_0$ and $\kappa_i$, because $\varphi$ is the wiki's activation function, $\pi$ is the circle constant and $\lambda$ is the penalty strength.
- The result characterizes the features up to the $O(1/T^2)$ expansion of the large-$T$ regime and gives no algorithm for learning them; the source notes that successor features only project rewards onto a linear subspace of features.
- The source adds that the operator $D_\nu^{-1}\mathcal{A}_{g_0}$ is self-adjoint in $L^2(\nu)$ and has the same eigenvalues as the symmetric matrix $D_\nu^{-1/2}\mathcal{A}_{g_0}D_\nu^{-1/2}$.
