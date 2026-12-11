---
type: result
summary: Training autoregressive transformers with a cosine schedule, decaying the learning rate tenfold over a cycle that matches the training tokens, gives the best final loss.
rigor: empirical
provenance: published
source: "[[hoffmann2022training]]"
locator: "Section 3.1 and Appendix B"
about: ["[[Learning rate schedules and warmup]]"]
assumes: ["[[Cosine decay]]"]
architectures: ["[[Transformers]]"]
unreported: [data, target, initialization, objective, regime]
review: draft
---

[[hoffmann2022training]] train over 400 autoregressive [[Transformers|transformer]] language models, from under 70 million to over 16 billion parameters, on 5 billion to over 400 billion tokens ([[Chinchilla]] on the MassiveText corpus, the same dataset as Gopher), with a [[Cosine decay|cosine]] learning-rate schedule, and report:

- When training a model over $D$ tokens, the cosine cycle length should be chosen so that the learning rate decays by a factor of $10\times$ over approximately $D$ tokens; all the selected points of their envelope lie within the last 15% of training.
- The difference between decaying by $10\times$ and decaying to $0.0$ over the same number of steps is small, though the $10\times$ decay is slightly more performant; decaying by less, $5\times$, is clearly worse.
- Setting the cosine cycle length too much longer than the target number of training steps results in sub-optimally trained models: overestimating the number of training steps beyond 25% leads to clear drops in performance. These are measurements on the Approach 1 runs, whose models range from 70M to over 10B parameters (Section 3.1; the distinction from Approach 2's 16B is Section 3.2, footnote 5).

The optimizer of the scaling runs is not stated in the paper; Chinchilla was trained with [[AdamW]] rather than [[Adam]] (Section 4.1), and Gopher with Adam (Appendix G).

```quote
Note that all selected points are within the last 15% of training. This suggests that when training a model over $D$ tokens, we should pick a cosine cycle length that decays $10\times$ over approximately $D$ tokens—see further details in Appendix B. [...] We find the difference between decaying by $10\times$ and decaying to 0.0 (over the same number of steps) to be small, though decaying by a factor of $10\times$ to be slightly more performant. Decaying by less ($5\times$) is clearly worse. [...] We find that overestimating the number of training steps beyond 25% leads to clear drops in performance.
```

> [!notation]
> - $D$ — the number of training tokens of a run; the source writes it `D`.

## Method

For each parameter count the paper trains four models, decaying the learning rate by a factor of $10\times$ over a horizon measured in training tokens that ranges by a factor of $16\times$ (Section 3.1); the loss at the end of each run is compared across cycle lengths, and the envelope of minimal loss per FLOP is extracted to estimate the optimal model size for a compute budget (Figure 2). The 10×-decay rule is stated in Section 3.1 and examined in Appendix B, where the cycle length is varied from 1 to 5 times the target number of training steps (Figure A1).

## Remarks

- The result is empirical and tied to the setup of the paper: autoregressive transformers trained on MassiveText, with the loss as the measure. The comparisons of cycle length are made within the runs of the scaling analysis of Approach 1, whose optimizer the paper does not state (Appendix B, Figure A1); the paper compares decay factors and cycle lengths, not other decay shapes, though Appendix G separately compares Adam with AdamW on smaller models and finds AdamW outperforms Adam independent of the learning rate schedule.
- The claim is about the *decay factor and the cycle length*; the paper says nothing about warmup.
- The 25% overshoot bound is a measurement on the Approach 1 runs, whose models range from 70M to over 10B parameters (Section 3.1; the distinction from Approach 2's 16B is Section 3.2, footnote 5); the 16-billion-parameter ceiling belongs to Approach 2, which does not vary the cycle length. The paper does not claim its schedule findings extend beyond the runs it trained.
- The data axis is unreported because the paper makes no comparison across corpora for this schedule: all runs use MassiveText (Appendix A, Table A1), and the C4 and GitHub checks of Appendix C concern the scaling exponents, not the schedule. The target is unreported because the objective is the standard next-token prediction loss, which the paper does not vary.