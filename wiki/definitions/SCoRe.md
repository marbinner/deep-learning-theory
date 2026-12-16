---
type: definition
kind: procedure
family: rl-algorithm
summary: "SCoRe: two-stage multi-turn reinforcement learning that trains a language model to correct its own first attempt, with a bonus on the change of correctness between the two attempts."
axis: algorithm
source: "[[kumar2024training]]"
locator: "Section 5"
approach: policy-gradient
on-policy: yes
value-function: no
world-model: no
trust-region: kl-penalty
baseline: none
action-space: discrete
review: draft
---

**SCoRe** (Self-Correction via Reinforcement Learning) is a two-stage procedure that trains a language model to correct its own first attempt at a problem. The model is trained over two attempts: a first attempt at the problem, and a second attempt conditioned on the first and on an instruction that does not reveal whether the first was correct. Training uses an oracle reward that compares each response with the ground-truth answer and is not available at test time.

In Stage I, the reward of the second attempt is maximized while a Kullback–Leibler divergence keeps the distribution of the first attempt close to that of the base model, so that the two attempts are decoupled and the policy does not collapse to producing a good first attempt and copying it. In Stage II, initialized from Stage I, the rewards of both attempts are maximized jointly, plus a bonus on the second attempt that is $\alpha$ times the change of correctness from the first to the second attempt, with $\alpha$ a positive constant "ideally larger than 1.0"; the bonus rewards transitions that fix an incorrect first attempt and penalizes transitions that break a correct one. The underlying policy-gradient algorithm is REINFORCE with a Kullback–Leibler penalty against a fixed reference model.

> [!notation]
> - $\alpha$ — the multiplier of the progress bonus in Stage II: the bonus added to the second attempt's reward is $\alpha$ times the change of correctness from the first attempt to the second.

```quote
Method overview. Although a good self-correcting policy should maximize both accuracy@t1 and accuracy@t2, we saw that standard RL leads to a collapse to non-correcting behavior. Hence, our key insight in SCoRe is that we must more explicitly encourage self-correction behavior, which we accomplish via a two-stage approach. The first stage (Stage I) serves the role of initialization where we train the model to decouple its behavior across the two attempts by attempting to optimize second-attempt accuracy while explicitly constraining the distribution of first attempts to the base model. From here, Stage II then jointly optimizes the reward of both attempts. To ensure that Stage II does not collapse to the “direct” solution, we bias the reward to reinforce self-correction progress.
```

## Remarks

- The source writes the policy as `π_θ`, the reference model as `π_ref`, the oracle reward as `r̂`, and the bonus multiplier as `α`; the bonus is `α·(r̂(y₂,y*) − r̂(y₁,y*))` added to the second attempt's reward (Section 5.2).
- The KL penalty of Stage I is applied only to the first attempt, with weight `β₂`, on top of the default small penalty of the base algorithm (Section 5.1, Equation 3).
- The paper reports ablations: removing Stage I, removing the reward bonus, or replacing Stage II's REINFORCE with STaR-style filtering each lowers the net self-correction gain on MATH relative to the full method (Table 4, Section 6.3).
- `on-policy: yes` records that the correction traces are drawn from the policy being trained; the paper names this "training under the model's own distribution of self-generated correction traces" (Abstract).
