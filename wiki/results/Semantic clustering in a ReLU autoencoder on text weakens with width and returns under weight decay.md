---
type: result
summary: In a ReLU autoencoder trained on WikiText bag-of-words vectors, word embeddings form semantic clusters at a tight bottleneck, the clustering weakens with width, and it returns when weight decay is used.
rigor: empirical
provenance: published
source: "[[prieto2026from]]"
locator: "Section 4 and Figure 3"
assumes: ["[[Squared reconstruction error of a tied-weight autoencoder]]", "[[Bag-of-words superposition data]]", "[[Tied-weight autoencoder]]"]
unreported: [target, initialization, algorithm]
models: ["[[Toy model of superposition]]"]
review: draft
---

A [[Tied-weight autoencoder]] with rectified output was trained on [[Bag-of-words superposition data|WikiText bag-of-words data]] with vocabulary size $V=10{,}000$, context size $c=20$, and varying bottleneck width $m$. In a two-dimensional UMAP projection of the columns of the encoder, the model with strong compression ($m=200$) shows distinct clusters corresponding to semantic categories such as verbs, proper names and sports. The clustering weakens when the width increases to $m=800$, and reappears at $m=800$ when [[Weight decay (definition)|weight decay]] with value $4$ is used in training. The source interprets the clustering as a consequence of constructive interference under compression and notes that this matches semantic cluster structure observed in language models trained with weight decay.

```quote
In Figure 3 we show UMAP (McInnes et al., 2018) projections of the word embeddings (columns of $\mathbf{W}$) learned by a ReLU AE trained on WikiText-BOWS ($V=10{,}000$) with varying latent dimensions $m$. In panel (a), where compression is strong ($m=200$), we observe distinct clusters corresponding to semantic categories (e.g. verbs, proper names, sports). This clustering weakens as the latent size increases to $m=800$ (Figure 3(c)), but reappears when weight decay is introduced (Figure 3(d)). These results suggest that semantic clustering can arise as a consequence of constructive interference under compression, and help explain why similar structure is observed in language models trained with weight decay.
```

## Method

The source builds WikiText-103 bag-of-words data with $V=10{,}000$ words and context size $c=20$, trains tied-weight ReLU autoencoders at several latent widths $m$ (including $200$, $400$ and $800$) with and without weight decay (reported value $4$), and renders UMAP projections of the word-embedding columns of the encoder coloured by semantic categories. Category labels were obtained by an LLM split of the top 4000 words and then inspected and refined by hand (Appendix A). The source's appendix reports a cosine learning-rate schedule with starting learning rate $10^{-3}$, $20$ epochs and batch size $1024$ for the WikiText experiments; it does not report the optimizer or initialization.

## Remarks

- The clustering evidence is a qualitative UMAP projection; the source reports related t-SNE and PaCMAP projections in Appendix K and replicates the qualitative pattern on OpenWebText in Appendix E.
- The source does not compare models trained on two feature distributions with the same frequencies and pairwise covariances but different higher-order co-activation, so the experiment does not isolate which statistical order of the data produces the clusters.
- The source writes the encoder as `W`; it is the matrix $E$ in this note's [[Tied-weight autoencoder]] definition.
