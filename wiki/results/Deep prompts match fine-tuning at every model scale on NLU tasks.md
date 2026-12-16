---
type: result
summary: "Deep prompt tuning of a frozen model — prompts prepended at every layer, 0.1% to 3% of the parameters — matches fine-tuning on SuperGLUE from 335M to 10B parameters and on sequence labeling tasks."
rigor: empirical
provenance: published
source: "[[liu2022ptuning]]"
locator: "Section 4, Tables 2 and 3"
assumes: ["[[Soft prompt]]", "[[Model weights frozen during adaptation]]"]
unreported: [initialization, objective, data, target]
shows: []
about: ["[[Expressivity of prompting]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Putting the trainable prefix at every layer of the frozen model, not only at its input, covers the scales where input-layer [[soft prompt]]s fall short: with 0.1% to 3% of the parameters tuned, deep prompt tuning matches fine-tuning on the eight SuperGLUE tasks at every scale tested, from BERT-large (335M) to GLM-xxlarge (10B) (Section 4.1, Table 2), and matches it on extractive question answering and named entity recognition, where input-layer prompt tuning falls far short (Section 4.2, Table 3). On the 10B scale the paper observes what [[lester2021power]] reported — input-layer prompt tuning becomes competitive — but the smaller scales, from 100M to 1B, where input-layer tuning performs much worse than fine-tuning (Section 3.1), are covered by the deep variant.

```quote
We present a novel empirical finding that properly optimized prompt tuning can be universally effective across a wide range of model scales and NLU tasks. It matches the performance of finetuning while having only 0.1%-3% tuned parameters.
```

## Method

Every number is a measurement on frozen bidirectional pretrained models — BERT-large, RoBERTa-large, DeBERTa-xlarge and GLM-xlarge/xxlarge, from about 300M to 10B parameters — trained and evaluated on SuperGLUE and on sequence labeling benchmarks: named entity recognition (CoNLL03, OntoNotes 5.0, CoNLL04), extractive question answering (SQuAD 1.1 and 2.0) and semantic role labeling (CoNLL05, CoNLL12) ([[liu2022ptuning]], Sections 4 and 4.1, Appendix A). The prompts are prefix tokens added at every layer or at a subset of layers, reparameterized by an MLP or not — the paper finds the choice depends on the task (Section 3.3) — with a randomly initialized classification head on top of the tokens instead of a verbalizer LM head (Section 3.3). Fine-tuning is the baseline with the same classification head. The paper reports no number of runs or seeds per configuration.

## Remarks

- The result is about task performance on English language understanding benchmarks with one family of frozen encoders; no theorem is involved, and nothing is said about what a prompt can express.
- The scale range covers a factor of about thirty in parameters, from 335M to 10B; the source states the measurements, not a law.
- The ablation of prompt depth localizes where the effect comes from: with the same number of layers prompted, adding prompts to the layers nearest the output always beats adding them to the earliest layers (Section 4.3, Figure 3). The paper gives two reasons input-layer prompts are limited: the number of tunable parameters is limited by the sequence length, and the input embeddings have a relatively indirect impact on the prediction (Section 3.2).
- The multi-task setting is optional and can boost performance through a better initialization (Section 3.3); the main tables train per task.