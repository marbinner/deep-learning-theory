---
type: assumption
summary: The decoder and self-attention logits are zero at initialization, so training starts from a uniform prediction and a uniform attention over the context.
axis: initialization
source: "[[tian2023scan]]"
locator: "Section 3.1"
review: draft
---

The matrix of decoder logits $Y$ and the matrix of self-attention logits $Z$ are zero at initialization: $Y(0)=0$ and $Z(0)=0$. With zero decoder logits the model's next-token distribution is uniform, and with zero self-attention logits every context position receives the same attention weight.

```quote
We consider $Y(0)=Z(0)=0$ as initial condition. This is reasonable since empirically $Y$ and $Z$ are initialized by inner product of $d$-dimensional vectors whose components are independently drawn by i.i.d Gaussian.
```

> [!notation]
> - $Y$ — the matrix of decoder logits: its entry for a next token $y$ is the score that the decoder gives to $y$ from the attention output.
> - $Z$ — the matrix of self-attention logits: its entry is the score of a context token for the query token.
> - $z$ — the self-attention logit of a context token: an entry of $Z$.

## Remarks

- The source writes that this initial condition is more realistic than a dominant diagonal initialization, because a random inner product of $d$-dimensional Gaussian vectors is centred at zero.
- In the empirical experiments the logits are not exactly zero: they are the inner products of random embeddings. The source argues that random initialization behaves similarly to zero initialization because it is a near-orthogonal remapping of the embeddings.