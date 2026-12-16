---
type: result
summary: "With the incrementally trained backbone fixed, re-aligning only the language-model head recovers 96–99% of the gap to joint training for replay and distillation methods and 74.6% for sequential fine-tuning."
rigor: empirical
provenance: published
source: "[[kim2026revisiting]]"
locator: "Section 6, Finding 4, Table 3"
assumes: ["[[Seven sentence-level classification datasets in incremental streams]]", "[[Incremental learning of one model on a sequence of tasks]]", "[[Head-only re-alignment on a frozen backbone]]", "[[Cross-entropy loss]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization]
about: ["[[Feature erasure versus readout drift]]"]
review: draft
---

With the incrementally trained backbone frozen, re-optimizing only the language-model head recovers much of the gap between standard incremental learning and joint training. Over three decoder backbones and five benchmark groups, the task-adaptive variant recovers $98.5\%$ of the gap for L2KD, $96.0\%$ for LAMOL_KD and $96.6\%$ for PCLL, against $74.6\%$ for plain sequential fine-tuning (Base). For Base, standard average accuracy is $11.07$ and rises to $74.73$ after head re-alignment, while joint training averages $96.38$, leaving a residual of $21.65$; the residual is near zero on TACRED and about 44 points on FewRel for every backbone. For L2KD, standard average accuracy is $40.72$ and rises to $95.56$, with average backward transfer improving from $-42.75$ to $-1.76$ (Table 3, Section 6).

```quote
With the incrementally trained backbone fixed, re-aligning only the LM head recovers 96–99% of the gap to joint training for replay- and distillation-based methods but only about three quarters for Base, whose unrecovered residual concentrates on specific streams such as FewRel.
```

## Method

Empirical. The diagnostic freezes the backbone after an incremental learner has trained it sequentially on the benchmark stream and re-optimizes the language-model head with cross-entropy on the label token, using AdamW with learning rate $5 \times 10^{-4}$ for 3 epochs. In the task-adaptive variant reported in Table 3, the head is adapted on the training split of the current task before that task is evaluated and restored afterwards; this is an oracle-style diagnostic of recoverable performance, not standard class-incremental evaluation. The source averages over three decoder backbones and five benchmark groups and reports the head-realignment gap and the residual to a joint-training reference of average accuracy $96.38$ (Section 6, Appendix F.1).

## Remarks

- The task-adaptive protocol uses task-specific training data at evaluation time, which is why the source calls it oracle-style and not a deployable continual-learning method (Section 6, Threats to interpretation; Limitations).
- A large gap means that the loss of standard accuracy is not fully explained by representation erasure; the residual gap is what head-only re-alignment does not remove (Section 6).
- The source also reports post-hoc re-alignment with a small replay buffer, where the head is adapted once per checkpoint without task-specific data (Appendix F.2, Table 19; see [[Post-hoc head re-alignment with one example per class recovers part of forgetting on Llama 3.2 1B]]).
