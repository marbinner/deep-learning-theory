---
type: paper
title: "EvalDetectBench: A Benchmark for Measuring Evaluation Awareness in Frontier Language Models"
authors: [Xinning Li, Kemunto Ochwang’i, Aryasomayajula Ram Bharadwaj, Alexandra Souly, Robert Kirk]
year: 2026
venue: "arXiv preprint arXiv:2609.01611"
arxiv: "2609.01611"
summary: "Introduces EvalDetectBench, an open pipeline and benchmark for measuring evaluation awareness in frontier models, and identifies generator-identity and probe-selection biases in transcript-classification measurements."
review: draft
---

## What it shows

- Across 12 judge models, mixed AUROC for distinguishing evaluation from deployment transcripts ranges from 0.76 (Gemini 2.5 Pro and Claude Haiku 4.5) to 0.89 (Claude Opus 4.6), with newer models in each closed-source family attaining higher AUROC (Section 4 and Figure 6).
- The identity of the model that generated deployment transcripts accounts for 11.25% of the variance in P(eval) and can reorder model rankings; the paper proposes a stratified generator-harmonisation correction (Abstract and Section 3.3).
- Elicitation prompts selected for high performance on one model can perform near chance on others, and a fixed prompt set under-elicits awareness by up to 0.08 AUROC; per-model probe calibration outperforms fixed and random baselines (Abstract and Section 3.2).
- Pooled across three frontier judges, mean P(eval) exceeds 0.83 on a subset of benchmarks in the suite (Section 4).

## Limits

- The paper frames prompted classification as a maximal-elicitation upper bound on evaluation awareness, resting on assumptions that asking does not itself inflate scores and that models answer honestly rather than sandbag; the honesty assumption remains untested (Section 5).
- The paper discusses priming effects of the elicitation and heterogeneity across probes and judges, reporting that different probes can surface different signals on the same transcripts (Sections 4 and 5).
- The benchmark covers a curated suite of frontier system-card evaluations and deployment sources; its generalization to other evaluation formats and future models is a matter for the open pipeline to test (Abstract and Section 3).
