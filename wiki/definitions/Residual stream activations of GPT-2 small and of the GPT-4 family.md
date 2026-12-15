---
type: definition
kind: object
axis: data
summary: The residual stream activations of GPT-2 small at layer 8 and of the GPT-4 family models five-sixths of the way in, on which gao2024scaling trains and tests its sparse autoencoders.
source: "[[gao2024scaling]]"
locator: "Section 2.1"
review: draft
---

The **residual stream activations of GPT-2 small and of the GPT-4 family** are the vectors read from the residual stream at the layers gao2024scaling studies: layer 8 — three quarters of the way into the network — for GPT-2 small, and a layer five sixths of the way in for the models of the GPT-4 family, chosen near the end of the network so that they hold many features without being specialized for next-token prediction. The autoencoders are trained on these activations at a context length of 64 tokens, and the downstream-loss experiments replace the residual stream at these layers by the reconstruction.

```quote
We choose a layer near the end of the network, which should contain many features without being specialized for next-token predictions (see Section F.1 for more discussion). Specifically, we use a layer $\frac{5}{6}$ of the way into the network for GPT-4 series models, and we use layer 8 ($\frac{3}{4}$ of the way) for GPT-2 small.
```

## Remarks

The paper sweeps layers in Appendix F.1 and finds the results qualitatively worse on the last layer of GPT-2 small than on layer 8, which is why it uses layer 8 for all experiments going forwards; the main results are for the layers named above, not for every layer.