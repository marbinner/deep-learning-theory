---
type: result
summary: "On a sparse parity task, a decoder-only transformer trained with RoPE and PoSE length-generalizes to 500 tokens while the test sparsity stays at or below the training sparsity, and its accuracy deteriorates rapidly above it."
rigor: empirical
provenance: published
source: "[[golowich2025role]]"
locator: "Section 5.1, Figure 1"
assumes: ["[[Training on shorter sequences than the test sequences]]", "[[Task sparsity (definition)]]", "[[Trained with AdamW and an explicit weight decay]]"]
architectures: ["[[Transformers]]"]
shows: ["[[Length generalization (definition)]]"]
unreported: [initialization]
about: ["[[Length generalization]]", "[[Compression of a learned algorithm]]"]
review: draft
---

On a sparse parity task whose sequences interleave bits with markers, exactly $s$ of the markers are marked and the answer is the parity of the $s$ bits immediately following them, a decoder-only transformer with rotary positional encodings trained with [[Positional skip-wise training]] on sequences of up to 50 tokens, with the training sparsity $s_{\mathrm{train}}$ drawn uniformly from $\{4, \dots, 10\}$, reaches near-perfect accuracy at test lengths up to 500 for every test sparsity $s_{\mathrm{test}} \le s_{\mathrm{train}}$ when $s_{\mathrm{train}} \le 8$; for $s_{\mathrm{test}} > s_{\mathrm{train}}$ the accuracy deteriorates rapidly, at lengths both inside and beyond the training range ([[golowich2025role]], Section 5.1, Figure 1). The source reads this as consistent with its guarantee (Theorem 4.3), which holds as long as the sparsity does not change between the training and test distributions and is small relative to the training length (Theorem 4.3's own bound requires it to be at most a quarter of it; the source says the threshold for actual transformers is likely different).

> [!notation]
> - $s_{\mathrm{train}}$ — the training sparsity: the number of markers in a training sequence whose token belongs to the marked subset, drawn uniformly from $\{4, \dots, 10\}$; the source writes this quantity as `K_train`.
> - $s_{\mathrm{test}}$ — the test sparsity: the number of such markers in a test sequence, varied from 4 to 16; the source writes this quantity as `k_test`.

```quote
when the training sparsity ${K_{\mathsf{train}}}$ is small enough (i.e., $K_{\mathsf{train}}\leq 8$), then $\hat{h}_{K_{\mathsf{train}}}$ experiences near-perfect length generalization up to lengths of 500, for all values of the test sparsity $k_{\mathsf{test}}\leq{K_{\mathsf{train}}}$. However, for test sparsity values $k_{\mathsf{test}}>{K_{\mathsf{train}}}$, the performance of $\hat{h}_{K_{\mathsf{train}}}$ deteriorates rapidly, for both in-distribution and out-of-distribution lengths. This behavior is consistent with Theorem 4.3, which implies that good length generalization occurs as long as the sparsity does not change between the train and test distributions and is sufficiently small as a function of the training length.
```

## Method

The source trains GPT-NeoX-style decoder-only transformers with rotary positional encodings combined with [[Positional skip-wise training]], one model per training sparsity $s_{\mathrm{train}} \in \{4, 6, 8, 10, 12\}$, with the AdamW optimizer at learning rate $5\cdot 10^{-5}$ and weight decay $0.1$ and a linear learning rate scheduler with 300 warmup steps ([[golowich2025role]], Appendix E). Training sequences have $2\ell \in [20, 50]$ tokens with the sparsity $s \sim \operatorname{Unif}(\{1, \dots, s_{\mathrm{train}}\})$; each model is evaluated on sequences of $2\ell \in [20, 500]$ tokens with test sparsity $s_{\mathrm{test}} \in \{4, 6, 8, 10, 12, 14, 16\}$ ([[golowich2025role]], Section 5.1). The measure is the accuracy on the parity token at test length and sparsity, in Figure 1 for $s_{\mathrm{train}} = 8, 10$ and in Figure 7 for the rest.

## Remarks

- The model is an actual transformer trained by gradient descent, but the task and the architecture are idealized: the guarantee the source pairs with this experiment (Theorem 4.3) is for a population-risk-minimizing learner over an idealized sparse functional attention class with realizability, and the experiment only checks consistency with it.
- The source does not report the initialization scheme of the experiment, so `initialization` is left unreported; it does report the optimizer and the schedule — the AdamW optimizer with learning rate $5\cdot 10^{-5}$ and weight decay $0.1$, a linear learning rate scheduler with 300 warmup steps (Appendix E) — which the Method section names, and the experiment therefore holds under [[Trained with AdamW and an explicit weight decay]]. The source does not name the loss of this experiment, so the `objective` part is left out: the theory section of the source fixes only a generic loss (its line 124), and the cross-entropy losses it names later belong to a different experiment (Section 5.3). The other assumption notes the experiment does meet are that the test lengths go beyond the training lengths and that the sparsity of the task is the quantity that changes between train and test.
- The statement is about the sparsity of the task's dependency structure, the number of tokens the answer depends on, and not about the sparsity of the weights of the trained network; it says nothing about pruning of weights, which is why it stands as partial evidence for [[Compression of a learned algorithm]] from the side of the task rather than of the model.
- For $s_{\mathrm{train}} \in \{10, 12\}$, larger sparsities within the training range already generalize worse than smaller ones. The source notes that its theoretical guarantee (Theorem 4.3) holds only while the training sparsity is at most a quarter of the training length, but that the threshold for actual transformers is likely different. (The source writes the training sparsity as `K_train`; the notation block here declares it as $s_{\mathrm{train}}$.)