---
type: paper
title: "SuperGLUE: A Stickier Benchmark for General-Purpose Language Understanding Systems"
authors: [Alex Wang, Yada Pruksachatkun, Nikita Nangia, Amanpreet Singh, Julian Michael, Felix Hill, Omer Levy, Samuel R. Bowman]
year: 2019
venue: "Advances in Neural Information Processing Systems 32 (NeurIPS 2019), 3266–3280"
arxiv: "1905.00537"
summary: Introduces SuperGLUE, a benchmark of eight language understanding tasks harder than those of GLUE, with a single-number average score, human baselines and an analysis toolkit.
review: draft
---

## What it shows

- Introduces [[SuperGLUE]], a benchmark styled after GLUE with a more difficult set of eight language understanding tasks, a software toolkit, and a public leaderboard (Abstract). The tasks were chosen from about 30 proposals from an open call, filtered by desiderata such as task substance, difficulty beyond current systems, evaluability, public data and simple formats (Section 3.1), and are BoolQ, CB, COPA, MultiRC, ReCoRD, RTE, WiC and WSC (Section 3.2, Table 1).
- Scores the tasks with a single number: each task weighted equally, and tasks with multiple metrics averaged into one task score first (Section 3.3); the leaderboard values are scaled by 100 and the Avg column is the overall score over the non-diagnostic tasks (Table 3).
- Reports that the benchmark is hard for the baselines of the time: using BERT increases the average SuperGLUE score by 25 points, and the best baseline, BERT++, still lags human performance by nearly 20 points on average, with the largest gap of 35 points on WSC and the smallest of around 10 points on BoolQ, CB, RTE and WiC (Sections 5.2 and 6).
- Retains one diagnostic from GLUE, the broad-coverage diagnostic task AXb, recast with two labels and scored with Matthews' correlation (MCC), and adds one external diagnostic, Winogender for gender bias in coreference (Rudinger et al., 2018), scored with accuracy and the gender parity score (Section 3.4).

## Limits

- The paper says it is designed to pose a more rigorous test of language understanding (Section 1), and that it updates GLUE by identifying a new set of challenging NLU tasks, as measured by the difference between human and machine baselines (Section 6); the difficulty of the tasks is measured against the BERT-based baselines of the time.
- The tasks draw on existing public data (Table 1), and nearly half have fewer than 1k training examples, all but one fewer than 10k (Section 6); the paper says the set of eight tasks emphasizes diverse task formats and low-data training data tasks.
- The diagnostics have limits the paper states itself: Winogender offers only positive predictive value, a poor bias score is evidence of gender bias but a good score does not mean the model is unbiased, and it covers none of the non-binary pronouns (Section 3.4).
- Human performance is estimated, partly from prior work and partly from crowdworker annotations collected by the authors (Section 5.1, Appendix C).