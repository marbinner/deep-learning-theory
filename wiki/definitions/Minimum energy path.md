---
type: definition
kind: object
summary: A continuous path between two parameter vectors whose largest loss along the path is as small as possible.
source: "[[draxler2018essentially]]"
locator: "Section 3.1"
about: ["[[Mode connectivity]]"]
review: draft
---

Let $\mathcal{L} : \mathbb{R}^p \to \mathbb{R}$ be a training loss and let $\theta_1, \theta_2 \in \mathbb{R}^p$ be two parameter vectors. A **minimum energy path** between them is a continuous path $\gamma$ from $\theta_1$ to $\theta_2$ that minimizes the largest loss on the path:

$$\gamma^\star = \arg\min_{\gamma} \max_{\theta \in \gamma} \mathcal{L}(\theta) ,$$

where the minimum is over continuous paths from $\theta_1$ to $\theta_2$.

```quote
In our case, they are minima of the loss function, i.e. they result from training the networks to convergence. The goal is to find the continuous path $p^{*}$ from $\theta_{1}$ to $\theta_{2}$ through parameter space with the lowest maximum loss: [...] Such a lowest path $p^{*}$ is called the minimum energy path (MEP) (Jónsson et al., 1998). We refer to the parameter set with the maximum loss on a path as the “saddle point” of the path because it is a true saddle point of the loss function.
```

> [!notation]
> - $\gamma$ — a continuous path in parameter space, as a set of parameter vectors.
> - $\gamma^\star$ — the minimum energy path between two given parameter vectors.

## Remarks

- The source writes the path as `p` and calls the parameter vector of largest loss on a path the *saddle point* of the path. It uses the words energy and loss interchangeably.
- The definition selects a path by its largest loss, not by its length or by its average loss.
