---
type: assumption
summary: The scale of the initial weights is chosen to optimize final test accuracy separately for each protocol, rather than fixed once for all of them.
axis: initialization
source: "[[saglietti2022analytical]]"
locator: "Section 3, and Figure 3"
review: draft
---

The initial weights are drawn from a normal distribution whose scale is a hyperparameter, and that scale is chosen, together with the learning rate and the weight-decay intensity, to optimize the final test accuracy separately for each protocol. The comparison between a curriculum, an anti-curriculum and no curriculum is therefore made at each protocol's own best initialization, not at one initialization shared by the three.

```quote
Optimising final test accuracy separately for each curriculum strategy, we find that curriculum learning is the optimal strategy, followed by baseline (no-curriculum) and lastly anti-curriculum. [...] If not all parameters are correctly optimised, we can observe more complex scenarios. For instance, the initialisation condition for the norm of the weights of the student plays an important role. We explore this dependence by changing the variance of the normal distribution from which the initial weights are sampled from. We observe that anti-curriculum learning becomes the best strategy when the variance is large, as shown in Fig. 3 for weights of order 1.
```

## Remarks

- The condition is what makes the comparison favourable to the curriculum. The source reports that at a large initialization norm the anti-curriculum becomes the best protocol, and reads that outcome as a sign of a sub-optimal choice of the parameters (Section 3).
- The learning rate and the weight-decay intensity are tuned in the same way, but they restrict other parts of the setup; this note records only the initialization.
- The assumption does not fix a value: it says how the value was chosen. A result that names it is about the tuned comparison, not about a curriculum run from a particular scale.
