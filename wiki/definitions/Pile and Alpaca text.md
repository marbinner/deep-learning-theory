---
type: definition
kind: object
axis: data
summary: A corpus of more than a billion tokens from a subset of the Pile and of Alpaca, used to train the sparse autoencoders of Mistral 7B.
source: "[[engels2024not]]"
locator: "Appendix E"
review: draft
---

**Pile and Alpaca text** is a corpus of more than one billion tokens drawn from a subset of the Pile and of the Alpaca datasets. It is the text whose activations, read from layers 8, 16 and 24 of Mistral 7B, were used to train the sparse autoencoders in which the features below were found.

```quote
Our Mistral 7B (Jiang et al., 2023) sparse autoencoders (SAEs) are trained on over one billion tokens from a subset of the Pile (Gao et al., 2020) and Alpaca (Peng et al., 2023) datasets. We train our SAEs on layers 8, 16, and 24 out of 32 total layers to maximize coverage of the model's representations.
```

## Remarks

The source does not name the subset of the Pile and of Alpaca that it uses, nor the split between the two. The corpus here is what the source reports; the sizes of the sparse autoencoders and the details of their training are in its Appendix E, and are not part of this condition.

The GPT-2 sparse autoencoders that the paper also uses were trained by Bloom (2024), and the paper does not report the text they were trained on.
