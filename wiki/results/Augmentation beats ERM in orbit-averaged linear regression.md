---
type: result
summary: In linear regression with a linear group action, the augmentation-distribution estimator has risk no larger than ERM under orthogonal action, and much smaller risk for permutations with an orthogonal design.
rigor: proved
kind: proposition
provenance: published
source: "[[chen2020group]]"
locator: "Proposition 14"
assumes: ["[[Exact invariance in distribution]]", "[[Linear regression (definition)]]"]
independent-of: [target, initialization, regime]
about: ["[[Data augmentation theory]]"]
models: ["[[Linear regression]]"]
review: draft
---

Consider least squares regression with a group $G$ acting linearly on the inputs and leaving the target invariant, so that the regression function is constant on each orbit. Let $\widehat\beta_{\mathrm{ERM}}$ be ordinary least squares, $\widehat\beta_{\mathrm{aDIST}}$ the average over $g\sim\mathbb{Q}$ of the least squares estimator computed on transformed inputs, and $\widehat\beta_{\mathrm{cERM}}$ the least squares estimator constrained to the invariant parameter subspace. If the action is orthogonal, then the mean squared error of the augmentation-distribution estimator is no larger than that of ERM. For the full permutation group and an orthogonal design $X^\top X=I_p$, the two augmented estimators have risk $\gamma^2$, while ERM has risk $p\gamma^2$.

```quote
Proposition 14 (Comparison between ERM, aDIST and cERM in linear regression). Let the action of $G$ be linear. [...] If $G$ acts orthogonally, then $r_{\textnormal{aDIST}}\leq{{r}_{\textnormal{ERM}}}$. [...] Furthermore, if $X$ is an orthogonal design so that $X^{\top}X=I_{p}$, we have ${{r}_{\textnormal{ERM}}}=p\gamma^{2},\qquad r_{\textnormal{aDIST}}={{r}_{\textnormal{cERM}}}=\gamma^{2}.$
```

> [!notation]
> - $\widehat\beta_{\mathrm{ERM}}$ — the ordinary least squares estimator.
> - $\widehat\beta_{\mathrm{aDIST}}$ — the estimator obtained by averaging the least squares estimator over transformed inputs.
> - $\widehat\beta_{\mathrm{cERM}}$ — the least squares estimator constrained to parameters invariant under $G$.
> - $r_{\mathrm{ERM}}$, $r_{\mathrm{aDIST}}$, $r_{\mathrm{cERM}}$ — the mean squared errors of the three estimators.
> - $\gamma$ — the standard deviation of additive regression noise.
> - $g$ — a transformation drawn from the augmentation distribution.
> - $G$ — the group of transformations applied by augmentation.
> - $\mathbb{Q}$ — the distribution from which each transformation is drawn.

## Proof

[[chen2020group]], Proposition 14 and Appendix A.9. The proof expresses the three risks through the eigenvalues and eigenvectors of $X^\top X$ and, for the permutation group, evaluates the orbit average at $X^\top X=I_p$.

## Remarks

- The comparison is for the exact-invariance linear-regression setting of the source, not for arbitrary image augmentations.
- The general orthogonal-action statement is an inequality; the exact $p$-to-$1$ comparison is the special permutation-group case.
- The source notes that constrained ERM can sometimes be more efficient than the augmentation-distribution estimator, so the proposition does not rank every invariant estimator in every setting.