---
type: assumption
summary: "During training, sums over the overlaps between teacher and student neurons are close to deterministic values, and any fixed number of overlaps between different neurons is close to jointly Gaussian."
axis: trajectory
source: "[[zhou2026mesoscopic]]"
locator: "Sections II.3 and III.2, Eq. (9)"
review: draft
---

For a teacher and a student of the same width, consider the normalized inner products $\langle w_i, w_j \rangle / d$ between the weight vectors of any two neurons of the two networks. Two properties are assumed along the run.

- **Concentration.** Averages over all pairs of neurons take deterministic values in the limit of large width and dimension.
- **Gaussian closure.** Any fixed number of overlaps between different neurons is jointly Gaussian to leading order. Two overlaps that share no neuron are uncorrelated, and two that share one have a covariance of $1/d$ times the overlap of the other two neurons.

```quote
We assume that, in the extensive-width limit, the order parameters concentrate on deterministic values throughout training, i.e., their stochastic SGD dynamics are well approximated by their average, [...] Here, we instead assume that a finite subset of teacher–student overlaps behave as jointly Gaussian random variables along the early portion of the SGD trajectory.
```

## Remarks

- The source supports the condition with histograms of the overlaps in simulations of width 200 and dimension 50 (Fig. 3). It does not prove it.
- The condition fails when single neurons of the student become strongly correlated with single neurons of the teacher. The source takes this failure as the mark of specialization.
