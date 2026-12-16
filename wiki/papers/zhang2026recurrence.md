---
type: paper
title: "When Does Recurrence Become an Algorithm? Convergence Selection in Weight-Tied Looped Transformers"
authors: ["Tong Zhang", "Junhao Hu", "Yun Peng", "Tao Xie"]
year: 2026
arxiv: "2607.20594"
summary: Varies the training loop budget of weight-tied looped transformers on group prefix products and measures a learned frontier whose speed tracks the budget and whose extra loops first help and then harm.
review: draft
---

## What it shows

- Studies group prefix products, parity and decimal increment with targets at every position and no intermediate-step supervision, decoding every intermediate loop with the shared readout to measure a solved prefix and its frontier speed (Sections 1, 2 and 4).
- Reports on `S4` that, across an eightfold range of proportional training budgets for measurable scale-`s` models, endpoint frontier speed grows nearly proportionally to nominal demand `d=1/m`; the archived fit uses nominal demand `d=1/m` as its predictor, while the realized ratio `n_tr/T_tr` can differ from it by integer rounding (Section 5.1, Figure 4; Appendix A.1).
- Uses matched-weight continuation from identical checkpoints to show that tightening the loop budget accelerates the frontier, while relaxing it slows or removes the frontier (Section 6, Table 3).
- Reports that extra test-time loops rescue unfinished prefixes of budget-starved models, but looping well past completion triggers overthinking that erodes already solved prefixes (Section 5, Table 2).
- Reports on the prefix-sums benchmark that successful proportional-budget seeds extrapolate to four times the training length before collapsing on the longest official test horizon, while all logarithmic-budget seeds fail immediately beyond the training length (Section 7; Appendix B, Table 7).

## Limits

The clean budget-speed power law is measured on `S4`; `A5`, parity and `Z60` do not establish the same scaling, so the source calls budget selection an empirical property of task algebra and training recipe (Section 5.1). The measurements are from archived model populations with limited seeds and specific threshold/window conventions (Appendix F). No theory is given for when the frontier forms.
