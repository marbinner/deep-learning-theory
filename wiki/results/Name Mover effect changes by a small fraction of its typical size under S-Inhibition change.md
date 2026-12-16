---
type: result
summary: On the S-Inhibition to Name Mover edge of IOI in GPT-2 small with the Name Mover output forced, the transport contrast has median RMS 0.00709 logits, 2.62% of its typical effect, over 31 published captures.
rigor: empirical
provenance: published
source: "[[kadu2026what]]"
locator: "Section 5, Table 1; Appendix D"
assumes: ["[[Indirect object identification task]]", "[[Causal language modeling on natural text]]"]
unreported: [initialization, algorithm]
about: ["[[Activation patching]]"]
uses: ["[[Activation patching (definition)]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On the S-Inhibition to Name Mover edge of the [[Indirect object identification task|indirect object identification]] circuit of [[wang2023interpretability]] in GPT-2 small, with the Name Mover's output forced, the source executes the two interventions that single-site [[Activation patching (definition)|activation patching]] omits. On three base prompts, 31 of 36 published captures pass the readout screen and run without error. Across those captures, the root-mean-square transport contrast over the 256 joint states has median 0.00709 logits, which is a median 0.427% of the Name Mover's B-arm swing and 2.62% of its typical effect. The median of the within-capture maximum absolute contrast is 17.4% of the typical effect, and no exploratory contrast exceeds about 0.30 logits. The analysis was chosen after seeing the data, so it is exploratory. The transport contrast is zero for any readout that adds the two sites' effects separately, so a small value measures how close the readout is to additive on the executed corners.

```quote
The median RMS is $0.00709$ logits. Dividing by each capture’s own swing or typical effect gives median percentages of $0.427\%$ and $2.62\%$. The RMS averages over the joint states of each capture, so single states can be larger. The median of the within-capture maxima of $|T_{C}|$ is $17.4\%$ of the typical effect, and no exploratory contrast exceeds about $0.30$ logits. We chose this analysis after seeing the data, so it is exploratory.
```

## Method

The source pairs four S-Inhibition heads with three Name Movers, giving twelve published head pairs, and replaces the S-Inhibition heads with four early heads with no claimed IOI role as controls, paired with the same Name Movers (Section 5, Design). A head pair on one prompt is a capture; 36 published and 36 control captures were designed on three base prompts, and 31 published and 28 control captures passed the readout screen and ran without error. Each capture executes the single-site arms, the clamped arm and 256 joint states. The readout screen requires the standard deviation of the joint readout to be at least 0.15 (Appendix D). The transport contrast compares the Name Mover's effect with its output forced across combinations of the two heads' outputs, so it measures departure from additivity of the readout at the executed corners. The Name Mover's effect is measured against two scales: its B-arm swing, the range of its effect over the 32 donors and 7 coefficients on the arm where B is patched, with median 1.65 logits and never below 0.67 logits; and its typical effect, the mean absolute per-donor effect at coefficient near 1, with median swing-to-typical-effect ratio 6.47 (Section 5 and Appendix L).

## Remarks

The design forces the Name Mover's output, so it does not test the query pathway by which S-Inhibition changes what the Name Mover writes, and the source says it does not contradict the mechanism found by [[wang2023interpretability]] with path patching (Section 5). The result is exploratory because the analysis was chosen after seeing the data, the within-capture average can hide larger single states, and the comparison with control heads is unresolved (discussed in the paper's preregistered replication). A cubic model fitted to single-site data fails to predict the transport contrast; its median held-out RMS error is 7.45 logits against 0.010 for predicting zero on the first donor partition (Section 5).
