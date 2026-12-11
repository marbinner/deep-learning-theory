---
type: definition
kind: procedure
family: rl-algorithm
summary: "Draws N candidate generations from a reference policy and returns the one a reward model scores highest; an inference-time strategy that trains nothing."
axis: algorithm
source: "[[sessa2025bond]]"
locator: "Section 2"
approach:
on-policy:
value-function: false
world-model: false
trust-region:
baseline: none
action-space: [discrete]
review: draft
---

**Best-of-N sampling** draws $N$ candidate generations $y_1, \dots, y_N$ from a reference policy $\pi_{\mathrm{ref}}$ given a prompt $x$, scores each with a reward model $\hat r$, and returns the highest-scoring one,

$$\hat y = \arg\max_{y_i : i \in [N]} \hat r(x, y_i),$$

an inference-time strategy that leaves the weights of the model untouched.

> [!notation]
> - $\pi_{\mathrm{ref}}$ — the reference policy the candidates are drawn from: the language model as released or fine-tuned.
> - $\hat r$ — the reward model that scores a candidate generation for the prompt.
> - $N$ — the number of candidate generations drawn.

```quote
A complementary alignment strategy is Best-of-N, which is an inference-time strategy that involves sampling multiple times from ${\pi_{\text{ref}}}$ and selecting the generation with highest reward according to the RM $r$. In contrast to RLHF strategies, Best-of-N does not fine-tune the weights of the LLM, but instead modifies the inference procedure. [...] Unfortunately, Best-of-N comes at a significantly higher inference cost which increases linearly with $N$, since producing $N$ generations is (in general) $N$ times more costly than sampling a single one.
```

## Remarks

- The source writes the policy `π_ref`, the generations `y`, the reward `r` and the prompt `x` (suppressed in its notation); this note writes the reward model $\hat r$ because the reward it returns is a learned estimate, and keeps the prompt explicit because every candidate is scored for one prompt.
- The entry's properties are left where the source does not state them: the source does not classify Best-of-N among the learning approaches of the family (`approach`), because it updates no parameters, and it states no trust region or regularization of its own (`trust-region`). It learns no value function and no world model, and subtracts nothing from a return, which the entry records.
- The distribution that Best-of-N induces over generations is worked out in [[sessa2025bond]]: the probability that a generation is returned is the reference probability reweighted by the probability that the other $N-1$ samples are not better, times a correction factor bounded in $[1, N]$; this distribution coincides with the optimal solution of the KL-regularized RLHF objective under a specific reward — the log quantile of the generation's reward plus the correction term — at regularization strength $1/(N-1)$.
- [[cobbe2021training]] trains a verifier to judge the correctness of model-generated solutions and, at test time, samples 100 completions per problem, ranks them with the verifier and returns the highest-scoring one. On the full GSM8K training set, its 6B verification slightly outperforms a finetuned 175B model, a boost the paper describes as approximately equivalent to a 30-fold increase in model size; at low dataset sizes verification is not beneficial.
