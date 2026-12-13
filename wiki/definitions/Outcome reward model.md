---
type: definition
kind: procedure
family: rl-algorithm
summary: "A reward model trained to score a whole solution by whether its final answer is correct, giving the solution one score from the outcome alone."
axis: algorithm
source: "[[lightman2023lets]]"
locator: "Section 2.5, Appendix E"
approach:
on-policy:
value-function:
world-model:
trust-region:
baseline:
action-space:
review: draft
---

An **outcome reward model** (ORM) is a language model trained to score a whole solution by its outcome: whether its final answer is correct, with no score for the steps in between. For a solution $c$ — a chain of reasoning steps that ends with a final answer — the source trains the model on sampled solutions with a correct-or-incorrect label each, the label decided by automatically checking the final answer; the model makes a prediction for every token of a solution and the target is the same for every token of a solution, and at test time the score of a solution is the model's prediction at its final token, which this note writes in its own notation as

$$r(c) = \mathbb{P}\bigl(\text{correct} \mid c\bigr),$$

where $\mathbb{P}$ is the model's own predictive probability. The outcome reward model contrasts with the process reward model, which scores each step of the solution; Lightman et al. (2023) report that under best-of-N search the process-supervised model solves 78.2% of the problems of a 500-problem subset of the MATH test set against 72.4% for the outcome-supervised one ([[lightman2023lets]], Section 3).

```quote
We train ORMs following a similar methodology to Cobbe et al. (2021). We uniformly sample a fixed number of solutions per problem from the generator, and we train the ORM to predict whether each solution is correct or incorrect. [...] At test time, we use the ORM’s prediction at the final token as the overall score for the solution.
```

> [!notation]
> - $c$ — a solution: a chain-of-thought reasoning that ends with a final answer.
> - $r(c)$ — the score of the outcome reward model on the solution $c$: the model's prediction that the final answer of $c$ is correct.

## Remarks

- The source gives the model no objective: it trains the ORM to predict whether each solution is correct or incorrect (Section 2.5), makes a prediction for every token of a solution with one target for the whole solution, and uses the score of the final token as the overall score at test time, "without jointly learning a language modeling objective" (Appendix E). The formula above is this note's own notation for the prediction at the final token, not a formula of the source; the source writes the model as `ORM` and its labels as correct-or-incorrect for each sampled solution.
- The source trains the model in the same manner as the token-level verifiers of Cobbe et al. (2021): the target for every token of a solution is the same, based on whether the solution is labelled correct or incorrect, and the score of a solution is the model's score at its final token (Appendix E). Correctness is usually decided by automatically checking the final answer, but the source says the labels could be provided by humans in principle (Section 2.5).
- The automatic grading that produces the labels is not perfectly reliable: the source notes that solutions that reach the correct answer with incorrect reasoning are misgraded as correct (Section 2.5, Section 4).
- In the small-scale experiments, outcome supervision is also given by a large process-supervised reward model: a solution is marked correct exactly when that model considers every step correct (Appendix H). The source considers this the more relevant outcome-supervision baseline, because final-answer checking misgrades spurious solutions in a way that may be over-emphasized in the MATH dataset (Section 4.1).
- Lightman et al. (2023) also report that an outcome-supervised reward model can be fooled on the easiest problems: its performance slightly decreases as the number of samples grows, while the process-supervised model stays robust (Appendix G).
- The entry leaves `approach`, `on-policy`, `value-function`, `world-model`, `trust-region`, `baseline` and `action-space` empty: the source defines the model and its training and says nothing about these algorithmic choices, and it names no action space for the model. It uses the model to rank uniformly sampled solutions in a best-of-N search ([[lightman2023lets]], Section 2.1); it does not train a policy against it.