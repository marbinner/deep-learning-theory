---
type: definition
kind: object
family: token-mixer
summary: "The output of softmax attention multiplied by a sigmoid gate of the input, as in Qwen3-Next."
axis: architecture
source: "[[qiu2025gated]]"
locator: "Section 2.2, Eq. (5), and Section 3.2"
mechanism: softmax-attention
cost-in-length: quadratic
state: growing
key-value-sharing: none
review: draft
---

A **gated attention** layer is a [[Multi-head attention]] layer whose SDPA output is multiplied, entry by entry, by a gate computed from the hidden states of the tokens by a learned linear projection and the logistic sigmoid,

$$Y' = Y \odot \operatorname{sigmoid}(z\, W_{\mathrm{g}}),$$

where $Y$ is the output of the multi-head attention layer before its final output projection, $z$ is the matrix whose rows are the hidden states of the tokens that the layer acts on — in the source, the hidden states after pre-normalization — $W_{\mathrm{g}}$ is a learned linear map to the same shape as $Y$, and $\odot$ is the entrywise product. With the default of the source, head-specific multiplicative gating with the sigmoid activation, each of the $h$ query heads has its own block of $W_{\mathrm{g}}$, and the gate score of entry $(i, j)$ of head $k$ is a function of token $i$ alone: the gate of a token is computed from its own hidden state, and the attention weights of every head are unchanged. The source's default gates the output of the scaled dot-product attention of each head before concatenation and the output projection, the position it writes `G_1`; its experiments find `G_1` and `G_2` together the most effective of the five positions, and `G_1` achieves better perplexity and benchmark results (Section 3.2.1, Table 1).

```quote
The gating mechanism is formalized as: $$Y^{\prime}=g(Y,X,W_{\theta},\sigma)=Y\odot\sigma(XW_{\theta}),$$ (5) where $Y$ is the input to be modulated, [...] $W_{\theta}$ refers to the learnable parameters of gate, $\sigma$ is an activation function (e.g., sigmoid), and $Y^{\prime}$ is the gated output. [...] Unless otherwise specified, we employ head-specific, multiplicative gating utilizing the sigmoid activation function ($\sigma(x)=\frac{1}{1+e^{-x}}$).
```
> [!notation]
> - $Y'$ — the gated output of the layer. The source writes `Y'`.
> - $z$ — the matrix of hidden states of the tokens that the gate is computed from: one row per token, the input of the layer. The source writes `X`.
> - $W_{\mathrm{g}}$ — the learned linear map that computes the gating scores, one block per attention head. The source writes `W_θ`.
> - $h$ — the number of heads of a multi-head attention layer.
> - $\operatorname{sigmoid}$ — the logistic sigmoid, applied entry by entry. The source writes `σ`.

## Remarks

- The source compares gating at five positions of the attention layer — after the query, key and value projections (`G_4`, `G_3`, `G_2`), after the SDPA output (`G_1`) and after the final output projection (`G_5`) — and at three granularities (headwise, elementwise, head-shared), two forms (multiplicative, additive) and two activations (sigmoid, SiLU). At matched parameter counts in 15B mixture-of-experts models trained on 400B tokens, gating at `G_1` lowers the average perplexity from 6.026 to 5.761 and raises MMLU from 58.79 to 60.82, more than parameter-expanding baselines that add key-value heads, query heads or experts (Section 3.2.1, Table 1). It attributes the gain to a non-linearity between the value and output projections, which compose into one low-rank map, and to input-dependent sparsity in the gating scores (Section 4.1, Section 4.2).
- The definition says what the layer computes, not what a trained layer does. The source reports empirically that the head-specific, query-dependent sigmoid gate at `G_1` largely reduces the share of attention on the first token in its models — the average across layers falls from 46.7% to 4.8% — that training becomes stable at larger learning rates, and that the gated models extend better in context length under YaRN (Section 4.3, Section 4.4).
- The layer keeps the softmax of [[Scaled dot-product attention]], so its weights over the tokens sum to one and its cost grows quadratically in the sequence length; what the gate changes is only how much of each head's output passes. In the experiments of the source the headwise gates add fewer than 2M parameters to the 15B mixture-of-experts model (Section 3.2.1, Table 1), and the paper reports the wall-time latency gating introduces to be under 2% (Section 3.1).
- The Qwen3-Next model card names its full-attention blocks "Gated Attention" but states no formula for the gate; the configuration file of the released weights sets no gate key. The layer this note defines is the one [[qiu2025gated]] describes, and the name is the one the card gives it. The Qwen3.5 and Qwen3.8 configurations set `attn_output_gate` to true, and the Qwen3.8 one sets `output_gate_type` to `"swish"`. Neither card nor configuration says where the gate is applied or what it multiplies, so the formula of this entry does not settle what those layers compute.
