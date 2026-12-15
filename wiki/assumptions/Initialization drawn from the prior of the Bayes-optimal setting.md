---
type: assumption
summary: The learner's parameters start at a draw from the same prior that generated the teacher's weights, the prior of the Bayes-optimal setting.
axis: initialization
source: "[[maillard2024bayes]]"
locator: "Section 2"
review: draft
---

The learner's weights are initialized at a draw $\theta^{(0)}$ from the prior $P_{\mathrm{prior}}$ over the parameters — the same prior from which the teacher's parameters $\theta^\star$ are drawn in the [[Bayes-optimal setting]]. Training then starts from a point that is distributed like the target itself, and the ensemble of runs over initializations is the ensemble over draws of that prior.

> [!notation]
> - $P_{\mathrm{prior}}$ — the prior over the parameters of the [[Bayes-optimal setting]], from which both the teacher's parameters and the learner's initialization are drawn.

```quote
Minimization of the loss over the weights $\mathbf{W}=(\mathbf{w}_{k})_{k=1}^{m}$ is commonly done using gradient descent (GD): one initializes the weights as $\mathbf{W}^{(0)}\sim P_{\rm prior}$ and then updates them to minimize the empirical loss, for an appropriately choice of learning rate, until convergence.
```

## Remarks

- The condition is the initialization of the [[Bayes-optimal setting]] applied to the learner: the prior that generated the teacher is the prior the learner is drawn from, which is what makes the posterior of the setting the posterior of the training runs as well.
- It is weaker than [[Gaussian prior on the weights]] in that it names no distribution: the prior may be any stated one, as long as the learner starts from a draw of it. In [[maillard2024bayes]] the prior is i.i.d. standard Gaussian over the teacher's weights.
- This note's own observation, not a claim the source states: a result whose conclusion depends on the average over initializations — as the averaged gradient descent of [[maillard2024bayes]] does — needs this condition, because the average is over draws of $P_{\mathrm{prior}}$; a single run needs it only where the statement compares the run with the posterior.
