---
type: definition
kind: quantity
summary: A symmetric similarity between two tasks formed from the zero-shot errors of networks trained separately on each task, normalized by their shuffled-label errors.
source: "[[li2025optimal]]"
locator: "Section 5.1, Eq. (16)"
review: draft
---

For two tasks, 1 and 2, train one network on each task, $M_1$ and $M_2$. Let $\varepsilon_2[M_1]$ be the error of $M_1$ on task 2 and $\varepsilon_{1}[M_2]$ be the error of $M_2$ on task 1. Let $\varepsilon_{2,\text{sh}}[M_1]$ and $\varepsilon_{1,\text{sh}}[M_2]$ be the errors of the same networks on the same tasks with the labels shuffled, which serve as chance-level errors. The **zero-shot transfer task similarity** is

$$\rho_{12} = 1 - \frac{1}{2}\left(\sqrt{\frac{\varepsilon_2[M_1]}{\varepsilon_{2,\text{sh}}[M_1]}} + \sqrt{\frac{\varepsilon_1[M_2]}{\varepsilon_{1,\text{sh}}[M_2]}}\right),$$

the average of the square roots of the normalized errors in the two directions.

> [!notation]
> - $\rho$ — the zero-shot transfer task similarity between two tasks; $\rho_{12}$ is that between tasks 1 and 2.
> - $\varepsilon$ — the error of a network on a task; $\varepsilon_2[M_1]$ is that of network $M_1$ on task 2.
> - $M$ — a network trained on a task; $M_1$ is trained on task 1.
> - $\text{sh}$ — the subscript marking the error with shuffled labels, $\varepsilon_{2,\text{sh}}[M_1]$.

```quote
To apply these principles, it is necessary to first measure the similarity between tasks. Here, we estimate the similarity between tasks $A$ and $B$ by measuring the zero-shot transfer performance between them (Fig. 8). [...] Since the transfer performance from task $A$ to $B$ generally differs from that of $B$ to $A$  we take the mean of both directions and define the similarity $\rho_{AB}$: [...] Here, $\epsilon_{B,sf}[W_{A}]$ represents the error on task $B$ with label shuffling, which serves as the chance-level error. The square root is taken because the error scales with the squared value of task correlation in our linear model (see Appendix C.4).
```

## Remarks

- The source writes the similarity as the Greek letter rho with subscripts A and B, and the two network weight matrices as `W_A` and `W_B`; this note writes the tasks 1 and 2 and the networks $M_1$ and $M_2$.
- The mean over the two directions makes the quantity symmetric, though the underlying transfer error need not be.
- The source computes the similarity for image tasks with the cross-entropy loss on the test set of the target task (Appendix C.4).
