---
type: result
summary: On 4-hop induction under outcome-only supervision, looped transformer ID accuracy saturates by about 2 loops while OOD accuracy keeps improving up to about 44 loops.
rigor: empirical
provenance: published
source: "[[xue2026beyond]]"
locator: "Section 4.1, Figures 1 and 4"
assumes: ["[[p-hop induction task]]", "[[Outcome-only supervision]]", "[[Looped transformer (definition)]]", "[[AdamW]]"]
unreported: [initialization]
shows: []
architectures: ["[[Transformers]]"]
about: ["[[Looped transformers]]"]
review: draft
---

On the 4-hop induction task under outcome-only supervision, increasing the number of loops in a trained looped transformer quickly saturates in-distribution validation accuracy near 100% by around 2 loops, while out-of-distribution validation accuracy improves much more slowly and keeps increasing even at very large loop counts, with gains reported up to around 44 loops. A variant with learned loop embeddings shows the same pattern with out-of-distribution gains up to around 36 loops (Section 4.1, Figures 1 and 4; Appendix E.1).

```quote
Figure 1 summarizes the results. As we increase the number of loops, ID validation accuracy quickly saturates to nearly $100\%$ (around 2 loops), while OOD validation accuracy improves much more slowly and continues to increase even at very large loop counts.
```

## Method

The task is 4-hop induction with sequences over an alphabet of four symbols, sequence length 12 (Appendix E.1.1). The model is a looped transformer classifier whose single Transformer block, with multi-head self-attention, a two-layer GELU MLP, residual connections and layer normalization, is applied repeatedly with shared weights for a loop count trained separately for each model; token and positional embeddings are learned, the final hidden state at the last position goes through a linear classification head, and hidden dimension is 256 with 8 attention heads and MLP hidden dimension 512 (Appendix E.1.2). Training uses AdamW with learning rate $10^{-3}$, cosine decay to $10^{-4}$, warmup 1000 steps, zero weight decay, batch size 256, 20,000 steps, gradient clipping at norm 1 and automatic mixed precision; results are averaged over 8 seeds (Appendix E.1.2; Figure 1 caption). In-distribution instances have an even sum of backtracking hop indices and out-of-distribution instances an odd sum (Section 4.1); validation accuracy is measured on each split against the loop count. The loop-embedding variant adds a learned embedding before each loop (Appendix E.1.2; Section 4.1, Figure 4).

## Remarks

- The source gives a theoretical account through the hypothesis class induced by self-iteration: more self-iterations can strengthen the inductive bias of in-distribution minimizers, or reduce reliance on shortcuts under regularization, so out-of-distribution loss falls after in-distribution loss has plateaued (Sections 3.1 and 3.2, Theorems 3.2, 3.3 and 3.5).
- The paper also reports the same phenomenon under RL fine-tuning with longer training-time token budgets on math tasks (Section 4.2, Figure 2); that setting is not covered by this statement.
- The empirical test is one synthetic 4-hop task; the source notes that shortcuts not discouraged by the regularizer could prevent the OOD gains (Section 5).
