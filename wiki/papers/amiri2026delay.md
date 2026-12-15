---
type: paper
title: "Delay-Aware Credit Assignment for Policy Gradient Methods in Inventory Control"
authors: [Nele H. Amiri, Maximiliano Udenio]
year: 2026
venue: "arXiv preprint"
arxiv: "2612.20187"
summary: Derives BEPG for inventory control with deterministic lead times, proves intervening rewards are conditionally independent of an order given the state, and reports growing sample-efficiency gains with lead time.
review: draft
---

## What it shows

- Models a single-item periodic-review lost-sales inventory system with deterministic lead time, and proves in Lemma 4.1 that the on-hand inventory and cost for the periods before an order arrives are conditionally independent of that order given the state at the order time (Section 4.1.1).
- Defines a direct influence window and a family of policy-gradient estimators BEPG that shift the return from the decision period to the arrival period and bootstrap after the first subsequent stockout (Sections 4.1 and 4.2).
- Proves in Theorem 4.7(i) that shifting the return reduces the variance of the score-times-return term, and that under a lower bound on expected intervening rewards the reduction is at least quadratic in the effective length of the discarded block and grows with the lead time (Section 4).
- Reports on 16 pooled lost-sales instances that BEPG(0) with a state-dependent baseline reaches the final cost of REINFORCE with the analogous baseline using 2.83 times fewer interactions, with area-under-curve improvement growing from 1.9% at lead time 1 to 13.8% at lead time 25 and speedup from 1.79 to 4.86; gradient variance falls by a factor of 56 at lead time 5 and more than three orders of magnitude at lead time at least 10 (Section 1.1 and Section 5.4).

## Limits

- The method relies on the known inventory balance equations and a known deterministic lead time, so the lead time and the state dimension both grow together; the experiments do not isolate the number of irrelevant decisions from state size, reward scale or horizon.
- The variance theorem is a term-wise variance result for a policy-gradient estimator under an exact critic or under stated reward conditions; it is not a sample-complexity bound against the number of intervening decisions.
- The empirical comparison is between policy-gradient estimators on inventory instances, not a general theorem that the required samples grow or shrink with the number of irrelevant decisions in an arbitrary MDP.
