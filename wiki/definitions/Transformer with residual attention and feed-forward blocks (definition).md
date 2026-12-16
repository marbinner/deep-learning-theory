---
type: definition
kind: object
axis: architecture
summary: A stack of L transformer blocks, each a residual multi-head self-attention layer followed by a residual ReLU feed-forward layer, with token-wise input and output linear maps.
source: "[[kajitsuka2025optimal]]"
locator: "Section 3.2, Eqs. (2)-(4)"
review: draft
---

A **transformer with residual attention and feed-forward blocks** is the model of [[kajitsuka2025optimal]], Section 3.2. It maps an input sequence of $T$ tokens in $\mathbb{R}^d$ to an output sequence. Each of its $L$ blocks applies a [[Multi-head attention|multi-head self-attention]] layer with $h$ heads of head size $s$ and a residual connection, then a position-wise feed-forward layer with hidden dimension $q$ and a ReLU activation and another residual connection; token-wise linear maps embed the input and read the output. The width is the largest of the embedding dimension, the total head dimension $hs$ and the feed-forward hidden dimension $q$, and the depth is the number of blocks $L$.

```quote
Transformers are defined by stacking multiple Transformer blocks, each of which consists of a self-attention layer and a feed-forward layer. [...] In a Transformer, the width is determined by the combination of self-attention layers and feed-forward layers. According to the definition proposed by Kim et al. (2023), the width of the Transformer model is defined as $\max(m,sH,q)$. We define the depth of a Transformer by the number of blocks $L$.
```

> [!notation]
> - $T$ — the length of an input sequence: the context length of one input example; the source writes it `n`.
> - $s$ — the head size of each head of a self-attention layer; the source writes it `s`.
> - $q$ — the hidden dimension of the feed-forward layer; the source writes it `q`.

## Remarks

- The residual self-attention layer adds the attention output to its input, and the feed-forward layer adds its output to the attention output, so every block maps the sequence to a sequence of the same embedding dimension.
- The source follows the architecture of Vaswani et al. (2017) and the notation of Kim et al. (2023). The wiki writes $T$ for the sequence length, $h$ for the number of heads and $s$ for the head size where the paper writes `n`, `H` and `s`.
