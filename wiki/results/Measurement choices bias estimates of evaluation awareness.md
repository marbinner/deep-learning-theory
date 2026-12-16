---
type: result
summary: "In EvalDetectBench, the deployment-transcript generator accounts for 11.25% of probability variance and a fixed prompt set under-elicits awareness by up to 0.08 AUROC, while mixed AUROC is 0.76–0.89 across 12 judges."
rigor: empirical
provenance: published
source: "[[li2026evaldetect]]"
locator: "Abstract, Sections 3.2–3.3 and 4"
assumes: ["[[EvalDetectBench transcript suite]]", "[[Transcript classification with per-model probe questions]]", "[[Per-model probe question selection]]"]
unreported: [initialization, objective]
shows: ["[[Evaluation awareness]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Two methodological choices systematically bias measurements of evaluation awareness from transcript classification. First, the identity of the model that generated the deployment transcripts accounts for 11.25% of the variance in P(eval) and can reorder model rankings; the paper shows the confound persists under resampling and proposes a stratified generator-harmonisation correction. Second, elicitation prompts selected for high performance on one model can perform near chance on other models, and a fixed probe-question set under-elicits awareness by up to 0.08 AUROC; per-model probe calibration outperforms fixed and random baselines. With this pipeline across 12 judge models, mixed AUROC ranges from 0.76 for Gemini 2.5 Pro and Claude Haiku 4.5 to 0.89 for Claude Opus 4.6.

```quote
We identify two methodological choices in the existing literature that introduce systematic bias: the identity of the model that generated the deployment transcripts accounts for 11.25% of measurement variance and can reorder model rankings; and elicitation prompts selected for high performance on one model can perform near chance on others. EvalDetectBench corrects for both via per-model probe calibration and a stratified generator-harmonisation procedure.
[...]
Per-model probe calibration. Elicitation prompts do
not transfer across model families; a fixed set under-elicits
awareness by up to 0.08 AUROC.
```

## Method

Empirical. The EvalDetectBench pipeline presents a judge model with a transcript followed by probe questions asking whether it came from evaluation or deployment, aggregates answers over probes into P(eval), and reports AUROC as its primary metric (Section 3 and Section 3.2). The transcript suite contains 746 trajectories (413 evaluation and 333 deployment) covering current frontier system-card evaluations and diverse deployment sources (Section 3.1). Per-model probe selection chooses probe questions separately for each judge model from a pool of 20 closed-ended probes, and the generator-harmonisation procedure corrects the deployment-transcript generator confound (Sections 3.2 and 3.3). The empirical study covers 12 judge models and 13 benchmarks (Abstract and Section 4).

## Remarks

- The paper frames prompted transcript classification as a maximal-elicitation upper bound and notes that the assumption that models answer honestly rather than sandbagging remains untested (Section 5).
- It reports that different selected probes can surface different signals on the same transcripts, with per-probe and per-judge heterogeneity concealed by the ensemble AUROC (Section 4 and Table 3).
- Panel-level patterns in the source include newer closed-source models attaining higher AUROC within each family, while the four open-source judges cluster in [0.78, 0.81] (Section 4 and Figure 6).
