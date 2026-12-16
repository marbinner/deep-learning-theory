---
type: result
summary: "In 185 two-site captures from GPT-2 small, Qwen3-8B and Qwen3.5-9B on five language tasks, the edge-predicted interaction has over ten times larger held-out energy under joint than single-site patching in 171/185."
rigor: empirical
provenance: published
source: "[[kadu2026what]]"
locator: "Section 4, and Appendix D"
assumes: ["[[Clean and corrupted prompt pairs]]", "[[Causal language modeling on natural text]]"]
unreported: [initialization, algorithm]
uses: ["[[Patching chart]]", "[[Blind space]]"]
about: ["[[Activation patching]]"]
architectures: ["[[Transformers]]"]
review: draft
---

In 185 screened two-site captures from [[GPT-2]] small, [[Qwen3-8B]] and [[Qwen3.5-9B]] on five language-model tasks — indirect object identification, induction, capital, greater-than and agreement, forming ten model–task cells — each site is summarised by one coordinate in a [[Patching chart|patching chart]] and the mechanism class is the cubic polynomials in the two coordinates. In every capture both the recompute single-site design and the matched joint design have full numerical rank on the recorded states in this cubic class, so neither is exactly blind to any direction. Even so, the interaction predicted by the edge from intervention states alone has a held-out joint-to-single-site energy ratio above ten in 171 of 185 captures, and exceeds the 95th percentile of 200 random directions drawn in the same capture in 180 of 185 captures. The analysis is a post hoc re-analysis of screened captures that share prompts and tasks, so the counts are consistency checks and no population claim is made.

```quote
On an affine edge each arm supplies one factor of $g_{R}=(a-a_{0})(b-ma-c)$, so $g_{R}$ can be estimated from intervention states alone: $a_{0}$ from the arm where $B$ is patched, and $(m,c)$ from a least-squares fit of $b$ on $a$ along the arm where $A$ is patched, both on training rows. No readout enters, and the direction is not chosen to separate the families. Its held-out ratio exceeds ten, one order of magnitude, in $171/185$ captures. Because random directions can also reach ratios near ten, we also compare $g_{R}$ with each capture’s own random baseline: in $180/185$ captures its ratio exceeds the 95th percentile of $200$ random directions in that capture (cell medians of that percentile range from $7.02$ to $11.4$).
```

## Method

A capture is one run for a pair of attention-layer outputs and a seed; the 185 captures come from GPT-2 small, Qwen3-8B and Qwen3.5-9B on five tasks, forming 10 model–task cells (Section 4 and Appendix D). Each site is projected on the unembedding difference of the task's two answer tokens and rescaled to unit variance. The single-site family patches one site while the other is clean or recomputed, over 32 donors and 7 interpolation coefficients in $[-0.5, 1.5]$, giving 448 rows; the matched joint family has 256 rows on the same coefficient grid in a sparse pairing of donors and coefficients, not a full product grid. Rows are split in half, directions are estimated on one half and scored on the other. Captures whose joint readout has standard deviation below 0.15 are excluded by the readout screen, the only use of readouts in the geometry analysis of Section 4. The direction compared with random directions is estimated from the intervention states alone from a least-squares fit of the edge on training rows; no readout enters its definition. The source notes that the captures were collected and inspected before the analysis was fixed, and reports stricter checks with donor indices, prompt groups and synthetic data in Appendices H to J.

## Remarks

The source warns that the result concerns how visible a candidate interaction would be for pairs of attention-layer outputs in one chart; it does not say whether the network departs from additivity, and Section 5 measures that departure directly on specific heads without a chart. One coordinate per site is a projection of a high-dimensional output, and a chart can itself discard an interaction (Section 7).
