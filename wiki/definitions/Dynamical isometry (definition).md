---
type: definition
kind: property
summary: The initialization property that every singular value of the input-output Jacobian concentrates near one, so that back-propagated error vectors keep their norm and the angles between them, at every depth.
axis: initialization
source: "[[pennington2017resurrecting]]"
locator: "Section 1"
review: draft
---

An initialization of a deep network has **dynamical isometry** when every singular value of the [[Input-output Jacobian]] $J$ concentrates near $1$ as the depth $L$ grows: at initialization, back-propagated error vectors keep their norms, and the angles between different error vectors, approximately preserved, at every depth. The property is a condition on the initialization, not on training: it says how the Jacobian is shaped at the start, and whether training preserves it is a separate question the source measures in Section 3.

It is stronger than [[Critical initialization with unit mean squared Jacobian factor]]: on the critical line the mean squared singular value is $1$ at every depth, so a typical error vector keeps its norm on average, but the individual singular values can spread and grow with depth, so some directions of the Jacobian stretch or shrink far more than others.

```quote
This condition implies that on average, a randomly chosen error vector will preserve its norm under backpropagation; however, it provides no guarantees on the worst case growth or shrinkage of an error vector. A stronger requirement one might demand is that every Jacobian singular value remain close to $1$. [...] Since error information backpropagates faithfully and isometrically through the network, this stronger requirement is called dynamical isometry [10].
```

> [!notation]
> - $J$ — the input-output Jacobian, the derivative of the network's output with respect to its input.

## Remarks

- The source gives the property informally, as the requirement that every Jacobian singular value remain close to $1$, and names it dynamical isometry; it attributes the name to the earlier work on deep linear networks it cites (reference [10], [[saxe2013exact]]).
- The source measures the deviation from isometry by two quantities of the eigenvalue distribution of $JJ^\top$: the largest singular value of $J$ and the variance of that distribution, and says that a Jacobian with both much larger than $1$ is ill-conditioned and expected to train slowly (Section 2). These are metrics of the property, not part of its definition.
- Dynamical isometry as defined here is a property of the network at initialization. The source also reports that in the orthogonal tanh networks it trains, the isometry present at initialization persists for some time into training (Section 3, Figure 6).
