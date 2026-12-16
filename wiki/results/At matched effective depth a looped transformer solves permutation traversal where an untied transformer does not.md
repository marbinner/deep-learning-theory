---
type: result
summary: At matched effective depth and identical training, a looped 4x8 transformer solves permutation traversal in all seeds while an untied 32-layer transformer never does at the faster learning rate.
rigor: empirical
provenance: published
source: "[[sesodia2026inside]]"
locator: "Section 4, Table 1"
assumes: ["[[Permutation traversal task]]", "[[Outcome-only supervision]]", "[[Looped transformer (definition)]]", "[[AdamW]]", "[[Zero-initialized attention and MLP output projections of a looped block]]"]
unreported: []
shows: []
architectures: ["[[Transformers]]"]
about: ["[[Looped transformers]]"]
review: draft
---

At matched effective depth (equal total layer evaluations per forward pass) and identical training, a looped transformer with a four-layer block iterated eight times solves directed permutation traversal at 16 nodes in every seed, whereas an untied 32-layer transformer with eight times the parameters never does at learning rate $10^{-3}$. The untied model succeeds only with a lower learning rate (four of five seeds at $3\times 10^{-4}$) or with auxiliary supervision of its intermediate layers (two of five seeds at $10^{-3}$); at the lower rate the looped model still solves in every seed and reaches the solution sooner on average (Section 4, Table 1).

```quote
For instance, a looped transformer with a four-layer block iterated eight times solves the task in every seed, while an identically trained untied transformer of the same effective depth never does, succeeding only with a lower learning rate or supervision of its intermediate layers.
```

## Method

Directed permutation traversal on a 16-node cycle is trained and evaluated on hop counts 1 to 15 with five queries per prompt and a hop curriculum that holds the hop count at 1 for 7k steps and then widens to 15 by 30k steps (Sections 3.1 and 3.3). Both model families are decoder-only transformers with width 256, 8 heads, pre-norm RMSNorm, SwiGLU MLPs and rotary position embeddings; the looped $4\times 8$ model adds an iteration embedding and zero-initializes the attention and MLP output projections of its shared block, while the untied 32-layer baseline keeps the default initialization (Section 3.2; Appendix A). Both are trained from scratch for 100k steps with AdamW at peak learning rate $10^{-3}$ unless stated, weight decay 0.01, gradient clipping at 1, warmup 1000 steps and cosine decay to a tenth, using next-token cross-entropy read from the final layer only, with five seeds per configuration (Sections 3.2, 3.3 and 4; Appendix A). The main comparison is at effective depth 32; the parameter counts are 3.22M for the looped $4\times 8$ model against 25.72M for the untied 32-layer model (Section 3.2). A seed solves the task when its final training-time evaluation reaches accuracy at least 0.8 on every hop length from 1 to 15; the evaluations every 4k training steps score the digits of the last query's answer, under teacher forcing, on 8,000 fresh prompts (Section 3.3; Appendix A). The learning-rate comparison uses $3\times 10^{-4}$ and $10^{-4}$, and the auxiliary-loss variant adds next-token loss at layers 8, 16 and 24 with total weight 0.3 at learning rate $10^{-3}$ (Section 4, Table 1). At 32 nodes and learning rate $3\times 10^{-4}$, the untied 32-layer model never gets past the first hop in its three seeds, while the looped $4\times 8$ model solves the first six hops in one of its three seeds (Section 4, Table 1).

## Remarks

- Both families share the same layer-evaluation budget per step, but the looped model saves parameters through weight tying and includes an iteration embedding; the comparison is between complete training configurations (Sections 3.2 and 4).
- The source notes that the looped model learns the task over a wider range of learning rates and that the untied model can also represent a solution, since it succeeds with a lower rate or auxiliary supervision (Section 4; Section 6).
- The experiment is on one synthetic task, dePo, with probes of selected configurations only; whether weight tying gives the same advantage on tasks mixing retrieval with computation or on natural language is not tested (Section 6).
