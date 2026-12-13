---
type: assumption
summary: The model is one single-head self-attention layer whose combined key-query matrix is trained, read out at the first token by a fixed linear head that subsumes the value weights.
axis: architecture
source: "[[vasudeva2024implicit]]"
locator: "Equation 1 and Section 3"
review: draft
---

For an input sequence $Z \in \mathbb{R}^{T \times d}$ of $T$ tokens, with first token $z_1$, the model is

$$f(Z) = u^\top Z^\top \operatorname{softmax}(Z W z_1),$$

with one trainable $d \times d$ weight matrix $W$, the product of the query and key matrices, and a head $u \in \mathbb{R}^d$ that is fixed during training and takes the place of the value matrix.

> [!notation]
> - $Z$ — an input sequence, one token per row.
> - $T$ — the length of each input sequence.
> - $z_1$ — the first token of the sequence, which serves as the query.
> - $\operatorname{softmax}$ — the map that turns a vector of scores into weights proportional to their exponentials.
> - $u$ — the fixed linear head.

```quote
We can compose the output of the attention layer with a linear projection head to obtain the final prediction as
```

## Remarks

- The source writes the sequence as `X`, the softmax as `φ` and the model as `Φ(X; θ)`. It reparameterizes the key-query matrix as `W := W_Q W_K^T`, uses the first token for prediction, which it says is without loss of generality, and subsumes the value weights in the head. Its Section 3 keeps the head fixed, and its Section 4 trains it too.
- It is the self-attention case of the model of [[tarzanagh2023transformers]], whose query is a token `z_i` that becomes the first token of the sequence in self-attention.
