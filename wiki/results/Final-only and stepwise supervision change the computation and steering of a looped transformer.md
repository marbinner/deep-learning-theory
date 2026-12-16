---
type: result
summary: In matched graph-walk models, changing final-only to stepwise supervision changes what an unsteered loop does and which hop transitions a frozen loop can be steered to perform.
rigor: empirical
provenance: published
source: "[[wu2026shared]]"
locator: "Section 6 and Appendix E"
assumes: ["[[Graph walk task]]", "[[Paired final-only and stepwise supervision of loop outputs]]", "[[Looped transformer (definition)]]", "[[AdamW]]"]
unreported: [initialization]
shows: []
architectures: ["[[Transformers]]"]
about: ["[[Looped transformers]]"]
review: draft
---

In five matched pairs of ten-node looped graph-walk models that share initialization, inputs, architecture and update budget, changing only final-only versus stepwise supervision changes both unsteered behavior and which transitions a linear map on the entering hidden state can steer through one frozen loop. Unsteered final-only models retain the answer at loop 8, whereas unsteered stepwise models advance one hop. With the fitted map, one-hop accuracy is 100% for stepwise models and 66.5% for final-only models, while the ordering reverses for two hops: accuracy is 50.5% for final-only models and 13.2% for stepwise models, with every final-only pair higher at two hops (Section 6, Figure 7; Appendix E).

```quote
Supervision changes both unsteered behavior and steering accuracy (Figure 7). Unsteered final-only models retain the answer, whereas stepwise models advance one hop. With $J$, one-hop accuracy is 100% for stepwise models and 66.5% for final-only models. The ordering reverses for two hops: accuracy is 50.5% for final-only models and 13.2% for stepwise models. Final-only models have higher two-hop accuracy in all five pairs.
```

## Method

Each backbone repeats a two-layer transformer block for eight loops (D8L8) on ten-node graph walks, with hidden dimension 256, four attention heads, MLP dimension 1024 and no dropout; the five pairs use seeds 0 to 4 (Appendix E.1). Every query requests the eight-hop target $f_G^8(s)$, and intermediate targets $f_G^k(s)$ exist for loops 1 through 7. The final-only objective is cross-entropy at loop 8; the stepwise objective adds the average cross-entropy at loops 1 through 7 with coefficient $1/7$ (Section 6; Appendix E.1). Both arms use 20,000 AdamW updates, batch size 512, learning rate $3\times 10^{-4}$, weight decay 0.3, 500 warmup updates and cosine decay, with gradients through all eight loops; the intermediate terms change total loss and gradient scale, which are not normalized to match the final-only arm (Appendix E.1). After freezing each backbone, separate maps for staying, advancing one hop and advancing two hops act on the state after loop 8 and are followed by one frozen loop; the map family and fitting protocol are the same in both arms. Accuracy is averaged over two map fits per backbone and over the five pairs (Section 6; Appendix E).

## Remarks

- The comparison changes the objective without matching total loss or gradient scale between arms, and the source does not report the initialization distribution beyond saying that pairs share it (Appendix E.1).
- The source reports a parallel comparison on Ouro-2.6B antonym cancellation in which the two supervision strategies also produce different readout trajectories and different steering accuracy (Section 6).
- The source interprets the dependence as evidence that the steering map selects transitions already learned by the backbone rather than creating a new algorithm (Sections 6 and 7).
