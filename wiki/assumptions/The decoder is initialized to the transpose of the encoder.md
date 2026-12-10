---
type: assumption
axis: initialization
summary: The decoder weights of a sparse autoencoder start as the transpose of its encoder weights, and the two are not tied during training.
source: "[[karvonen2025saebench]]"
locator: "Appendix B"
review: draft
---

The decoder weight matrix of the sparse autoencoder starts at the transpose of the encoder weight matrix, and the two matrices are not tied during training.

```quote
We initialize the decoder to the transpose of the encoder, but do not tie them during training. We found that the transpose initialization was important for avoiding dead latents which do not activate during training.
```

## Remarks

The source says that this initialization matters for avoiding dead latents, which are latents that stop activating during training. The condition is about the initialization alone; it says nothing about the optimizer or the number of training tokens.
