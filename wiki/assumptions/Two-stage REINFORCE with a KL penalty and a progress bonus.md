---
type: assumption
summary: "Training is two stages of REINFORCE policy gradient with a KL penalty against a fixed reference model: Stage I anchors the first attempt near the base model, Stage II adds a bonus on the change of correctness between the attempts."
axis: algorithm
source: "[[kumar2024training]]"
locator: "Sections 5.1 and 5.2"
review: draft
---

The parameters are found by REINFORCE policy gradient with a KL-divergence penalty against a fixed reference model, run in two stages. Stage I maximizes the reward of the second attempt while a KL penalty with weight $\beta_2$ holds the first-attempt distribution close to the base model, decoupling the two attempts. Stage II, initialized from Stage I, maximizes the sum of the rewards of both attempts plus a bonus on the second attempt that is a positive multiple of the change of correctness from the first to the second attempt.

```quote
The first stage (Stage I) serves the role of initialization where we train the model to decouple its behavior across the two attempts by attempting to optimize second-attempt accuracy while explicitly constraining the distribution of first attempts to the base model. From here, Stage II then jointly optimizes the reward of both attempts. To ensure that Stage II does not collapse to the “direct” solution, we bias the reward to reinforce self-correction progress.
```

> [!notation]
> - $\beta_2$ — the weight of the KL penalty that Stage I applies to the first attempt only, holding its distribution close to the base model.

## Remarks

- The base algorithm is REINFORCE with a KL penalty against a fixed reference model, "widely used in RL fine-tuning of LLMs" ([[kumar2024training]], Section 3, Equation 2); the bonus multiplier is "ideally larger than 1.0" (Section 5.2).
- The paper reports ablations of the two stages and of the bonus (Table 4, Section 6.3): removing Stage I, removing the bonus, or replacing Stage II's policy gradient with STaR-style filtering each lowers the net self-correction gain on MATH.
- The correction traces are drawn from the policy being trained, so the condition is on-policy (Abstract; [[Correction traces built from the learner's own attempts]]).