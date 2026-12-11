---
type: assumption
aliases: [Full-batch GD]
summary: Each task's fine-tuning and the joint training run full-batch gradient descent with a fixed step size on the task's empirical loss.
axis: algorithm
source: "[[zhou2025vectors]]"
locator: "Section 2"
about: ["[[Task arithmetic and model merging]]"]
review: draft
---

Fine-tuning each task minimizes its empirical loss $\overline{L}_t(\theta)$ — the loss $\ell(\hat y, y)$ on one example averaged over that task's training examples — by full-batch [[Gradient descent (definition)|gradient descent]] with a fixed step size $\eta$, and joint training on the summed loss runs the same iteration from the same initialization.

```quote
For analytical clarity, we model learning as standard full–batch gradient descent with a fixed step size $\eta$, rather than stochastic or mini–batch variants. This assumption, common in theoretical studies of convergence and generalization [2, 21], simplifies the derivations while preserving key insights into the learning dynamics.
```



## Remarks

- The source says its theory does not apply exactly when a stochastic or adaptive optimizer is used instead, and treats such optimizers as approximations to gradient descent (Section 3).
- A per-task dataset and loss are part of the setup this restricts; the source indexes tasks by $t$ and writes the epoch of fine-tuning as a superscript on the parameters.