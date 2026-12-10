---
type: definition
kind: quantity
summary: The accuracy with which a language model's description of a sparse autoencoder latent predicts which held-out sequences activate it.
source: "[[karvonen2025saebench]]"
locator: "Section 3.2.2"
review: draft
---

For a latent of a sparse autoencoder, a language model is shown a sample of sequences on which the latent activates and writes a **feature description** of it. On a held-out test set of sequences that activate the latent at different strengths and of control sequences, a language model judge uses the description to predict which sequences activate the latent. The **automated interpretability score** is the accuracy of those predictions: the share of test sequences whose activation status the description predicts correctly.

```quote
We adopt a standard LLM-based judging framework (Paulo et al., 2024): for each selected latent, a language model first proposes a ”feature description” using a range of activating examples. In the test phase, we construct a test set by sampling sequences that activate the latent across different activation strengths, along with random control sequences. The LLM judge uses the feature description it created to predict which sequences would activate the selected latent, and the accuracy of these predictions determines the final interpretability score.
```

## Remarks

The score measures whether a description predicts a latent's activations on held-out text, and the source reports that automated interpretability has often struggled to distinguish between autoencoder architectures. The source adopts the framework from Paulo et al. (2024), and this page states the procedure as the source describes it.
