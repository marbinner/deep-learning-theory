---
type: result
summary: Semantically unrelated targets hurt small models much more than large ones, so learning the input–label mappings in context emerges with scale, up to 16-dimensional linear classification.
rigor: empirical
provenance: published
source: "[[wei2023larger]]"
locator: "Sections 4, 5 and 6, Figures 3 to 8 and 17"
about: ["[[In-context learning]]"]
shows: ["[[In-context learning]]"]
assumes: ["[[Causal language modeling on natural text]]", "[[Natural-text classification benchmarks with in-context demonstrations]]"]
unreported: [target, initialization, algorithm]
architectures: ["[[Transformers]]"]
review: draft
---

Replace every natural-language target of the demonstrations with a semantically unrelated one — "foo" for negative, "bar" for positive — so that only the input–label mapping can carry the task (the SUL-ICL setup of [[wei2023larger]]). Across the InstructGPT, Codex and PaLM families and the datasets of the experiments, small models lose much more accuracy than large ones: their performance relies on the semantic meaning of the targets. Large models lose very little, so they learn the input–label mappings in context. The base GPT-3 family does not follow the trend: davinci, the largest model in the family, sees the largest performance drops on many tasks. For some tasks the ability needs the largest models tested: above-random performance on RTE appears only at PaLM-540B, and on RTE and ETHOS only for code-davinci-002 among the Codex models. The same scaling appears on a synthetic task: on 16-dimensional linear classification with SUL-ICL targets, the largest Codex model outperforms random guessing by 19%, while the smaller ones by at most 9%. Instruction tuning improves SUL-ICL performance over the pretraining-only base — Flan-PaLM-8B outperforms PaLM-8B by 9.6% — but makes models less able to override semantic priors under flipped labels, so it strengthens the use of priors more than the learning of mappings.

```quote
We find that using semantically-unrelated targets results in a greater performance drop from using natural language targets for small models compared with large models.
Because small models are heavily affected when the semantic meaning of targets is removed, we conclude that they primarily rely on the semantic meaning of targets for in-context learning rather than learn the presented input--label mappings.
Large models, on the other hand, experience very small performance drops after this change, indicating that they have the ability to learn input--label mappings in-context when the semantic nature of targets is removed.
```

## Method

Empirical. [[wei2023larger]] compare accuracy with natural-language targets and with SUL-ICL targets over the datasets of the experiments, with $k=16$ demonstrations per class and 100 evaluation examples per dataset (Section 4, Figures 3 and 17). The per-task emergence is in Figure 5, which uses $k=8$ demonstrations per class. The linear classification task draws points in $d = 16$ dimensions — integer coordinates above and below a threshold — and asks whether a new point is above or below it, in the SUL-ICL setup (Section 6, Algorithm 1, Figures 8 and 21).

## Remarks

- The probes measure what a model uses when the semantics of the targets are removed; they do not identify a mechanism, and the paper leaves why scaling unlocks the behaviour open (Section 7.3 of [[wei2023larger]]).
- The evaluation uses 100 examples per dataset; the authors say their questions depend on general behaviours rather than small performance deltas (Section 2.2 of [[wei2023larger]]).
- This is the large-model counterpart of [[Random labels in demonstrations barely reduce in-context performance]]: there, random labels barely hurt models up to the size of davinci, and here the ability to follow mappings without semantic priors appears only in larger models.
