---
type: definition
kind: procedure
family: regularizer
summary: "An auxiliary loss added to a language model's training objective, penalizing the squared logarithm of the softmax normalizer."
axis: objective
source: "[[chowdhery2023palm]]"
locator: "Section 5, the item on the loss function"
penalizes: "the squared logarithm of the softmax normalizer"
stochastic: no
review: draft
---

**Z-loss** is an auxiliary term added to the training objective of a language model. For a token with logits $z$ over the vocabulary, let $Z = \sum_j \exp(z_j)$ be the softmax normalizer. Z-loss is the square of its logarithm, multiplied by the strength of the penalty,

$$\mathcal{L}_Z = \lambda\,(\log Z)^2 ,$$

and added to the standard language-modeling loss, to encourage the logarithm of the normalizer to be close to zero. The source adds it with $\lambda = 10^{-4}$ and reports that this increases the stability of training.

```quote
We additionally use an auxiliary loss of $\mathit{z\mbox{\_}loss}$ $=10^{-4}\cdot\log^{2}Z$ to encourage the softmax normalizer $\log(Z)$ to be close to 0, which we found increases the stability of training.
```

> [!notation]
> - $z$ — the vector of logits of one token, one for each word of the vocabulary.
> - $Z$ — the softmax normalizer of those logits, $Z = \sum_j \exp(z_j)$.

## Remarks

- The source writes the term as `z_loss` and the normalizer as `Z`; this note writes $\mathcal{L}_Z$ for the term and keeps $Z$ for the normalizer.
- Z-loss is added to the objective and is not a change to the optimizer or to the data, which is why its `axis` is `objective`.
- [[chowdhery2023palm]] applies it to the pre-softmax output logits, scaled by one over the square root of the embedding size because the input and output embedding layers are shared (Section 5). The source writes the embedding size as `n`; the wiki's $n$ is the number of training examples, so the note gives the embedding size in words. [[zoph2022stmoe]] adapt the same penalty to the logits of a mixture-of-experts router, as the router z-loss: they average the square of the logarithm of the sum of exponentials over the tokens of a batch (Section 3, Equation 5).
