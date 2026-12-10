---
type: assumption
summary: The model is a transformer with a ResNet image embedder and an embedding layer for the integer labels, as in the standard experiments of the source.
axis: architecture
source: "[[chan2022data]]"
locator: "Section 2.2 and Appendix A"
review: draft
---

The model is a causal [[Transformers|transformer]] with 12 layers and embedding size 64 and 8 attention heads, unless stated otherwise. Each element of a sequence is first passed through an embedder: a standard embedding layer for the integer labels, and a ResNet for the images, which is not pre-trained. The input embeddings are augmented with a standard sinusoidal positional encoding. The recurrent models of Section 3.3 replace the transformer with a vanilla RNN or an LSTM, matched to the transformer for depth, number of parameters and hidden layer size.

```quote
Each element of a sequence was first passed through an embedder (He et al., 2015, a standard embedding layer for the integer labels, and a ResNet for the images;). These embedded tokens were passed into a causal transformer model (Fig 1(a)) (Vaswani et al., 2017). Unless stated otherwise, we used a transformer with 12 layers and embedding size 64.
```

## Remarks

- The source's comparison of the transformer with the recurrent models (Section 3.3) replaces the transformer while keeping the encoders, the loss and the training sequences, so the comparison holds the data fixed.
- The condition names the architecture of the standard experiments; it does not say that the findings hold for every transformer, and the source tests one size of transformer (12 layers, embedding size 64) in the main text.
- The parameter count of the 12-layer transformer is 831,479, against 627,959 for the 12-layer LSTM (Appendix C.1 of [[chan2022data]]).
