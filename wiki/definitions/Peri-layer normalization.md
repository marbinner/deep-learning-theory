---
type: definition
kind: object
family: normalization
summary: "The placement of a normalization layer around each transformer sublayer, on both its input and its output, with the embedding output and the final hidden state normalized as well."
axis: architecture
source: "[[kim2025peri]]"
locator: "Section 3.3, Eq. (3)"
normalizes-over: features
centres:
learned-scale: true
learned-shift:
batch-statistics: false
review: draft
---

**Peri-layer normalization** is the placement of a normalization layer around each sublayer of a [[Transformers|transformer]], on both its input and its output: the input of the sublayer is normalized before the module, and the output of the module is normalized before it is added to the residual stream. With $z_l$ the hidden state entering layer $l$, $G_l$ the sublayer — attention or a feed-forward network — and $\operatorname{Norm}$ the normalization layer, which the source takes to be [[Layer normalization (definition)|layer normalization]] or [[RMSNorm]],

$$z_{l+1} = z_l + \operatorname{Norm}\bigl(G_l(\operatorname{Norm}(z_l))\bigr),$$

and, beyond the per-layer rule, the output of the embedding layer is normalized before the first layer, optionally, and the hidden state after the last layer once more before the output. The placement applies one normalization to the branch input, as pre-normalization does, and one to the branch output, so that the value added to the residual stream is a normalized one; the source names it after the prefix *peri-*, "around", because the normalization encloses the sublayer, and identifies the same placement in the open models OLMo 2, Gemma 2 and Gemma 3, which apply an additional normalization at the module output ([[kim2025peri]], Sections 1 and 3.3). Its statistics are taken over the features of one position of the sequence, as [[Layer normalization (definition)]] and [[RMSNorm]] define them.

```quote
A third LN placement has quietly emerged in large-scale open-source models: applying LN around the sub-layer, i.e., on both its input and output. [...] The Peri-Layer Normalization (Peri-LN) applies LN twice within each layer—before and after the module—and further normalizes the input and final output embeddings.
```

> [!notation]
> - $z_l$ — the hidden state entering sublayer $l$; $z_{l+1}$ its value after the sublayer. The source writes it `x_l`.
> - $G_l$ — the sublayer $l$ of the transformer: its attention or its feed-forward network, with the weights of the layer. The source writes it `Module`.
> - $\operatorname{Norm}$ — the normalization layer that the placement applies, layer normalization or RMSNorm. The source writes it `Norm`.

## Remarks

- The source shortens the name to *Peri-LN*, and this wiki records the same placement under that name in [[Peri-LN]], with the source's analysis of the hidden-state variance and its bound on the gradient of the last layer. The two entries define one design.
- The normalization itself is left open. The source writes `Norm` for either [[Layer normalization (definition)|layer normalization]] or [[RMSNorm]], reports that its experiments primarily use RMSNorm, and reports no notable difference in performance when the two are interchanged (Section 4.1, Appendix G.4). The entry therefore fills only what both choices fix: the statistics are taken over the features of one position, as both definitions have them, they are not batch statistics, and the gain is learned instead of fixed. It leaves `centres` and `learned-shift` empty, because RMSNorm subtracts no mean and adds no shift where layer normalization does both.
- The placement is not post-normalization, which normalizes the sum of the branch output and the residual, nor pre-normalization, which normalizes only the branch input (Section 3.1). The source calls the normalization of the module's output the Output-LN, and its Figure 2 places the two normalizations on the branch input and on the branch output, never on the residual path.
- The source reports that the Gemma and OLMo model families, "which apply output layer normalization, adopt the same peri-normalization strategy", and that neither line of work rigorously examines how the placement constrains variance or mitigates large residual activations (Section 3.3). It coins the name to unify those implementations, and states that its own analysis of the placement is new.
- The source writes the hidden state as `x_l`, which is the input of the network in this wiki, so the note writes it $z_l$ as in [[DeepNorm]]; it writes the sublayer as `Module` and the normalization as `Norm`, quoted here as code.
