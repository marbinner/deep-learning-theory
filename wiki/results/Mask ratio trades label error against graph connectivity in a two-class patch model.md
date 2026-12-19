---
type: result
kind: theorem
summary: "In a two-class patch model with few shared patches, increasing the mask ratio above one half raises the label error, lowers the residual eigenvalues, and makes the downstream bound decrease then increase."
rigor: proved
provenance: published
source: "[[zhang2026theoretical]]"
locator: "Theorem 11"
assumes: ["[[Two-class patch model with shared patches]]", "[[Shared-patch fraction small relative to the number of positions]]", "[[Mask ratio at least one half]]"]
independent-of: [initialization, algorithm]
about: ["[[Masked prediction theory]]", "[[Masking rate and latent structure]]"]
review: draft
---

Consider the [[Two-class patch model with shared patches]] with [[Shared-patch fraction small relative to the number of positions]] and a mask ratio satisfying [[Mask ratio at least one half]]. Then, as the mask ratio increases, the label error of the model increases monotonically, the sum of squared residual eigenvalues of the mask-induced augmentation graph decreases monotonically, and the downstream classification error bound of Theorem 9 of [[zhang2026theoretical]] for the ensemble mean classifier first decreases and then increases. The bound attains its minimum at a mask ratio strictly between one half and one.

```quote
#### Theorem 11 .

Let $r=\frac{M}{N+M}$ be the ratio of shared patches in each class, and $\rho$ the mask ratio satisfying $0<\rho<1$. When $r^{K}<\frac{1}{12}$ and $0.5\leq\rho\leq 1$, with a larger mask ratio, the label error ($\alpha$) increases monotonically, the residual eigenvalues ($\sum\lambda_{i}^{2}$) decrease monotonically, and the downstream error bound decreases first and then increases. Besides, the upper bound for $\operatorname{Pr}(y(\bar{x})\neq p_{f}^{\prime}(\bar{x}))$ achieves its minimum value when $0.5<\rho<1$.
```

> [!notation]
> - $\rho$ — the mask ratio: the fraction of patch positions placed in the masked view.
> - $\zeta$ — the label error: the probability that the class of an unmasked view differs from the class of the original input; the source writes `\alpha`.
> - $r$ — the shared-patch ratio $M/(N+M)$.
> - $T$ — the number of patch positions; the source writes `K`.

## Proof

The source proves the theorem in Appendix B.4 of [[zhang2026theoretical]] by explicitly constructing the mask-induced augmentation graph for the two-class patch model and computing how the label error, the residual eigenvalues and the downstream bound of Theorem 9 depend on the mask ratio.

## Remarks

- The trade-off is between two quantities in the downstream bound of Theorem 9 of [[zhang2026theoretical]]: a larger mask ratio makes different views more similar, which improves graph connectivity and lowers the residual eigenvalues, but eventually makes views from different classes overlap, which raises the label error.
- The theorem proves a minimum strictly between one half and one; the source notes that the local minimum for mask ratios below one half does not achieve a lower value of the bound (Section 6.2 of [[zhang2026theoretical]]).
- The source's empirical estimate on ImageNet-100, using a VQ-VAE patch graph and a fixed weighted sum of the normalized residual eigenvalue energy and the label error, puts the minimum near a mask ratio of 0.8, close to the 0.75 used by MAE (Section 6.3 of [[zhang2026theoretical]]).
- On [[Masking rate and latent structure]]: this note's own reading of where the theorem stands on the open problem, and not a claim of [[zhang2026theoretical]], which never addresses a question about inferring global latent structure. What Theorem 11 proves is that in the two-class patch model with $r$ raised to the power $T$ below one twelfth and $\rho \ge 1/2$, raising $\rho$ raises the label error $\zeta$ monotonically and lowers the sum of squared residual eigenvalues $\sum_{i}\lambda_i^2$ of the mask-induced augmentation graph monotonically, and that the downstream bound of Theorem 9 is minimized strictly between one half and one. On the open problem the masking ratio is one of the three controls the question names, and in this setting it is the only one computed in closed form: the remark already above states the trade-off the source proves, that a larger mask ratio improves graph connectivity but eventually makes views from different classes overlap. The setting is a discrete two-class patch model with $T$ positions whose classes overlap only through shared patches, so it says nothing about the size of the masked units or about the diversity of masks across presentations.
