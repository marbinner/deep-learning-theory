---
type: result
summary: With label-misspecified augmentations, DA-ERM retains a nonvanishing bias term, while DAC with a penalty matched to the misspecification has vanishing excess risk.
rigor: proved
kind: theorem
provenance: published
source: "[[yang2022sample]]"
locator: "Theorem 2"
assumes: ["[[Linear regression (definition)]]", "[[Gaussian label noise]]"]
independent-of: [initialization, algorithm, regime]
about: ["[[Data augmentation theory]]"]
models: ["[[Linear regression]]"]
review: draft
---

Consider fixed-design linear regression with $n$ original samples and $\alpha$ augmentations per sample, where the augmented features $\widetilde{\mathcal A}(X)$ need not preserve the labels. Let $\Delta=\widetilde{\mathcal A}(X)-\widetilde M X$, let $d_{\mathrm{aug}}=\operatorname{rank}(\Delta)$, and let $\mathbf P_\Delta$ be the orthogonal projector onto the row space of $\Delta$. DAC uses the finite penalty

$$\frac{\lambda}{(1+\alpha)n}\lVert(\widetilde{\mathcal A}(X)-\widetilde M X)\theta\rVert_2^2,$$

while DA-ERM minimizes the squared error on all augmented inputs with their retained labels. At the source's optimal penalty, DAC's excess risk is bounded by a variance term plus a cross-term involving $\lVert\mathbf P_\Delta\theta^\star\rVert_{\mathrm{gram},\Delta}^{2}$, whereas DA-ERM's excess risk is at least

$$\frac{\sigma^2d}{nc_Xc_S}+\lVert\mathbf P_\Delta\theta^\star\rVert_{\mathrm{gram},\widetilde{\Delta}}^{2}.$$

As $n\to\infty$, DAC with a penalty matched to the misspecification has vanishing excess risk, while DA-ERM keeps the positive bias $\lVert\mathbf P_\Delta\theta^\star\rVert_{\mathrm{gram},\widetilde{\Delta}}^{2}$.

```quote
Theorem 2. Learning with DAC regularization (Equation 4), we have that $\mathbb{E}_{\bm{\epsilon}}\left[L(\widehat{\bm{\theta}}^{dac})-L\left(\bm{\theta}^{*}\right)\right]\leq\frac{\sigma^{2}\left(d-d_{\textit{aug}}\right)}{N}+\left\|\mathbf{P}_{\bm{\Delta}}\bm{\theta}^{*}\right\|_{\mathbf{\Sigma}_{\bm{\Delta}}}\sqrt{\frac{\sigma^{2}}{N}\mathop{\mathrm{tr}}\left(\mathbf{\Sigma}_{\mathbf{X}}\mathbf{\Sigma}_{\bm{\Delta}}^{\dagger}\right)}$ at the optimal $\lambda$, [...] while learning with DA-ERM (Equation 3), $\mathbb{E}_{\bm{\epsilon}}\left[L(\widehat{\bm{\theta}}^{da-erm})-L\left(\bm{\theta}^{*}\right)\right]\geq\frac{\sigma^{2}d}{Nc_{X}c_{S}}+\left\|\mathbf{P}_{\bm{\Delta}}\bm{\theta}^{*}\right\|_{\mathbf{\Sigma}_{\widetilde{\bm{\Delta}}}}^{2}$.
```

> [!notation]
> - $\theta^\star$ — the true coefficient vector.
> - $\widehat\theta_{\mathrm{dac}}$ — the estimator learned with DAC regularization.
> - $\widehat\theta_{\mathrm{da\text{-}erm}}$ — the estimator found by empirical risk minimization on the augmented data.
> - $\mathcal{E}(\theta)$ — the fixed-design excess-risk criterion; the source writes `L` for it.
> - $\alpha$ — the number of augmented copies generated for each original sample.
> - $\widetilde{\mathcal A}(X)$ — the matrix of all original and augmented inputs.
> - $\widetilde M$ — the matrix that repeats each original label across its augmented copies.
> - $\Delta$ — the difference between augmented features and repeated original features.
> - $\mathbf P_\Delta$ — the orthogonal projector onto the row space of $\Delta$.
> - $d_{\mathrm{aug}}$ — the number of input dimensions perturbed by the augmentation.
> - $\mathrm{gram}$ — a scaled Gram matrix used as a norm in the displayed bounds: $\mathrm{gram}_\Delta$ is that of $\Delta$, and $\mathrm{gram}_{\widetilde{\Delta}}$ that of the reweighted augmentation difference.
> - $c_X,c_S$ — distortion constants comparing the augmented and original design covariances.

## Proof

[[yang2022sample]], Theorem 2 and Appendix A.2. The proof separates the component of the true coefficient vector affected by the augmentation from the invariant component and compares the resulting constrained and unconstrained least squares estimators.

## Remarks

- This result relaxes [[Label-invariant augmentation]]; the augmentation may change the label relation, and the comparison uses a finite consistency penalty rather than an exact constraint.
- The source's bias statement is about the retained-label DA-ERM objective: its augmented labels have a different expectation from the augmented features times the true coefficient vector.
- The claim is for the fixed-design linear model and the source's distortion conditions, not for arbitrary neural networks or arbitrary misspecification.