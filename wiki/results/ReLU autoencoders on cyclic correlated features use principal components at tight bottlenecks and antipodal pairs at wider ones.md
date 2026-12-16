---
type: result
summary: On twelve binary features with cyclic covariance, a tied-weight ReLU autoencoder recovers the circular principal-component geometry at very tight bottlenecks and switches to antipodal pairs at wider bottlenecks.
rigor: empirical
provenance: published
source: "[[prieto2026from]]"
locator: "Section 3.2 and Figure 2"
assumes: ["[[Squared reconstruction error of a tied-weight autoencoder]]", "[[Synthetic months data]]", "[[Tied-weight autoencoder]]"]
unreported: [target, initialization, algorithm]
shows: ["[[Linear superposition]]", "[[Non-linear superposition]]"]
models: ["[[Toy model of superposition]]"]
review: draft
---

Consider a [[Tied-weight autoencoder]] with a rectified output activation trained on [[Synthetic months data|synthetic months data]]: $d=12$ binary features with a cyclic covariance, with bottleneck width $m$ varied. A tied linear autoencoder without the rectification learns the orthogonal projection onto the top $m$ principal components of the data covariance. The experiment reports two regimes for the rectified model:

- For a very tight bottleneck ($m<6$), the ReLU autoencoder recovers the circular structure dictated by the top principal components. The source calls this a non-linear autoencoder exploiting [[Linear superposition|linear superposition]].
- For wider bottlenecks ($6\le m\le 10$), the ReLU autoencoder leaves the circular principal-component geometry and represents features as antipodal pairs, activating one feature negatively against its opposite partner so that the ReLU removes negative interference. The source calls this an instance of [[Non-linear superposition|non-linear superposition]].
- At $m=12$, the latent size equals the number of features, the weights become orthogonal, and no superposition remains.

The source's Figure 2 displays the learned weight inner-product matrices $W^\top W$ at convergence for the linear and ReLU autoencoders over the widths $m$; when $m$ reaches the feature count $12$, the weights approach the identity and the circular structure disappears.

```quote
We start our empirical analysis with a simplified setting where two AEs of latent dimension $m$ with and without a ReLU in the decoder are trained on 12 dimensional data with a cyclic covariance structure (Figure 2 left). [...] When the bottleneck is very tight ($m\ll d$), the ReLU AE recovers the circular structure dictated by the top principal components Figure 2 (bottom row, ReLU, $m<6$). These are examples of a non-linear AE leveraging linear superposition. [...] Figure 2 (bottom row, ReLU, $m\geq 6$) shows that as $m$ increases, the ReLU AE abandons the circular PCA structure and instead represents features as antipodal pairs. [...] As the latent size approaches the input size, the autoencoder weights converge to the identity, representing each feature orthogonally for a perfect reconstruction. As these models ($m=12$) approach a perfect reconstruction of the data, the circular covariance structure is no longer reflected in the weights, and any notion of superposition is lost.
```

> [!notation]
> - $\mathbf{W}$ — the source's encoder matrix, written $E$ in this note.

## Method

The source trains tied-weight linear and ReLU autoencoders on the 12-dimensional synthetic months dataset of Appendix A, varies the latent width $m$, and plots the feature-direction Gram matrix $\mathbf{W}^\top\mathbf{W}$ at convergence in Figure 2. It reports that the linear baseline spans the top-$m$ principal subspace for every width, while the ReLU model follows the circular principal-component geometry for $m<6$, uses antipodal pairs for $6\le m\le 10$ and approaches orthogonal storage as $m\to 12$. The source's appendix gives the data-generation procedure but does not state the optimizer, initialization or number of training steps for this experiment.

## Remarks

- The result is empirical and for one synthetic cyclic covariance. The source reports analogous plots for figure-eight and spherical covariance structures in Appendix H.
- The switch between the two geometries with $m$ shows that a single covariance law can be followed by linear superposition in one width range and non-linear superposition in another; the source does not test different higher-order feature laws at fixed covariance.
- The source writes the encoder as `W`; in this note's [[Tied-weight autoencoder]] notation it is $E$ and the Gram matrix is $E^\top E$.
