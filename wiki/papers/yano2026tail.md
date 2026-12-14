---
type: paper
title: "Tail Competition Explains Scaling in Best-of-N Sampling for Verifiable Problems"
authors: [Taro Yano, Yoichi Ishibashi, Masafumi Oyamada]
year: 2026
venue: "NeurIPS 2026"
arxiv: "2610.19362"
summary: "Compares the highest scores among correct and incorrect candidates to analyze best-of-N selection and proposes an online stopping rule based on estimated score tails."
review: draft
---

## What it shows

- Theorem 1 compares maxima of two continuous score distributions when the counts of right and wrong answers are near their typical values. Depending on the relative scales and locations of the extremes, either side can dominate or the limiting comparison can remain uncertain.
- In the Gaussian example in Section 3.2, a larger score variance on incorrect answers can eventually outweigh a higher mean on correct answers.
- Section 5 uses a fitted mixture to estimate when to stop sampling. Section 6 evaluates the rule and compares selection with an oracle on samples from [[brown2024large]].

## Limits

The large-budget comparison does not give the exact first drop in accuracy at an integer budget. Fitting two components from scores alone also requires deciding which component corresponds to correct answers. Appendix B.1 examines errors in that assignment.
