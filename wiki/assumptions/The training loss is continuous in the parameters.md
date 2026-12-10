---
type: assumption
summary: The training loss is continuous as a function of the parameters, so that a small ball around a point stays within a small tolerance of the loss at that point.
axis: objective
source: "[[dinh2017sharp]]"
locator: "Theorem 2, proof"
review: draft
---

The training loss $\mathcal{L}$ is continuous as a function of the parameters $\theta$: for every point $\theta$ and every tolerance there is a ball around $\theta$ on which the loss stays within that tolerance of $\mathcal{L}(\theta)$.

```quote
Given $\epsilon>0$ and if we consider the loss function continuous with respect to the parameter, $C(L,\theta,\epsilon)$ is an open set containing $\theta$.
```

## Remarks

- The source states the condition in the proof of Theorem 2, not in the theorem itself; it is used there to obtain an open ball of positive volume around the minimum, on which the loss stays within the tolerance.
- Continuity is weaker than the differentiability that other conditions on the objective assume, and it is what the volume argument needs.
