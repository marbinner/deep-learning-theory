---
type: assumption
summary: The sequence models in the central flow experiments include a Mamba sequence model; in the experiments it is a two-layer Mamba with model dimension 64.
axis: architecture
source: "[[cohen2025understanding]]"
locator: "Section 6 and Appendix B.2"
review: draft
---

The sequence models in the central flow experiments include a Mamba sequence model. In the experiments it is a two-layer Mamba with model dimension 64.

```quote
We experiment on a diverse set of six architectures: a convolutional neural network (CNN), a ResNet (He et al., 2016), a Vision Transformer (ViT) (Dosovitskiy et al., 2021), an LSTM (Hochreiter and Schmidhuber, 1997), a (sequence) Transformer (Vaswani et al., 2017), and a Mamba sequence model (Gu and Dao, 2024). [...] Our Mamba has 2 layers and a model dimension of 64.
```

## Remarks

- The source also lists the convolutional network, ResNet, Vision Transformer, LSTM and sequence Transformer in the same sentence; this condition names the sixth architecture, Mamba.