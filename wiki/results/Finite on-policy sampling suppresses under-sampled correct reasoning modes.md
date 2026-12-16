---
type: result
summary: "In a controlled categorical RLVR model, finite on-policy sampling breaks symmetry between equally rewarded correct modes, and under-sampled modes rarely recover under subsequent training."
rigor: empirical
provenance: published
source: "[[li2026preserving]]"
locator: "Sections 3.1–3.2, Figure 2"
assumes: ["[[Categorical response policy in a controlled RLVR model]]", "[[Initial logits in the controlled two-mode response policy]]", "[[Binary reward on the controlled correct response modes]]", "[[On-policy GRPO-style updates with finite rollout groups]]", "[[Pass-fail problems]]"]
unreported: [data]
uses: ["[[Group relative policy optimization]]"]
about: ["[[Diversity under reward optimization]]"]
review: draft
---

In a controlled categorical analogue of RLVR with a [[Categorical response policy in a controlled RLVR model|response policy of 300 states and two equally rewarded correct modes]] updated by [[On-policy GRPO-style updates with finite rollout groups|on-policy GRPO-style updates with finite rollout groups]]:

- Finite on-policy sampling breaks the symmetry between the two equally rewarded correct modes even when their initial probabilities are equal, and the imbalance is generally more severe for smaller rollout groups (Section 3.1).
- Across 900 trials varying mode sizes, KL coefficients and group sizes, 832 runs (92.4%) enter the under-sampled regime, where a mode's expected number of samples per rollout group is below one, within the first 1,000 training steps. Among these runs only 2.6% recover to at least one expected sample per group within the following 200 updates; the median trajectory decays toward zero and stays near zero (Section 3.2, Figure 2(b)).

```quote
We next ask whether a mode can recover once it becomes sufficiently under-sampled.
For a mode $\mathcal{M}_{k}$ with probability mass $P_{k,t}$, define $C_{k,t}:=NP_{k,t}$ as the expected number of samples from that mode in one rollout group.
We call a mode under-sampled when $C_{k,t}<1$, i.e., when it contributes fewer than one sample per rollout group in expectation.
[...]
Overall, 832 out of 900 runs ($92.4\%$) enter the under-sampled regime within the first 1,000 training steps.
Among these runs, only $2.6\%$ recover to $C_{k,t}\geq 1$ within the subsequent 200 updates.
Figure 2(b) aligns trajectories at their first threshold crossing and shows this fixed 200-step observation window.
Rather than rebounding toward $C_{k,t}=1$, the median trajectory rapidly decays toward zero and remains near zero throughout the window.
Together, these experiments reveal a simple failure mode of finite-sample RLVR:
finite rollout sampling creates imbalance between equally rewarded modes. Once a mode becomes sufficiently under-sampled, subsequent on-policy training rarely restores it.
```

## Method

The source defines a categorical policy over 300 complete-response states. Responses in two disjoint correct modes start at logit 7 and background responses at logit 2; responses in both modes receive reward 1 and all others receive reward 0. At each training step a group of responses is sampled from the current policy and the logits are updated by a [[Group relative policy optimization|GRPO-style objective]] (Section 3). In the symmetry experiment both modes have 20 response states and identical initial probability, with rollout-group size 8, 16 or 32 and 50 independent trials per setting (Section 3.1). In the recovery experiment the source fixes one mode at 20 states, varies the second mode over 20, 10 or 5 states, sets the KL coefficient to 0.01 or 0.05 and rollout-group size to 8, 16 or 32, identifies the first mode whose expected coverage falls below one within 1,000 steps, and tracks it for 200 updates over 900 trials in total (Section 3.2). The source reports trajectories aligned at their first threshold crossing in Figure 2(b).

## Remarks

- Under-sampled is defined by the source as an expected number of samples per rollout group below one, not as a fixed probability threshold independent of group size (Section 3.2).
- The experiment is a controlled discrete model with 300 response states; it does not test a language model or whether a suppressed mode can be learned later on a different task.
- The source uses the observation to motivate Targeted Adaptive Replay, an off-policy replay mechanism that stores diverse correct base-policy trajectories and selectively reinforces them when the current policy suppresses them (Sections 4–5).
