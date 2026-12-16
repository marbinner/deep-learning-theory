---
type: assumption
summary: "The synthetic LSTM decoder and the text LSTM parameters are initialized uniformly on $[-0.01, 0.01]$, with embeddings on $[-0.1, 0.1]$."
axis: initialization
source: "[[he2019lagging]]"
locator: "Appendix B.1, B.2 and G"
review: draft
---

In the synthetic sequence experiment, the LSTM decoder parameters are initialized from the uniform distribution on $[-0.01, 0.01]$, except the embedding weight matrix, which is initialized from the uniform distribution on $[-0.1, 0.1]$ (Appendix B.1). In the text experiments, the LSTM parameters are initialized from the uniform distribution on $[-0.01, 0.01]$, and the embedding parameters from the uniform distribution on $[-0.1, 0.1]$ (Appendix B.2). Appendix G also explores a different initialization of the inference network on the synthetic task, with all parameters initialized from the uniform distribution on $[0.04, 0.06]$ and the embedding weights from the uniform distribution on $[0.0, 0.2]$.

```quote
Parameters of LSTM decoders are initialized with ${\mathcal{U}}(-0.01,0.01)$, except for the embedding weight matrix which is initialized with ${\mathcal{U}}(-0.1,0.1)$. [...] Following Kim et al. (2018), we use a single-layer LSTM with 1024 hidden units and 512-dimensional word embeddings as the encoder and decoder for all of text models. The LSTM parameters are initialized from ${\mathcal{U}}(-0.01,0.01)$, and embedding parameters are initialized from ${\mathcal{U}}(-0.1,0.1)$.
```

## Remarks

The source does not state how the synthetic LSTM encoder is initialized, and its image experiments in Appendix B.3 do not state an initialization. The source says the synthetic experiment of Appendix G suggests that the lagging issue might be severe only at the inference collapse state, and that its aggressive training approach works similarly at the alternative initialization.
