---
type: assumption
axis: algorithm
summary: The run is trained by the Adam optimizer with the learning rate raised over a warm-up and then decayed along a cosine curve to the end of the run.
source: "[[kumar2024scaling]]"
locator: "Appendix A"
implies: ["[[Adam]]", "[[Cosine decay]]"]
review: draft
---

The training run uses the [[Adam]] optimizer and a cosine learning rate schedule: the learning rate rises over a warm-up period at the start of training and then follows a cosine curve down to the end of the run. The condition fixes the optimizer and the shape of the schedule, not the values of the peak learning rate, the length of the warm-up or the learning rate the curve reaches at the end, which are settings of one experiment and are given in the statement that names it.

```quote
We use a standard causal Transformer++ implementation: SwiGLU activations [Shazeer, 2020], RoPE embeddings [Su et al., 2021], RMSLayerNorm, Adam $\beta$ values of $(0.9,0.95)$. We adopt a cosine learning rate schedule with 10% warmup period and peak learning rate of 6e-4 for the smallest model and learning rates scaled with width and depth according to depth-$\mu$P for the larger models [Yang et al., 2022, Bordelon et al., 2023].
```

## Remarks

- The source gives the warm-up as 10 per cent of the run, the peak learning rate as 6e-4 for its smallest model, and the learning rates of its larger models scaled with width and depth by depth-$\mu$P (Appendix A).
- The source does not state the learning rate that the cosine schedule reaches at the end of a run, so this condition records the shape of the schedule and not its final value.
- [[Adam with a cosine learning rate schedule]] is the stronger condition, which adds that the curve decays ten times over the run; a run that meets it meets this one.
