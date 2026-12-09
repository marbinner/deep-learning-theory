---
type: definition
kind: object
summary: The problem of minimizing the parameter norm of a homogeneous network subject to every training example having a margin of at least one.
source: "[[lyu2020gradient]]"
locator: "Section 4.3, problem (P)"
uses: ["[[Homogeneous network]]"]
review: draft
---

Let $\Phi$ be a [[homogeneous network]] of order $L$ with parameters $\theta$, trained on data $(x_i, y_i)$ with $y_i \in \{-1, 1\}$. The margin of example $i$ is $q_i(\theta) = y_i \Phi(\theta; x_i)$, and the smallest margin is $q_{\min}(\theta) = \min_i q_i(\theta)$. The **maximum-margin problem for homogeneous networks** is

$$\min_{\theta} \frac{1}{2} \lVert \theta \rVert^2 \quad \text{such that} \quad q_i(\theta) \ge 1 \text{ for every } i .$$

> [!notation]
> - $q_i$ — the margin of training example $i$, $q_i(\theta) = y_i \Phi(\theta; x_i)$.
> - $q_{\min}$ — the smallest margin over the training set, $q_{\min}(\theta) = \min_i q_i(\theta)$.

## Remarks

- Minimizing the objective over the feasible set is equivalent to maximizing the normalized margin $q_{\min}(\theta) / \lVert \theta \rVert^L$ over all directions.
- For a linear predictor, this is the [[maximum-margin classifier]].
