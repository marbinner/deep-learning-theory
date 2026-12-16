---
type: result
summary: In arc-dsl program synthesis, compositional transfer across depths is asymmetric, weak, and saturates, so robust performance at depth d requires direct supervision at depth d.
rigor: empirical
provenance: published
source: "[[ma2026irreducible]]"
locator: "Section 3.4, Tables 8 and 9"
assumes: ["[[Arc-dsl program synthesis task (definition)]]"]
unreported: [objective, algorithm]
shows: []
excludes: []
uses: []
models: []
architectures: ["[[Transformers]]"]
about: ["[[Compositional generalization]]"]
review: draft
---

In arc-dsl program synthesis with Qwen3-8B, supervision at one depth transfers only weakly and asymmetrically to neighboring depths. Depth-3 supervision at 250 exemplars produces 6.0% depth-2 pass@64, while depth-2 supervision at 250 exemplars produces only 2.2% depth-3 pass@64. Depth-3 supervision without a lower-depth foundation yields near-zero performance (0.2%), compared with 3.2% when mixed with depth-1 and depth-2 data. Depth-3 generalization scales up to about 250 exemplars and then plateaus, weakly lifting depth-4 performance from 0.9% to 2.3% but plateauing by then; additional depth-3 data gives no further gain. The paper concludes that robust performance at a given depth requires explicit supervision at that depth, with weak propagation to one adjacent depth and saturation beyond.

```quote
We test whether compositional ability transfers across depths and find bidirectional but asymmetric transfer. Depth-3 supervision at 250 exemplars produces 6.0% depth-2 pass@64 (downward) while depth-2 supervision at 250 exemplars yields only 2.2% depth-3 pass@64 (upward), consistent with depth-3 programs containing depth-2 subtrees by construction. Depth-3 supervision without lower-depth foundation yields near-zero performance (0.2%), compared to 3.2% when mixed with d1=450, d2=100, indicating compositional learning is hierarchically dependent on lower-depth skills. Full results in Appendix Table 8.
```

## Method

The setting is the arc-dsl program synthesis task of [[Arc-dsl program synthesis task (definition)]] with Qwen3-8B and evaluation at 500 held-out tasks per depth (pass@64). Depth-2 supervision is held at 450 depth-1 plus 100 depth-2 examples while depth-3 examples are varied from 0 to 500; depth-4 transfer is replicated across three paired seeds. The same study reports that RL from a supervised checkpoint maintains but does not extend compositional performance (Section 3.3).

## Remarks

- The source reports bidirectional but asymmetric transfer: deeper supervision helps a shallower depth more than shallower supervision helps a deeper depth, which it reads as consistent with depth-3 programs containing depth-2 subtrees by construction.
- The result concerns the program-synthesis DSL and a fixed supervised fine-tuning recipe; the paper leaves open whether depth-progressive training or process rewards could transfer more strongly across depths.
