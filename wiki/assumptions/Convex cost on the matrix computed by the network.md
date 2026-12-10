---
type: assumption
summary: The loss is a differentiable convex function of the matrix that the network computes, and the zero matrix is not one of its minima.
axis: objective
source: "[[jacot2022saddle]]"
locator: "Section 2.1"
uses: ["[[Deep linear network (definition)]]"]
review: draft
---

The training objective is $\mathcal{L}(\theta) = C(A_\theta)$, where $A_\theta = W^{(L)} \cdots W^{(1)}$ is the matrix that the [[Deep linear network (definition)|deep linear network]] computes and $C$ is a differentiable convex function of that matrix. The zero matrix is not a global minimum of $C$, so the origin of the parameter space is a saddle point of $\mathcal{L}$ rather than a solution.

```quote
We study the dynamics of gradient descent on the loss $\mathcal{L}(\theta)=C(A_{\theta})$ for a general differentiable and convex cost $C$ on $n_{L}\times n_{0}$ matrices. To ensure a non-trivial minimisation problem, we assume that the null matrix is not a global minimum of $C$ : in this case, the origin in the parameter space is a saddle of $\mathcal{L}$.
```

> [!notation]
> - $A_\theta$ — the matrix that the network computes, $A_\theta = W^{(L)} \cdots W^{(1)}$.
> - $C$ — the cost on the matrix that the network computes, a differentiable convex function.

## Remarks

- The condition covers the squared error on a fixed training set and the matrix completion loss, which are the two costs the source uses ([[jacot2022saddle]], Section 2.1). Both are written there with a factor over the number of terms that are averaged: the samples for the squared error and the observed entries for the matrix completion loss.
- The source assumes differentiability and convexity of $C$ on the matrix, and nothing about the data or the labels: what the loss sees of them is inside $C$.
