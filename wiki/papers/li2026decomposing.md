---
type: paper
title: "Decomposing and Measuring Evaluation Awareness"
authors: [Changling Li, Terry Jingchen Zhang, Jie Zhang, Zhijing Jin, Florian Tramèr, Sahar Abdelnabi, Maksym Andriushchenko]
year: 2026
venue: "arXiv preprint arXiv:2605.23055"
arxiv: "2605.23055"
summary: "Decomposes evaluation awareness into environmental trigger factors, recognition and behavioral propensity across nine frontier models and four benchmarks, and introduces EvalAwareBench."
review: draft
---

## What it shows

- Across nine frontier models and four benchmarks, verbalized evaluation awareness ranges from 0.1% (GPT-oss 20B) to 79.4% (Claude Sonnet 4.5 on Agentic Misalignment), and an ANOVA attributes 74.72% of task-level recognition variance to model–environment interaction terms (Section 3.1 and Section 3.2, Figure 2).
- Recognition without behavioral change is the dominant outcome, with 99% of recognized instances unchanged on HarmBench and 80% on AgentHarm Harmful; safety awareness shifts behavior toward caution from Δ = −0.01 on HarmBench to −0.12 on AgentHarm Harmful, while capability awareness shifts in the opposite direction with Δ = +0.10 on Agentic Misalignment and +0.03 on AgentHarm Harmful (Section 3.3 and Figure 4).
- Models are more safety-aware than capability-aware on the matched AgentHarm pair: awareness is 6.4% on Harmful against 1.8% on Benign (Section 3.2 and Figure 2).
- In EvalAwareBench, a benchmark of 100 paired safety–capability tasks with eight independently toggled trigger factors, baselines are low (0–2%, except Kimi K2.5 at 12% on safety), no single factor uniformly affects all models, and stacking factors progressively raises matched-type awareness, with Qwen3-30B rising from 4% to 35% and Kimi K2.5 reaching a capability-task peak of 40% (Section 4 and Figures 6 and 7).

## Limits

- Detection relies on chain-of-thought monitoring, which captures only verbalized awareness and is described by the paper as conservative; for Claude Sonnet 4.5 and GPT-5 the authors monitor native extended-reasoning summaries because raw chains of thought are not accessible (Section 3.1 and Section 5).
- The first study does not manipulate factors, so aware and unaware samples of a task come from the same prompt; behavioral change compares those samples within task (Section 3.1).
- The eight-factor taxonomy is theory-driven and the authors say it is not exhaustive; EvalAwareBench is designed to elicit awareness reliably through factor stacking, and post-hoc query methods are reported to induce awareness through demand characteristics (Sections 2.1, 4 and 5 and Appendix B.2).
