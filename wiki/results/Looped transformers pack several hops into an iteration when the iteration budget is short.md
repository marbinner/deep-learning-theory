---
type: result
summary: Under outcome-only supervision on permutation traversal, looped models take about one hop per iteration when budget allows and pack several hops per iteration when the iteration budget is short.
rigor: empirical
provenance: published
source: "[[sesodia2026inside]]"
locator: "Section 5, Figure 5"
assumes: ["[[Permutation traversal task]]", "[[Outcome-only supervision]]", "[[Looped transformer (definition)]]", "[[AdamW]]", "[[Zero-initialized attention and MLP output projections of a looped block]]"]
shows: []
architectures: ["[[Transformers]]"]
about: ["[[Looped transformers]]"]
review: draft
---

On directed permutation traversal with eight hops and no intermediate-hop supervision, looped transformers trained at a fixed iteration budget form a staircase of successive intermediate nodes: in most seeds they take about one hop per iteration when the iteration budget allows, roughly following the identity line when budget equals hops, and pack several hops into a single iteration when the budget is shorter than the hop count. Linear probes decode the intermediate nodes in hop order, and activation patching shows that the model uses those states for its answer (Section 5, Figures 4 and 5).

```quote
Thus, in most seeds, a looped model takes about one hop per iteration when its budget allows, and packs several hops into an iteration when it does not.
```

## Method

The task is directed permutation traversal on a cycle of 16 nodes with hop count up to 15, presented as a shuffled edge list with a query start node and hop count (Section 3.1). Looped blocks of `L` layers are iterated `T` times, written `L x T`, with width 256, 8 heads, pre-norm RMSNorm, SwiGLU MLPs, rotary position embeddings, a learnable iteration embedding and zero-initialized attention and MLP output projections; no input reinjection or intermediate readouts are used (Section 3.2; Appendix A). Models are trained from scratch for 100k steps with AdamW at peak learning rate $10^{-3}$, warmup 1000 steps and cosine decay to a tenth, batch 120 prompts, weight decay 0.01 and gradient clipping at norm 1, using a hop curriculum up to 15 and final-layer next-token cross-entropy only (Sections 3.2 and 3.3; Appendix A). For the eight-hop analysis, the budget exceeds, equals and falls short of hops in the `2 x 16`, `4 x 8` and `8 x 4` models; linear probes read the residual stream at every state level for each hop and a hop is called decodable at probe selectivity 0.5 (Section 3.4; Sections 3.2 and 5, Figure 5). The quote summarizes the onset patterns across the three budgets over the probed seeds; the logit lens tracks every hop in only one seed per budget, while probes decode every hop in most seeds at four hops (Section 5; Appendix B).

## Remarks

- The staircase is probed mainly on four selected configurations and a single task; the source notes that its generality to tasks mixing retrieval with computation or natural language is open (Section 6).
- The model's own output head tracks every hop in only one seed per budget, and activation patching fails in some seeds for the longer budget, so the probe evidence is stronger than the output-head evidence (Section 5; Appendix C).
- A looped model with a shorter iteration budget solves the task by packing several hops into each iteration, so one iteration need not correspond to one algorithmic step (Section 5).
