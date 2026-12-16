---
type: result
summary: "Deep transformers trained for next-token prediction on Zipf random hierarchy models follow the asymptotic scaling law of the uniform model for all tested Zipf exponents."
rigor: empirical
provenance: published
source: "[[cagnetta2025learning]]"
locator: "Section 5.2, Figure 6"
assumes: ["[[Random hierarchy model with Zipf-distributed production rules]]", "[[The production rules at the bottom level have a Zipf distribution]]", "[[Cross-entropy of the next token]]", "[[Adam]]"]
unreported: [initialization]
shows: ["[[Power-law scaling of the test loss]]"]
models: ["[[Random hierarchy model]]"]
architectures: ["[[Transformers]]"]
about: ["[[Learning rare branches of a hierarchy]]"]
review: draft
---

Deep [[Transformers|transformers]] trained for next-token prediction on a [[Random hierarchy model with Zipf-distributed production rules|Zipf random hierarchy model]] display learning curves whose asymptotic decay agrees with the scaling law of the uniform model, with exponent $\log(v^{s-1}/q)/(2\log q)$ independent of the Zipf exponent $a$. The source varies the production-rule distribution from the uniform case to the limit in which all probability mass is concentrated on one rule and finds that the asymptotic decay is the same power law in every case, in agreement with [[The Zipf distribution does not change the scaling exponent of next-token prediction on a random hierarchy model|the predicted exponent]].

```quote
We confirm this prediction empirically in Fig. 6, showing the learning curves of deep transformers trained on RHM data for several distributions of production rules, from the uniform case of (Cagnetta & Wyart, 2024) to the extreme case where all the probability mass of the $f_{k}$’s is concentrated on one production rule. The asymptotic decay of the learning curves agrees with Eq. 12, highlighted in the figure by a red dashed line.
```

## Method

The networks are stacks of standard multi-head self-attention layers without residual connections, layer normalization or position-wise feed-forward layers, with 16 heads, embedding dimension equal to 16 times the vocabulary size, a learnable linear input projection and learnable positional encodings. They are trained with the Adam optimizer and a warm-up scheduler that brings the learning rate to $10^{-2}$ within the first $16$ training steps; the number of heads is chosen large enough for the training loss to reach $10^{-3}$ (which gives $16$ heads), the batch size, as for the CNNs (where convergence is the training cross-entropy reaching $10^{-2}$), is set to the lowest value allowing convergence, and a validation set of size $2^{17}$ selects the best model along training. The experiments use $D = 4$ layers, $s = 2$, $v = 32$, $q = 8$, and vary the Zipf exponent $a$ from the uniform case to $a \to \infty$, where each bottom-level nonterminal has only one production rule; each point is averaged over $8$ independent instances of the model and network initialization (Section 5.2, Figure 6, and Appendix A.2).

## Remarks

- The source writes `L` for the depth, `m` for the number of rules per symbol, `n_h` for the number of heads, `d_{emb}` for the embedding dimension and `f_k` for the rule probabilities; this note writes $D$, $q$, and the widths in words. The source's `a\to\infty` limit puts all probability on one production rule.
- The statement is an observation on the depth-four transformers and sizes of Figure 6; the source reports no weight initialization for these networks, hence the `unreported` initialization.
- The source removes residual connections, layer normalization and feed-forward layers from the transformers and reports that this does not affect performance on the model data (Appendix A.2).
