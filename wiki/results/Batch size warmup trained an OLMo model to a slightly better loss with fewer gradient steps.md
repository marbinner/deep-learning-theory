---
type: result
summary: Raising the batch size whenever a measured critical batch size has doubled trained OLMo 1B to a slightly lower loss than a small-batch control with 43% fewer gradient steps, and a better loss than a large fixed batch.
rigor: empirical
provenance: published
source: "[[merrill2025critical]]"
locator: "Section 3.3, Figure 2 and Section 4.1 to Section 4.3, Table 1 and Figure 4"
about: "[[Critical batch size]]"
models: []
architectures: ["[[Transformers]]"]
assumes: ["[[Adam]]", "[[Dolma]]"]
unreported: [target, initialization, objective]
review: draft
---

Measuring the [[Critical batch size (definition)|critical batch size]] $B^\star_t$ at checkpoints of pre-training and doubling the batch size at every point where it has doubled, with the base learning rate scaled by the square root of the batch size, trained an OLMo 1B transformer to a lower loss than two controls on a 608B-token run: after pre-training, 2.5891 against 2.6057 for a small-batch control held at $B = 1024$ and 2.5962 for a large-batch control held at $B = 4096$, and after mid-training that anneals the learning rate to zero, 2.5433 against 2.5486 and 2.5506. The batch size warmup run used 43% fewer gradient steps than the small-batch control; the large-batch control used 75% fewer and the source says of it that "The large-batch control now achieves the worst overall loss", a statement it makes after mid-training and of the three runs as a whole. The measured critical batch size at the checkpoints of the 1B and the 7B model started near zero, grew rapidly within the first 50k tokens and then plateaued around 4096 documents of 4096 tokens, and the two doubling points of the schedule, 2048 by 168B tokens and 4096 by 503B, were read off that measurement by hand.

```quote
We compare batch size warmup to the small and large-batch controls at two points: first, after the pretraining stage and, second, after the mid-training stage that anneals the remaining learning rate down to 0.
After pretraining, batch size warmup reaches lower loss than both controls, as shown in Figure 2 and Table 1, outperforming the small-batch control in loss by a margin of 0.0166.
After mid-training, batch size warmup still slightly outperforms the small-batch control in loss, this time by a smaller margin of 0.0053.
The large-batch control now achieves the worst overall loss.
Overall, batch size warmup slightly exceeds the small-batch control in loss while using 43% fewer gradient steps.
In contrast, the large-batch control uses 75% fewer gradient steps, but its final loss degrades compared to the small-batch control.
Thus, we find batch size warmup is a reliable method to train with fewer gradient steps without degrading final loss.
```

## Method

Three runs of OLMo 1B with the default pre-training hyperparameters, on the OLMo pre-training data (Section 4.2): batch size warmup, starting at $B = 1024$ and doubling at the two thresholds read from the branched-training measurements of Section 3; a small-batch control at $B = 1024$ with base learning rate $\eta = \sqrt{2} \cdot 0.0004$; and a large-batch control at $B = 4096$ with $\eta = 2\sqrt{2} \cdot 0.0004$, the square-root rule for the base learning rate applied at each doubling. Each run pre-trains for 608B tokens with the learning rate schedule of the original longer run, which the source says is a cosine schedule (Section 4.1); loss is averaged over the past 10B tokens, and mid-training anneals the remaining learning rate to zero over 50B tokens at a fixed batch size (Sections 4.2 and 4.3). Table 1 gives the losses after pre-training and after mid-training and the percentage of gradient steps saved; Table 2 gives bits-per-byte on downstream tasks and cross-entropy on C4 and on the Pile, on which the warmup run is broadly competitive with the small-batch control. All three runs use the OLMo 1B pre-training corpus, Dolma (Sections 3.2 and 4.2); the source makes no comparison across corpora.

## Remarks

- The quoted passage is Section 4.3; the numbers are Table 1 of the source, and the schedule is set out in Section 4.1.
- The two doubling thresholds were picked by hand from a preliminary set of measurements; the source states that its measurements changed slightly afterwards, that it did not restart the runs because it does not think the results are sensitive to a precise choice of threshold, and that a systematic method for choosing the thresholds would be useful (footnote 11 of the source).
- The critical batch size enters the rule only through its order of magnitude: the source chooses to double at powers of two because a closer match is not clearly useful and because the number of GPUs has to divide the batch size (Section 4.1).
- One model family and one data size for the runs themselves: all three runs are OLMo 1B on the same pre-training data, and the CBS measurement behind the schedule covers OLMo 1B and OLMo 7B. The source does not report a 7B warmup run and does not say why it did not make one; the statement covers the 1B runs only.
- The `models` list is empty because the runs are of one released model, OLMo 1B, which is not a page of this wiki.
- The source says the method is compatible to overlay with existing learning-rate schedules; the models it uses follow a cosine schedule (Section 4.1).
