---
type: assumption
summary: The embeddings of the two modalities lie in parallel hyperplanes of the shared space, offset by a gap parameter, as the empirical studies of inter- and intra-modality variance find.
axis: architecture
source: "[[yaras2026explaining]]"
locator: "Section 2"
review: draft
---

The representations of each modality are parallel: the embedding matrix of one modality is replaced by $\tilde{E}_{\mathrm{X}} = [\sqrt{1-\gamma^2}\,E_{\mathrm{X}} \;\; \gamma\,\mathbf{1}_n]$ and that of the other by $\tilde{E}_{\mathrm{Y}} = [\sqrt{1-\gamma^2}\,E_{\mathrm{Y}} \;\; -\gamma\,\mathbf{1}_n]$, for a gap parameter $\gamma \in [-1, 1]$, so that the two modalities occupy parallel hyperplanes of the shared embedding space, offset by $2\gamma$ along the all-ones direction.

> [!notation]
> - $E_{\mathrm{X}}$, $E_{\mathrm{Y}}$ — the $\ell_2$-normalized embedding matrices of the two modalities: the source writes them `{\bm{H}}_{X}`, `{\bm{H}}_{Y}`.
> - $\tilde{E}_{\mathrm{X}}$, $\tilde{E}_{\mathrm{Y}}$ — the reparameterized embedding matrices with the parallel constraint.
> - $\gamma$ — the gap parameter: the offset of the parallel hyperplanes, with $\gamma_{\mathrm{X}} = \gamma$ and $\gamma_{\mathrm{Y}} = -\gamma$.
> - $\Delta$ — the modality gap: the distance between the centers of the two modalities in the shared embedding space, which under this assumption satisfies $\Delta \geq 2\gamma$.

```quote
Motivated by recent empirical studies (Zhang et al., 2022), in this work we assume that the representations of each modality are parallel. Specifically, Zhang et al. (2022) has empirically discovered that inter-modality variance and intra-modality variance are found to be orthogonal. [...] For simplicity, we assume that $\gamma_{X}=\gamma$ and $\gamma_{Y}=-\gamma$ for some $\gamma\in[-1,1]$.
```

## Remarks

- The assumption is motivated by the empirical finding that inter-modality and intra-modality variance are orthogonal (Section 2, citing Zhang et al. 2022).
- The source says the constraint can be broken to mitigate the modality gap, which it uses as a mitigation strategy by swapping features between modalities (Section 4).
- Under this reparameterization the modality gap satisfies $\Delta \geq 2\gamma$, which the source uses to simplify the analysis of Section 3.