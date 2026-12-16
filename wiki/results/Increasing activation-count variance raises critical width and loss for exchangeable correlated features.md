---
type: result
summary: In the toy model of superposition with exchangeable correlated features, increasing the variance of the number of active features raises the critical width and, in full representation, the loss.
rigor: empirical
provenance: published
source: "[[guo2026emergent]]"
locator: "Appendix C.2"
assumes: ["[[Exchangeable correlated features]]", "[[Superposition with a ReLU output model (definition)]]", "[[Squared reconstruction error with equal feature weights]]", "[[Toy model trained by Adam with cosine learning-rate decay]]", "[[Toy model initialized uniformly on the unit sphere with zero bias]]"]
unreported: [target]
review: draft
---

Consider the [[Superposition with a ReLU output model (definition)|toy model of superposition]] trained on [[Exchangeable correlated features|exchangeable correlated features]], with mean active count $\bar k=20$ and the active-count variance $\sigma_k^2$ varied. The source reports that the phase transition from partial to full representation persists over the tested range, that the critical width $m^\star$ increases with the variance $\sigma_k^2$, and that the loss in the full-representation phase grows approximately linearly with $\sigma_k^2$ at small variance and slightly nonlinearly at larger variance. In the partial-representation phase the loss is dominated by unrepresented features and is insensitive to the variance. The source says the qualitative behavior is the same at other mean active counts, though it reports the representative case $\bar k=20$ and restricts the distribution of active counts to a Pólya–Eggenberger urn family.

```quote
We test various $\bar{E}$ and $\sigma_{E}$, with $\sigma_{E}^{2}\leq 200$, and show $\bar{E}=20$ as a representative example; other values of $\bar{E}$ give qualitatively the same results. In the parameter range we test, the phase transition from partial representation to full representation remains valid (Fig. 19). Toy model experiment shows that the critical width $m^{*}$ grows with $\sigma_{E}$. This trend is captured by partial RP approximation (Fig. 20). In the full-representation phase, the loss grows with $\sigma_{E}^{2}$ approximately linearly at small $\sigma_{E}^{2}$, as predicted in Sec. A.4.3; at larger $\sigma_{E}^{2}$, the growth becomes slightly nonlinear (Fig. 21). In the partial-representation phase, since the loss is dominated by unrepresented features, it is insensitive to $\sigma_{E}$.
```

> [!notation]
> - $\bar k$ — the mean number of active features, written `\bar{E}` in the source.
> - $m^\star$ — the critical width at which the transition from partial to full representation occurs.
> - $\bar{E}$ — the source's mean active count, written $\bar k$ in this note.

## Method

The source trains the tied-weight ReLU toy model on inputs with $d=10{,}000$ features, mean active count $\bar k=20$, and active strengths drawn uniformly on $[0,2]$. For each value of the active-count variance $\sigma_k^2$ up to $200$, it draws the active count from a Pólya–Eggenberger urn distribution, selects that many features uniformly and independently assigns strengths, trains the model over a range of widths $m$, and estimates the critical width $m^\star$ from the distribution of representation-vector norms (Figures 19–21). The source reports that the partial random projection approximation reproduces the increase of $m^\star$ with variance and the linear increase of loss at small variance. The paper reports the optimizer (Adam with default PyTorch settings and no weight decay), a cosine decay learning-rate schedule with warm-up, 30,000 training steps, and the initialization of the representation vectors uniformly on the unit sphere with zero bias in Appendix B.

## Remarks

- Exchangeability makes all marginal firing probabilities and all pairwise covariances depend on the active-count distribution only through its mean and variance. The source notes that the probability array of the active count is not determined by its mean and variance, but restricts itself to Pólya–Eggenberger urn distributions and does not compare different distributions with the same mean and variance.
- The source's own limitations section states that it treats correlations only in exchangeable form and mentions non-uniform firing probabilities only at moderate strength; the result therefore does not say how non-exchangeable pairwise correlations or higher-order co-activation laws change feature geometry.
- The source's symbols `E`, `P_E`, `m^*` and `\sigma_E` are written as $k$, $q_k$, $m^\star$ and $\sigma_k$ in this note.
