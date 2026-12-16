---
type: assumption
summary: The margin between matched and mismatched pairs stays bounded below by a positive constant throughout training.
axis: objective
source: "[[yaras2026explaining]]"
locator: "Theorem 3.2"
review: draft
---

The margin $\alpha(Z) = \min_{i \neq j} (Z_{ii} - Z_{ij}) \wedge (Z_{jj} - Z_{ij})$ of the cross-correlation matrix $Z = E_{\mathrm{X}} E_{\mathrm{Y}}^\top$ of the two modalities' embeddings satisfies $\alpha(Z(t)) \geq \overline{\alpha}$ for all $t \geq 0$, for some constant $\overline{\alpha} > 0$: every matched pair is closer in the embedding space than every mismatched pair, by a margin of at least $\overline{\alpha}$.

> [!notation]
> - $\alpha(Z)$ — the margin: the minimum over $i \neq j$ of the gap between the matched inner product $Z_{ii}$ and the mismatched ones $Z_{ij}$, in both directions.
> - $Z$ — the cross-correlation matrix $E_{\mathrm{X}} E_{\mathrm{Y}}^\top$ of the two modalities' embeddings, with $E_{\mathrm{X}}$, $E_{\mathrm{Y}}$ the $\ell_2$-normalized embedding matrices of the two modalities.
> - $E_{\mathrm{X}}$, $E_{\mathrm{Y}}$ — the $\ell_2$-normalized embedding matrices of the two modalities.
> - $\overline{\alpha}$ — the positive constant lower bound on the margin.

```quote
assume that the margin satisfies $\alpha({\bm{Z}}(t))\geq\overline{\alpha}$ for all $t\geq 0$ for some $\overline{\alpha}>0$.
```

## Remarks

- The margin is a property of a trained, matched configuration: a positive margin means every matched pair is the closest pair in the embedding space. The source says the assumption "can be relaxed in practice", since the bound's conclusion is verified in experiments with many mismatched pairs (Section 3.1).
- The wiki's reading is that the assumption is what makes the lower bound of [[The modality gap of a contrastive model with learnable temperature closes at most as fast as one over the log squared]] a statement about a configuration that has already matched its pairs, not about the fraction of mismatched pairs during training.