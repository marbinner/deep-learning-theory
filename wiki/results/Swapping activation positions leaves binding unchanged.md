---
type: result
summary: "In LLaMA-30b on the capitals binding task, moving or swapping the positions of entity or attribute activations changes the model's binding little and only gradually."
rigor: empirical
provenance: published
source: "[[feng2024binding]]"
locator: "Section 3.2, Position independence"
about: ["[[Entity binding]]"]
assumes: ["[[Binding task]]", "[[Autoregressive next-token objective]]"]
unreported: [initialization, algorithm, regime]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

On the capitals instance of a [[Binding task]] with two entity-attribute pairs, [[feng2024binding]] intervene on the rotary position embeddings of LLaMA-30b so that the position of one entity activation moves through the position of the other, and repeat the intervention for attribute activations. Had the binding information been encoded in position, swapping the two positions would switch the model's beliefs; instead the mean log probabilities for entities change almost not at all, and those for attributes change a little along a gradual trend that the paper reads as a position-dependent bias. The source reports this as position independence, the second prediction of the [[Binding ID mechanism]].

```quote
We next turn to position independence, which is the other property we expect LMs implementing the binding ID mechanism to have. This says that permuting the order of the $Z_{E_{k}}$ and $Z_{A_{k}}$ should have no effect on the output, because the LM looks only at the binding IDs and not the positions of entities or attributes activations. [...] Results are shown in Fig. 4. As predicted under position independence, position interventions result in little change in model behavior. Consider the swapped condition at the green line. Had the binding information been entirely encoded in position, we expect a complete switch in beliefs compared to the control condition. In reality, we observe almost no change in mean log probs for entities and a small change in mean log probs for attributes that seems to be part of an overall gradual trend.
```

## Method

The intervention uses the fact that rotary position embeddings enter at every layer, so changing the rotation applied at one position changes the apparent position of its activation without injecting a new residual-stream vector. The source moves one entity or attribute activation through the positions of the other and measures mean log probabilities at each step; it reports the trend as a position-dependent bias because it raises the probabilities of attributes shifted to later positions regardless of which entity is queried, and it calibrates it with median-calibrated accuracy (Appendix C).

## Remarks

The result is an observation on LLaMA-30b and the capitals task. The source notes that a small position-dependent effect remains and interprets it as a bias rather than evidence against position independence; it leaves a prediction of that bias from RoPE's parameters to future work.
