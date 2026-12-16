---
type: result
summary: "Across encoder and decoder language backbones, the trained head, a linear probe and a classifier-free backbone diagnostic give different conclusions about forgetting in incremental learning."
rigor: empirical
provenance: published
source: "[[kim2026revisiting]]"
locator: "Section 5.1, Finding 1"
assumes: ["[[Seven sentence-level classification datasets in incremental streams]]", "[[Incremental learning of one model on a sequence of tasks]]", "[[Cross-entropy loss]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization]
about: ["[[Feature erasure versus readout drift]]"]
review: draft
---

In class-incremental experiments on the seven sentence-level datasets, with encoder and decoder language backbones, the trained head suggests severe forgetting, a linear probe trained on the frozen backbone suggests near-complete recoverability, and a classifier-free backbone diagnostic indicates partial representation drift. For decoder backbones, backward transfer at the trained head for plain sequential fine-tuning (Base) averages $-86.7$, while the backbone retains substantially more structure than the language-model head reads out directly; in encoder backbones the probe-level backward transfer stays close to zero while the trained head suggests severe forgetting (Section 5.1, Finding 1).

```quote
The trained head suggests catastrophic forgetting, the probe suggests strong recoverability, and the backbone diagnostic indicates partial representation drift. Forgetting is therefore not a single model-level number; it depends on the interface through which it is measured.
```

## Method

Empirical. The source runs class-incremental streams of five benchmark groups built from seven sentence-level datasets (AGNews, DBPedia, Yahoo Answers, CLINC150, Banking77, FewRel and TACRED, with 5 to 15 tasks per stream), on encoder backbones (BERT-base, BERT-large, RoBERTa-base, RoBERTa-large) and decoder backbones (Pythia 70M/160M/410M, Qwen2-0.5B, Qwen2.5-0.5B, Qwen3-0.6B, and larger models for scaling analyses), using Base, ER, DER++, CLSER, L2KD, LAMOL variants and PCLL. Three interfaces instantiate the same backward- and forward-transfer formulas: the trained head, a newly trained linear probe on frozen backbone features, and a classifier-free backbone diagnostic (clustering, nearest-class-mean and k-nearest-neighbour variants). The source reports three seeds per main experiment and averages.

## Remarks

- The probe is trained on the frozen representation after each checkpoint and therefore measures recoverable information under a fresh supervised readout rather than deployed class-incremental performance (Section 2.3, Table 1).
- The classifier-free backbone diagnostic is a proxy for representation separability, not task accuracy; the source checks it against clustering-free diagnostics and reports a negative relation between backbone-level backward and forward transfer (Sections 5.2 and 5.3).
- The source does not claim that the backbone is unchanged: it reports partial representation drift, intermediate between the trained head and the probe.
