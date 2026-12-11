---
type: definition
kind: procedure
axis: algorithm
summary: An ensemble predictor is a fixed convex combination of the predictions of several predictors, with weights that do not depend on the input.
review: draft
---

Let $f_1, \dots, f_M$ be predictors that map an input $x$ to a real number, and let $\alpha_1, \dots, \alpha_M$ be weights with $\alpha_j \ge 0$ and $\sum_{j=1}^{M} \alpha_j = 1$. The **ensemble predictor** is

$$\bar f(x) = \sum_{j=1}^{M} \alpha_j f_j(x) .$$

The weights are fixed in advance and do not depend on the input. The predictors $f_1, \dots, f_M$ are the **members** of the ensemble. A **deep ensemble** is the case in which the members are neural networks and each was trained from its own initialization; the weights are then usually equal, $\alpha_j = 1/M$.

> [!notation]
> - $M$ — the number of members of an ensemble.
> - $\alpha_j$ — the weight of member $j$ in the ensemble.
> - $\bar f$ — the prediction of the ensemble, the weighted average of the members.

## Remarks

- The definition is of the prediction, not of how the members are trained. The members may differ in initialization, in the data they saw or in the optimizer that trained them; those choices belong to the conditions of a statement about an ensemble, not to the definition.
- A probabilistic classifier is averaged in the same way, on its predicted probabilities rather than on its labels, as in [[lakshminarayanan2017simple]] (Section 2.4). The definition above is for a predictor with a real-valued output; for a distribution-valued output the average is taken entrywise.
- For classification, the averaged probability is not the prediction of the network with the averaged parameters: $\bar f$ is a combination of functions, and the members need not be near one another in weight space.
- [[lakshminarayanan2017simple]] uses a uniformly weighted ensemble, $\alpha_j = 1/M$. [[garipov2018loss]] average the predictions of the networks at points on a curve between two trained networks, which is an ensemble of this kind (Appendix A.6). The weights are written $\alpha_j$ here because a statement about the decomposition of the error holds for any convex combination.