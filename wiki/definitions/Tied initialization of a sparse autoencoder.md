---
type: definition
kind: procedure
axis: initialization
summary: The encoder directions of a sparse autoencoder start parallel to its decoder directions, which are unit vectors drawn uniformly at random, and the pre-encoder bias is the geometric median of the data.
source: "[[gao2024scaling]]"
locator: "Appendix A.1"
uses: ["[[Sparse autoencoder]]"]
review: draft
---

The **tied initialization of a sparse autoencoder** sets the bias of the decoder to the geometric median of a sample of the activation vectors, sets the decoder directions $v_i$ to unit vectors drawn uniformly at random, and sets each row of the encoder weight matrix $W^{(1)}$ parallel to the corresponding decoder direction $v_i$, so that the direction in which a latent is read and the direction in which it is written are the same at initialization. The encoder and the decoder are not tied after initialization, and the decoder directions are rescaled to unit norm after every training step.

```quote
We initialize the bias $b_{pre}$ to be the geometric median of a sample set of data points, following Bricken et al. [2023]. [...] We initialize the encoder directions parallel to the respective decoder directions. [...] We scale decoder latent directions to be unit norm at initialization (and also after each training step), following Bricken et al. [2023].
```

## Remarks

The source says that the tie holds only at initialization, unlike the tied-weight autoencoder of [[cunningham2023sparse]], and that directions are chosen uniformly at random. It reports that this initialization, together with an auxiliary loss, keeps the fraction of dead latents low: 7% of the latents of its 16-million-latent autoencoder are dead. It also reports that the magnitude of the encoder at initialization has no effect, or a weak negative effect, on the reconstruction in its ablations. The source writes the pre-encoder bias as `b_{pre}` and the decoder directions as columns of `W_{\text{dec}}`; this note writes $b^{(2)}$ and $v_i$, the symbols of [[Sparse autoencoder]].