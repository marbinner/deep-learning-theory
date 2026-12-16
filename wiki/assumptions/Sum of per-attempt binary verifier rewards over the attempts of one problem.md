---
type: assumption
summary: "Each attempt's reward is a binary verifier reward that is 1 if and only if the attempt is correct; Stage II's objective sums the rewards of both attempts, Stage I's maximizes the second attempt's alone under a KL penalty."
axis: objective
source: "[[kumar2024training]]"
locator: "Sections 5.1, 5.2 and 6"
review: draft
---

The reward of each attempt is binary and computed by a verification function: on MATH it is 1 if and only if the model's answer matches the ground truth, and on the code tasks 1 if and only if the program passes all test cases. The objective of Stage II sums the rewards of both attempts of one problem (Equation 4); the objective of Stage I maximizes the reward of the second attempt alone, under a KL penalty that holds the first attempt near the base model (Equation 3). The criterion is the expected reward of the attempts of one problem, not a discounted return.

```quote
For all tasks, we use binary rewards during training, indicating whether the model’s answer matches the ground truth one (for MATH) or passes all test cases (for coding).
```

> [!notation]
> - $r$ — the binary verifier reward of an attempt: 1 if the attempt is correct, 0 otherwise.

## Remarks

- The oracle reward that compares a response with the ground-truth answer is used in training only; the paper excludes it at test time ([[kumar2024training]], Section 3).
- The same sum-of-rewards criterion appears in [[qu2024recursive]], Equation 3.1, which maximizes the expected indicator that each attempt equals the oracle answer.