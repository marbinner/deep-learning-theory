---
type: assumption
summary: "The model is a GPT-2 architecture with two layers, eight attention heads in each, hidden dimension 768 and feed-forward layers."
axis: architecture
source: "[[aoyama2026predicting]]"
locator: "Section 3.2 and Table 2"
architectures: ["[[Transformers]]"]
review: draft
---

The model is a [[GPT-2]] architecture with two layers. Each layer has eight attention heads and a feed-forward layer of width 3072. The hidden dimension is 768. With the usual vocabulary of 50,257 tokens it has about 50 million parameters.

```quote
Given these findings, we use a 50M-parameter GPT2 (Radford et al., 2019) with 2 layers and 8 attention heads per layer with the hidden dimension of 768 for all experiments.
```

## Remarks

- Two layers are the least with which attention heads can form an [[Induction head|induction head]] by composition.
