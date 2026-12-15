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

```figure
id: auto-interp-score-judging
title: A description written from activating examples, then judged on held-out sequences
about: A schematic of the procedure the definition states, after Karvonen et al. 2025, Section 3.2.2, which says it adopts a standard LLM-based judging framework from Paulo et al. 2024. Sequences that activate the latent are shown to an explainer, which writes the feature description; a judge then uses the description to predict, on a held-out test set of activating and control sequences, which activate the latent, and the score is the accuracy of those predictions.
frame: -0.6 .. 12.6 | 0 .. 3.8
box: (0.2, 0.8) (2.6, 1.8) | activating examples
arrow: (2.6, 1.3) (3.5, 1.3) | writes
box: (3.5, 0.8) (5.5, 1.8) | explainer | second
arrow: (5.5, 1.3) (6.4, 1.3) | the description
box: (6.4, 0.8) (8.6, 1.8) | judge | second
arrow: (8.6, 1.3) (9.7, 1.3) | predicts
box: (9.7, 0.8) (12.2, 1.8) | held-out test set | grey
text: (6.2, 0.35) | score: the share of predictions right
```

## Remarks

The score measures whether a description predicts a latent's activations on held-out text, and the source reports that automated interpretability has often struggled to distinguish between autoencoder architectures. The source adopts the framework from Paulo et al. (2024), and this page states the procedure as the source describes it.
