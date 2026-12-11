---
type: assumption
summary: The initial weights are a standard initialization scaled up, so that the minimum nearest the starting point is unstable at the step sizes of the experiment.
axis: initialization
source: "[[mulayoff2024exact]]"
locator: "Section 4 and Appendix K"
review: draft
---

The weights of the network start from one shared point: a standard torch initialization, multiplied by a factor of $15$. The factor is chosen so that the Hessian at the minimum nearest the starting point is large, and that minimum violates the mean square stability criterion at the step sizes of the experiment.

```quote
we initialized the training with large weights to ensure that the minimum closest to the starting point is unstable (large weights imply large Hessians, and are thus more likely to violate the stability criterion). We used the same initial point for all the training runs to eliminate initialization effects. [...] To get large initialization, we used standard torch initialization and multiplied the initial weights by a factor of $15$.
```

## Remarks

- The condition is about where a run starts, not about the model it reaches. The source uses it to test the stability threshold: starting near an unstable minimum, together with a warm-up of the step size, forces a run out of the unstable region until it finds a stable minimum and converges as closely as it can to the threshold.
- The same point serves every run of the experiment, at every batch size and step size, so the source compares the minima at one initialization and says that this eliminates initialization effects.
- The factor of $15$ and the shared point are details of this experiment; the condition they fix is that the minimum nearest the start is unstable at the step sizes used. The sizes of the network and the number of epochs are not conditions on the setup and are reported in the Method of the result that uses this condition.