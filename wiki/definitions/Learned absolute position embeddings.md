---
type: definition
kind: object
family: positional-encoding
summary: "A vector for each position of a sequence, trained with the model and added to the token embedding before the first layer."
axis: architecture
source: "[[gehring2017convolutional]]"
locator: "Section 3.1"
scheme: absolute
learned: yes
applied-to: input
about: ["[[Positional encoding]]"]
review: draft
---

A **learned absolute position embedding** is a vector $v_{\mathrm{pos}} \in \mathbb{R}^{d_{\text{model}}}$ for each position $\mathrm{pos}$ of a sequence, a parameter of the model trained with the rest of the network. It is added to the embedding of the token at that position before the first layer, so that the vector which the first layer receives is

$$e_{\mathrm{pos}} = u_{\mathrm{pos}} + v_{\mathrm{pos}},$$

where $u_{\mathrm{pos}}$ is the embedding of the token at position $\mathrm{pos}$.

```quote
We also equip our model with a sense of order by embedding the absolute position of input elements $p = (p_1, \dots, p_m)$ where $p_j \in \mathbb{R}^f$. Both are combined to obtain input element representations $e = (w_1 + p_1, \dots, w_m + p_m)$.
```

> [!notation]
> - $\mathrm{pos}$ — the position of a token in the sequence, from $0$ onwards.
> - $u_{\mathrm{pos}}$ — the embedding of the token at position $\mathrm{pos}$, in $\mathbb{R}^{d_{\text{model}}}$.
> - $v_{\mathrm{pos}}$ — the learned embedding of position $\mathrm{pos}$, in $\mathbb{R}^{d_{\text{model}}}$.
> - $e_{\mathrm{pos}}$ — the vector that the first layer receives at position $\mathrm{pos}$: the sum of the token embedding and the position embedding.
> - $d_{\text{model}}$ — the dimension of the token vectors and of the position embeddings. The source writes `f`.

## Remarks

- The source counts positions from $1$ and writes the word embedding of the $j$-th element as `w_j`, its position embedding as `p_j` and their sum as `e_j`, for a sequence of length `m`; this note counts positions from $0$ and writes the word embedding as $u_{\mathrm{pos}}$ and the position embedding as $v_{\mathrm{pos}}$, because $w$ is the weight vector of a unit and $p$ the number of parameters in this wiki's notation.
- The position embeddings are parameters trained with the model. The source initializes all embeddings from a normal distribution with mean zero and standard deviation $0.1$ (Section 3.5), and it removes the position embeddings from the encoder and the decoder as an ablation, which lowers BLEU from 21.7 to 21.2 on WMT'14 English–German (Section 5.4, Table 4). The construction appears in the authors' earlier convolutional encoder, which adds a position embedding to encode the absolute position of each source word ([[gehring2017encoder]], Section 3.1), and which says that limiting the training sentences to 175 words ensures proper training of the position embeddings for the non-recurrent encoders (Section 4.1).
- The source notes that the position embeddings impose a restriction on the maximum sentence length (Section 5.4).
- The transformer uses the same construction, calls it "learned positional embeddings", cites this paper for it, and reports that the two versions produced nearly identical results ([[vaswani2017attention]], Section 3.5, Table 3 row (E)).
