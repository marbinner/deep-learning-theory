---
type: definition
kind: object
family: loss
summary: "The objective that trains a sequence model to predict the next few tokens at each position, with one output head per future token on top of a shared trunk."
aliases: ["MTP"]
axis: objective
source: "[[gloeckle2024better]]"
locator: "Section 2, Eq. (2)"
task: likelihood
proper-scoring-rule:
generalizes: "[[Next-token prediction (definition)]]"
review: draft
---

**Multi-token prediction** is the objective that trains a sequence model to predict, at each position of a corpus $v_1, \dots, v_T$, the $N$ tokens that follow it, instead of only the next one. The model has a shared trunk, which maps the context $v_1, \dots, v_\tau$ to a latent representation $z_\tau$, and $N$ independent output heads on top of the trunk, the $i$-th of which gives the distribution of the token at position $\tau + i$ through a shared unembedding matrix. Training minimizes the [[Cross-entropy loss|cross-entropy loss]] of the $N$ future tokens,

$$\mathcal{L}(\theta) = -\frac{1}{T} \sum_{\tau} \sum_{i=1}^{N} \log \mathbb{P}(v_{\tau+i} \mid z_\tau; \theta),$$

where $\theta$ collects the parameters of the trunk, of the heads and of the unembedding matrix. With $N = 1$ the objective is [[Next-token prediction|next-token prediction]], which the source generalizes in this way.

```quote
In this work, we generalize the above by implementing a multi-token prediction task, where at each position of the training corpus, the model is instructed to predict $n$ future tokens at once. This translates into the cross-entropy loss $$L_{n}=-\sum_{t}\log P_{\theta}(x_{t+n:t+1}\mid x_{t:1}).$$ (2) To make matters tractable, we assume that our large language model $P_{\theta}$ employs a shared trunk to produce a latent representation $z_{t:1}$ of the observed context $x_{t:1}$, then fed into $n$ independent heads to predict in parallel each of the $n$ future tokens (see Figure 1).
```

> [!notation]
> - $v$ — a token of the vocabulary; $v_\tau$ is the token at position $\tau$ of the corpus.
> - $T$ — the length of the corpus, in tokens.
> - $N$ — the number of future tokens that the objective predicts at each position.
> - $z_\tau$ — the latent representation of the context $v_1, \dots, v_\tau$, which the shared trunk produces.
> - $\tau$ — the position of a token in the corpus.

## Remarks

- The source writes the number of predicted tokens as `n`, the position as `t`, the token as `x_t`, the latent representation as `z_{t:1}` and the loss as `L_n`. This note writes them $N$, $\tau$, $v_\tau$, $z_\tau$ and $\mathcal{L}$, because $n$ is the number of training examples and $t$ the training time in this wiki's notation.
- The source writes the joint probability of the $N$ future tokens as the product `P_θ(x_{t+n:t+1} | z_{t:1}) · P_θ(z_{t:1} | x_{t:1})`, and then as the sum of $N$ head terms that each carry the factor `P_θ(z_{t:1} | x_{t:1})`. The trunk is a deterministic function of the context, so this note writes the sum of the head terms alone.
- The source's loss is summed over positions; this note divides by the length $T$ of the corpus, since $\mathcal{L}$ is the average loss on the training sample in this wiki's notation.
- The source implements each head as a transformer layer on the trunk, and Appendix B compares this with one linear layer per head and with the heads stacked in a causal or an anticausal order.
- At inference the source keeps the next-token head alone and discards the others, or uses them for self-speculative decoding (Section 2, Inference).
