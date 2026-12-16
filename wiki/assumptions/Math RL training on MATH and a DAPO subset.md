---
type: assumption
summary: "Math reasoning RL training uses the 7,500-question MATH training split or a 3,840-question subset of the DAPO training set."
axis: data
source: "[[song2025outcome]]"
locator: "Section 2.1"
review: draft
---

The training data for the math-reasoning experiments are the 7,500-question training split of MATH (the easy dataset) and a 3,840-question subsample of the DAPO training set (the medium dataset). A further hard dataset keeps questions from these sets on which the base model's pass@512 is zero (Section 2.1).

```quote
In this paper, we primarily investigate LLM RL training for math reasoning. We test two models: $\mathtt{Llama\text{-}3.1\text{-}8B\text{-}Instruct}$ (Dubey et al., 2024) and $\mathtt{Qwen\text{-}2.5\text{-}7B\text{-}Base}$ models (Yang et al., 2024). We use two datasets: an easy dataset and a medium difficulty dataset. The easy dataset is the train split of the $\mathtt{MATH}$ dataset (Hendrycks et al., 2021) with a total of 7500 questions. For the medium dataset, we subsample 3840 questions from the training set of $\mathtt{DAPO}$ (Yu et al., 2025).
```

## Remarks

- The condition fixes the training sets; the test sets (MATH-500, AIME2024/2025 and AMC23) are stated in the same section of the source.
