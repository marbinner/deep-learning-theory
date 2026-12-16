---
type: result
summary: On MuJoCo continuous-control tasks, fixing the branched-rollout length at one step retains much of the benefit of the model, 200-step rollouts are accurate but worse for policy optimization, and 500-step rollouts are too inaccurate.
rigor: empirical
provenance: published
source: "[[janner2019when]]"
locator: "Section 6.2, Figure 3"
assumes: ["[[Model-based policy optimization]]", "[[MuJoCo locomotion tasks]]"]
unreported: [initialization, objective, regime]
review: draft
---

On the MuJoCo continuous-control tasks of [[janner2019when]], with [[Model-based policy optimization]] training soft actor-critic on data augmented by branched rollouts, fixing the rollout length at $k=1$ for the duration of training retains much of the benefit of the model-based method over the model-free baseline, while longer rollouts do not help: the model is accurate enough for 200-step rollouts, but 200-step rollouts perform worse than shorter values when used for policy optimization, and 500-step rollouts are too inaccurate for effective learning. The best-performing schedule on the Hopper task, the source reports, increases the rollout length linearly from $k=1$ to $k=15$ over training (Appendix C of the source).

```quote
While the best-performing rollout length schedule on the Hopper task linearly increases from $k=1$ to $15$ (Appendix C), we find that fixing the rollout length at 1 for the duration of training retains much of the benefit of our model-based method. We also find that our model is accurate enough for 200-step rollouts, although this performs worse than shorter values when used for policy optimization. 500-step rollouts are too inaccurate for effective learning.
```

## Method

The source reports the comparison of rollout lengths in Section 6.2 and Figure 3, and the schedules of Table 1: the rollout length is $1$, or a thresholded linear schedule growing from $1$ to $15$, $25$ or $100$ over epochs. The source does not say which tasks the 200- and 500-step rollouts were run on; those lengths appear only in the two sentences of Section 6.2 quoted above, with no task, curve or trial count attached. The rollout length is the number of steps each model-generated rollout runs under the learned model and the current policy, branched from a state of the replay buffer.

## Remarks

- The finding is what the source reports for these tasks and this algorithm; it is not a statement about every model-based reinforcement learning algorithm or every environment.
- The three lengths separate two things the source keeps apart: the accuracy of the model's predictions over a rollout of a given length — 200-step rollouts are accurate enough — and the usefulness of rollouts of that length as training data for policy optimization, where they are worse than shorter ones. The source attributes the result to compounding modeling errors, which its theoretical analysis says short rollouts mitigate.
- The source does not report how the rollout length interacts with the amount of data the model was trained on, with the policy-optimization algorithm beyond soft actor-critic, or with tasks beyond the MuJoCo locomotion suite; the parts of the setup those would fix are listed under `unreported`.
- The rollout length the source picks is chosen by hand, from learning curves; no statement in the source computes it from a quantity measured along the rollout, which is what the page [[Horizon for planning with an imperfect model]] asks about.