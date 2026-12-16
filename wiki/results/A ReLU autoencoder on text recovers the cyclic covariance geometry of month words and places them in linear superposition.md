---
type: result
summary: In a ReLU autoencoder on WikiText bag-of-words data, the twelve month words inherit a circular geometry from their covariance and pass a linear-decoder test of linear superposition.
rigor: empirical
provenance: published
source: "[[prieto2026from]]"
locator: "Section 4 and Figure 4"
assumes: ["[[Squared reconstruction error of a tied-weight autoencoder]]", "[[Bag-of-words superposition data]]", "[[Tied-weight autoencoder]]"]
unreported: [target, initialization, algorithm]
shows: ["[[Linear superposition]]"]
quantity: ["[[Per-feature coefficient of determination]]"]
models: ["[[Toy model of superposition]]"]
review: draft
---

Consider the twelve features of [[Bag-of-words superposition data|WikiText bag-of-words data]] corresponding to the months of the year, and a tied-weight ReLU autoencoder with encoder $E$ and bottleneck $m=1000$. The empirical correlation matrix of the month features is cyclic: January co-occurs more with February and December than with August. Principal component analysis of the 12-dimensional month data produces a circle in the top two components, and principal component analysis of the 12 learned encoder columns recovers the same circular geometry. The non-linear model therefore displays the geometry that a linear autoencoder would inherit from the covariance.

To test whether the month features are in linear superposition, the source trains a linear decoder $\psi_{\mathrm{lin}}$ from the learned latent space to reconstruct the month inputs. It reports a [[Per-feature coefficient of determination|per-feature coefficient of determination]] $\rho_j^2(E,\psi_{\mathrm{lin}})$ of $0.98\pm0.00015$, with no two month directions orthogonal. By the definition of [[Linear superposition|linear superposition]], the month features are therefore represented in linear superposition. Seasonal words such as Christmas and summer align with the months with which they co-occur, so the source reads their interference as reflective of shared data structure.

```quote
Consider the features corresponding to the twelve months of the year. In Figure 4(a), we show that these features exhibit cyclic correlations in WikiText: for example, January co-occurs more often with February and December than with August. This covariance structure drives the leading principal components of the month activations, producing a circle in the 2D PCA plot in Figure 4(b). Notably, the learned latent representations exhibit the same geometry (Figure 4(c)). For a fully linear AE, this would be expected, since its weights span the PCA subspace (Baldi and Hornik, 1989) (see Appendix D). The fact that our non-linear AE displays the same structure supports the presence of linear superposition within a non-linear model. [...] To verify that the month features are in linear superposition, we train a linear decoder (without a ReLU) to reconstruct their inputs. We obtain $R^{2}_{i}(\mathbf{W}_{\text{months}},\psi_{\text{lin}})=0.98\pm0.00015$, with none of the months orthogonal to one another. By Definition 2, the month features are therefore represented in linear superposition.
```

> [!notation]
> - $E$ — the encoder matrix of the autoencoder.
> - $\rho_j^2$ — the per-feature coefficient of determination of feature $j$.
> - $\psi_{\mathrm{lin}}$ — the linear decoder trained on the month features.
> - $\mathbf{W}$ — the source's encoder matrix, written $E$ in this note.
> - $\psi_{\text{lin}}$ — the source's linear decoder, written $\psi_{\mathrm{lin}}$ in this note.

## Method

The source computes the empirical Pearson correlation matrix of the twelve month words in WikiText-BOWS, projects the 12-dimensional month data and the 12 columns of the encoder of a ReLU autoencoder with $V=10{,}000$ and $m=1000$ onto their top two principal components, and compares the two plots (Figure 4). It then trains a linear decoder from the latent space to reconstruct the month inputs and reports $\rho_j^2=0.98\pm0.00015$ with no orthogonal pairs among the twelve months. The passage does not specify the optimizer, initialization or whether weight decay was used for this model.

## Remarks

- The source writes its coefficient of determination as `R^{2}_{i}`; this note writes it $\rho_j^2$.
- The source also reports the qualitative seasonal-word interference for Christmas and summer (Figure 4(d) and Appendix C), and says the interference from December contributes to reconstructing Christmas when both are present while the months together cancel on inputs without Christmas.
- The test measures linear recoverability of the month features from the latent state; it does not prove that all features of the model are in linear superposition. The source reports a mix of linear and non-linear cases elsewhere in the same section.
