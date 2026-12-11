---
type: definition
kind: object
family: loss
aliases: [MLM, masked LM]
summary: "The objective that trains a model to predict a random subset of the tokens of a sequence from the rest of the sequence."
axis: objective
source: "[[devlin2019bert]]"
locator: "Section 3.1"
task: likelihood
review: draft
---

**Masked language modelling** (MLM) is the objective that trains a model to predict a subset of the tokens of a sequence from the rest of the sequence. A sequence $z = (z_1, \dots, z_T)$ has a set $M$ of its positions chosen at random, and each chosen token is either replaced or kept as it is, so that the model reads a corrupted sequence $\tilde z$; the model then gives a probability to every token of the vocabulary at each chosen position. The objective is the mean of the negative log-probabilities that the model gives to the original tokens at the chosen positions:

$$\mathcal{L}_{\mathrm{MLM}}(\theta) = -\frac{1}{\lvert M \rvert} \sum_{i \in M} \log \mathbb{P}(z_i \mid \tilde z; \theta).$$

In the source, 15% of the WordPiece tokens of each sequence are chosen, and a chosen token is replaced by the mask token 80% of the time, by a random token 10% of the time, and left unchanged 10% of the time. The model reads the whole corrupted sequence at once, so the representation of a token can use the context on both its left and its right.

```quote
In order to train a deep bidirectional representation, we simply mask some percentage of the input tokens at random, and then predict those masked tokens. We refer to this procedure as a “masked LM” (MLM), although it is often referred to as a Cloze task in the literature Taylor (1953). In this case, the final hidden vectors corresponding to the mask tokens are fed into an output softmax over the vocabulary, as in a standard LM. In all of our experiments, we mask 15% of all WordPiece tokens in each sequence at random. [...] The training data generator chooses 15% of the token positions at random for prediction. If the $i$-th token is chosen, we replace the $i$-th token with (1) the [MASK] token 80% of the time (2) a random token 10% of the time (3) the unchanged $i$-th token 10% of the time. Then, $T_{i}$ will be used to predict the original token with cross entropy loss.
```

> [!notation]
> - $z_i$ — the token at position $i$ of a sequence.
> - $T$ — the length of a sequence: its number of tokens.
> - $M$ — the set of positions of a sequence that are chosen for prediction.
> - $\tilde z$ — the sequence as the model reads it, with the chosen positions replaced by a mask token, by a random token, or left as they are.
> - $\mathcal{L}_{\mathrm{MLM}}$ — the masked language modelling objective, as a function of the parameters.

## Remarks

- The source writes the final hidden vector of the $i$-th input token as `T_i` and predicts with it; this note writes no hidden vector, and keeps $T$ for the length of the sequence.
- The set $M$ is chosen at random for each sequence. The source chooses 15% of the WordPiece tokens in every experiment, and says that it compares variations of the replacement procedure in Appendix C.2.
- The objective is over the chosen positions only; the source says that the model predicts the masked words rather than reconstructing the whole input, unlike a denoising auto-encoder.
- The output softmax is over the whole vocabulary, so the objective is the [[Cross-entropy loss]] at each chosen position.