---
type: definition
kind: procedure
summary: "A rule that picks the test-time strategy and its hyperparameters for a problem and a compute budget so as to maximize accuracy."
axis: algorithm
source: "[[snell2024scaling]]"
locator: "Section 3.1, Equation 1"
review: draft
---

**Test-time compute allocation** is a rule that, for a problem and a budget of inference compute, chooses a test-time strategy and its hyperparameters — how many samples to draw, whether to draw them independently or revise an answer in sequence, and how a verifier is used — so as to maximize the probability that the answer is correct. The allocation is compute-optimal at the budget when no other choice of strategy and hyperparameters gives a higher probability there. A single allocation may be fixed for all problems, or chosen per problem from a statistic such as its difficulty.

```quote
We define the “test-time compute-optimal scaling strategy” as the strategy that chooses hyperparameters corresponding to a given test-time strategy for maximal performance benefits on a given prompt at test time. Formally, define $\operatorname{Target}(\theta,N,q)$ as the distribution over natural language output tokens induced by the model for a given prompt $q$, using test-time compute hyper-parameters $\theta$, and a compute budget of $N$. We would like to select the hyper-parameters $\theta$ which maximize the accuracy of the target distribution for a given problem.
```

## Remarks

- The definition asks for the best allocation for one problem, which needs the correct answer; the paper approximates it by selecting a strategy on a validation set for each bin of a difficulty statistic, and reports both an oracle version and one that estimates difficulty from a verifier's scores ([[snell2024scaling]], Sections 3.1 and 3.2).
- The cost of estimating a problem's difficulty is not counted in the reported budgets, which the paper names as a limitation ([[snell2024scaling]], Section 3.2).
- Allocating compute is not the same as using more of it: for a fixed allocation, accuracy still rises with the budget, and the definition concerns how that rise is made fastest.
