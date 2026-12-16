---
type: result
summary: "On Llama-3.2-1B, re-aligning the language-model head once per checkpoint with about one example per class raises standard average accuracy from 35.92 to 59.72 across four dataset-method pairs."
rigor: empirical
provenance: published
source: "[[kim2026revisiting]]"
locator: "Appendix F.2, Table 19"
assumes: ["[[Incremental intent and relation classification streams]]", "[[Incremental learning of one model on a sequence of tasks]]", "[[Head-only re-alignment on a frozen backbone]]", "[[Cross-entropy loss]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization]
about: ["[[Feature erasure versus readout drift]]"]
review: draft
---

On Llama-3.2-1B, re-aligning only the language-model head once per checkpoint with a small replay buffer of roughly one example per class improves standard class-incremental accuracy across four dataset–method pairs. Average standard accuracy over the four pairs rises from $35.92$ to $59.72$, backward transfer from $-69.74$ to $-17.10$, while forward transfer falls from $94.33$ to $70.65$. For the individual pairs: Banking77 with Base rises from $26.98$ to $50.55$; CLINC150 with Base from $47.56$ to $67.49$; TACRED with DER++ from $35.44$ to $59.13$; and TACRED with Base from $33.68$ to $61.69$. The head is restored after evaluation, no task-specific adaptation is performed, and no data from future tasks are accessed (Appendix F.2, Table 19).

```quote
Table 19: Deployable post-hoc JLT on Llama-3.2-1B. The head is re-aligned once per checkpoint with a small replay buffer of roughly one example per class and restored after evaluation; no task-specific adaptation is performed. Numbers are standard CIL metrics.
```

## Method

Empirical. The source trains Llama-3.2-1B incrementally for 5 epochs per task with Base or DER++ on streams from Banking77, CLINC150 and TACRED. After each task checkpoint, a buffer draws as many examples per seen task as the task has classes from its shuffled training loader (rounded up to whole batches), giving 8, 12 and 12 examples per task for TACRED, Banking77 and CLINC150 and 64, 84 and 180 examples in total at the final checkpoint. Only the output embedding is trained, for 3 epochs with AdamW at learning rate $5 \times 10^{-4}$, weight decay $0.01$ and batch size 4, on answer-token cross-entropy; the backbone stays frozen in evaluation mode, and the original head is restored after evaluation. Results use one seed (42) and separate baselines from the task-adaptive tables.

## Remarks

- The recovery is partial: average accuracy is $59.72$ and backward transfer remains $-17.10$ in the four Llama-3.2-1B dataset–method pairs (Appendix F.2, Table 19).
- The buffer is comparable to one example per class but is redrawn at each checkpoint and must be available at evaluation; this is the same rehearsal assumption as Experience Replay, not a memory-free method (Appendix F.2).
- The paper calls this variant deployable under its rehearsal assumption, in contrast to the oracle-style task-adaptive JLT in [[Re-aligning the output head recovers most of the forgetting gap of continual language models]].
