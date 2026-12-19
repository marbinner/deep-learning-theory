---
type: assumption
summary: "The inputs are sequences of at most forty parentheses over a five-token vocabulary, padded to a fixed length and labelled balanced or unbalanced, and the experiments use only the random non-adversarial part of the dataset."
axis: data
source: "[[Chan et al. 2022]]"
locator: "Paren balance results post, Setup"
review: draft
---

The data are sequences of up to forty parentheses over a five-token vocabulary. Shorter sequences are padded to a fixed length, and the padding tokens are masked so they cannot be attended to. Each sequence carries a label indicating whether it is balanced or unbalanced. The training set is 100k such sequences, a mixture of randomly generated sequences and adversarial examples; a `[BEGIN]` token is prepended to each sequence and the classification is read off at that token. The scrubbing experiments use only the random, non-adversarial inputs, on which the model is almost perfect.

```quote
The model is trained to classify sequences of up to 40 parentheses. Shorter sequences are padded, and the padding tokens are masked so they cannot be attended to.

The training data set consists of 100k sequences along with labels indicating whether the sequence is balanced. [...] The dataset is a mixture of randomly generated sequences and adversarial examples. [...] For the experiments in this writeup we only use random, non-adversarial, inputs, on which the model is almost perfect (loss of 0.0003, accuracy 99.99%).
```

## Remarks

- The assumption fixes the data only: it says nothing about the architecture of the model or how it was trained, and a result that cites it should name those parts under `architectures` or `unreported`.
- The source says "up to 40 parentheses", not forty matched pairs: the token at position 0 is `[BEGIN]`, then up to forty open or close paren tokens, then `[END]`, then padding until length 42, so forty matched pairs (eighty tokens) cannot fit.
- The experiments evaluate on 2000 scrubbed inputs sampled from the 100,000 sequences of the dataset; the assumption covers the dataset, not the sample.
- The vocabulary is five tokens: `(`, `)`, `[BEGIN]`, `[END]` and `[PAD]`; sequences hold at most forty parentheses, padded to length 42.