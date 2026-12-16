---
type: result
kind: theorem
summary: For representations linear in fixed features, downstream error is bounded by a term proportional to the smallest augmentation inconsistency plus the spectral sub-optimality of the representation.
rigor: proved
provenance: published
source: "[[saunshi2022understanding]]"
locator: "Theorem 4.5"
assumes: ["[[Finite input and label spaces]]", "[[Representations linear in fixed features]]", "[[Population spectral contrastive loss]]"]
independent-of: [initialization, algorithm, regime]
about: ["[[Contrastive learning theory]]"]
review: draft
---

Let the input and augmentation sets be finite, let labels be binary, and let $\mathcal{F}_{\psi}$ be a class of [[Representations linear in fixed features]] with $D$ features and output dimension $r$. Let $\lambda_1,\dots,\lambda_D$ be the eigenvalues, in increasing order, of the normalized Laplacian $I_D-\Sigma(\psi)^{-1/2}\Sigma(\psi_{\mathcal{A}})\Sigma(\psi)^{-1/2}$ of the augmentation graph defined by $\psi$, and let $L_{\mathrm{spec}}$ be the [[Population spectral contrastive loss]]. For every $k\in[r]$ and every $f\in\mathcal{F}_{\psi}$,

$$L_{\mathrm{clf}}(f;y)\leq\frac{\min_{g\in\{\pm 1\}^{\mathcal{X}}}4\left(2\Delta_{\mathcal{A}}(g,y)+\sqrt{L_{\mathrm{reg}}(\psi;g)}\right)}{\lambda_{k+1}}+\frac{2k\left(L_{\mathrm{spec}}(f)-\inf_{f^\star\in\mathcal{F}_{\psi}}L_{\mathrm{spec}}(f^\star)\right)}{(1-\lambda_{k})(\lambda_{r+1}-\lambda_{k})^2},$$

where $L_{\mathrm{clf}}$ is the downstream linear-classifier error on original inputs, $\Delta_{\mathcal{A}}$ is the [[Augmentation inconsistency]], and $L_{\mathrm{reg}}(\psi;g)$ is the regression loss of the fixed features $\psi$ on the augmentation labeling $g$ (Definition 4.3 of the source).

```quote
Let $\lambda_{1},\cdots,\lambda_{D}$ be the eigenvalues of $I_{D}-\Sigma(\psi)^{-\frac{1}{2}}\Sigma(\psi_{{\mathcal{A}}})\Sigma(\psi)^{-\frac{1}{2}}$ in increasing order.
Then for every $d^{\prime}\in[d]$, a representation $f\in{\mathcal{F}}_{\psi}$ will satisfy

$\displaystyle L_{\textrm{clf}}(f;{\bar{y}^{\star}})\leq\frac{\min\limits_{g\in\{\pm 1\}^{{{\mathcal{X}}}}}4\left(2\Delta_{{\mathcal{A}}}(g,{\bar{y}^{\star}})+\sqrt{L_{\text{reg}}(\psi;g)}\right)}{\lambda_{d^{\prime}+1}}+\frac{2d^{\prime}(L_{\text{spec}}(f)-\inf\limits_{f^{\star}\in{\mathcal{F}}_{\psi}}L_{\text{spec}}(f^{\star}))}{(1-\lambda_{d^{\prime}})(\lambda_{d+1}-\lambda_{d^{\prime}})^{2}}.$
```

> [!notation]
> - $g$ — a labeling function on augmented views taking values in $\{\pm 1\}$.
> - $\Delta_{\mathcal{A}}(g,y)$ — the [[Augmentation inconsistency]].
> - $L_{\mathrm{clf}}(f;y)$ — the smallest downstream classification error of a linear classifier on the representation $f$.
> - $L_{\mathrm{spec}}$ — the [[Population spectral contrastive loss]].
> - $L_{\mathrm{reg}}(\psi;g)$ — the regression loss of the fixed features $\psi$ on a labeling $g$ of augmentations, $\inf_{w\in\mathbb{R}^{d}}\mathbb{E}_{x}(w^\top\psi(x)-g(x))^2$ in the source.
> - $\lambda_1,\dots,\lambda_D$ — the eigenvalues, in increasing order, of the normalized Laplacian of the augmentation graph on the fixed features.
> - $\psi$ — the fixed feature map on augmented views; the source writes it `\phi`.
> - $D$ — the number of fixed features.
> - $r$ — the output dimension of the representation; the source writes `d`.

## Proof

The source proves the bound in Appendix B of [[saunshi2022understanding]], by comparing the downstream linear classifier with the best labeling $g$ on augmentations, controlling their disagreement through the inconsistency term, and bounding the approximation error of the top eigenfunctions by the spectral sub-optimality of $f$.

## Remarks

- The inconsistency is minimized over all binary labelings $g$ of augmentations, so the bound separates the part of the error caused by augmentations changing or obscuring the class from the part caused by the representation class and the contrastive loss.
- When $\psi$ is full rank, $L_{\mathrm{reg}}=0$, the eigenvalues become those of the population augmentation graph, and the minimum inconsistency is at most the error of the best classifier that predicts the original label from an augmentation; the bound recovers a HaoChen-type guarantee (Section 4.3 of the source).
- The theorem is a bound on a representation linear in fixed features at the population level; the source extends the analysis to finite samples in the appendix and notes that the eigenvalues and function-class terms depend on the choice of $\psi$.
