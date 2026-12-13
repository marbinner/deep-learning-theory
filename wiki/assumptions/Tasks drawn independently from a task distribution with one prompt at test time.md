---
type: assumption
axis: data
summary: The training tasks of the pretraining sample are drawn independently from the task distribution, and the test task from the same distribution; the prompt of one task holds its own observations and query input only.
source: "[[anato2026softmax]]"
locator: "Section 2.1 and Section 2.3"
review: draft
---

The problem is a sequence of tasks: for each training task the regression function is drawn independently from a task distribution, and the observations of that task are drawn from the design on that function plus Gaussian noise, the query point drawn from the same design. The pretraining sample holds a number of such tasks, drawn independently of one another, and at test time one fresh task is drawn from the same distribution: its function, its observations and its query point are independent of the pretraining sample. The estimator of a fresh task sees the prompt of that task — its input-response pairs and its query input — and the pretraining sample; it never sees the regression function or the query response of the fresh task. The goal is to estimate the value of the fresh task's function at the query input from the prompt alone.

```quote
Let $\Pi$ be a probability distribution on a class of measurable functions.
For each training task $t\in[T]$, we independently sample $f_{0}^{(t)}\sim\Pi.
[...]
An in-context estimator is a measurable map $f:\mathcal{Z}_{N}\to\mathbb{R}$ [...]
The goal of in-context learning is to estimate $f_{0}(x)$ from $Z$ alone.$
```

> [!notation]
> - $\Pi$ — the task distribution: the distribution each task's regression function is drawn from, independently of the other tasks.
> - $f_0^{(t)}$ — the regression function of training task $t$.
> - $Z$ — the prompt of one task: its input-response pairs and its query input.

## Remarks

- The condition fixes the shape of the task sequence — independent draws, one prompt per task, no reuse of a task — and says nothing about the class the functions come from or the design they come from; those are separate conditions.
- The number of tasks in the pretraining sample and the number of observations in a prompt carry the source's own letters; the statements that use this condition declare them.
- In [[No in-context rule beats the minimax rate over Besov balls]] the pretraining budget is allowed to be zero: the lower bound then holds for rules that predict from the prompt alone, with no pretraining sample.
- [[An in-context transformer empirical risk minimizer attains the minimax rate over Besov balls]] measures the risk of the estimator over the draw of the pretraining sample and over the fresh task; the second term of its bound is the cost of that first draw shrinking as the sample grows against the context length.