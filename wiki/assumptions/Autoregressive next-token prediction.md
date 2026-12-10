---
type: assumption
summary: The model is a decoder-only transformer trained on natural-text token sequences to predict the next token, with a cross-entropy loss, over one run of training.
axis: target
source: "[[olsson2022induction]]"
locator: "Model Analysis Table, Model Details"
review: draft
---

The target is the next token of the sequence: given the tokens that precede it, the model predicts the token that follows, and the observations are read from saved snapshots of one run of training per model. The context window is 8192 tokens and the vocabulary is the 216 tokens the paper's text prints (see Remark); the data is the corpus of [[filtered web-text corpus]].

```quote
They have a context window of 8192 tokens, a 216 token vocabulary [...] They were trained for 10,000 steps (~10 billion tokens), saving 200 snapshots at intervals of every 50 steps. [...] All models trained on a given dataset saw the same examples in the same order. Models never saw the same training data twice.
```

## Remarks

- The target is the autoregressive one of next-token prediction; the objective that turns it into a loss is [[autoregressive next-token objective]].
- The source does not name the optimizer of these runs, nor how the weights are initialized.
- The source's text renders the vocabulary size as `216 token`; the flattening of the exponent in the text extraction hides whether the printed number is $2^{16} = 65{,}536$ or another power of two, so this note states the size only as the source writes it.
