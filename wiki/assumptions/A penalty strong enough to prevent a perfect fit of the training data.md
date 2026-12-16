---
type: assumption
summary: "Training is regularized or stopped enough that the model does not fit the training data perfectly: the L2 penalty is raised until the worst-group training accuracy falls below one, or training stops after a fixed small number of epochs."
axis: [objective, regime]
source: "[[sagawa2020distributionally]]"
locator: "Section 3.2"
review: draft
---

Training departs from the vanishing-training-loss regime of [[Training to convergence with default regularization]]: either the $\ell_2$ penalty $\lambda \lVert \theta \rVert_2^2$ is raised by several orders of magnitude above its default — to $\lambda = 1.0$ on Waterbirds and $\lambda = 0.1$ on CelebA for a ResNet50 — so that no model achieves perfect training accuracy, or training stops after a fixed small number of epochs. Both keep the worst-group generalization gap small, which is what the results on strong regularization need: the condition is on the fit, not on a particular regularizer, and it is the negation of the perfect-fit regime in the same objectives.

```quote
Here, we study if increasing regularization strength—until the models no longer perfectly fit the training data—can rescue worst-case performance. [...] We find that increasing $\lambda$ by several orders of magnitude—to $\lambda=1.0$ for Waterbirds and $\lambda=0.1$ for CelebA—does two things: 1) it prevents both ERM and DRO models from achieving perfect training accuracy, and 2) substantially reduces the generalization gap for each group. [...] As with strong $\ell_{2}$ penalties, curtailing training reduces the generalization gap and prevents models from fitting the data perfectly.
```

## Remarks

- The condition restricts the objective (the penalty added to it) and the regime (the fit reached); on MultiNLI the penalty form did not help and only early stopping did, so the source concludes that regularization — preventing the model from perfectly fitting the training data — does matter for worst-group accuracy, with the two forms as two ways of preventing it (Section 3.2).
- [[lu2022importance]]'s Theorem 1 needs the model to be driven below loss $1/n$ by gradient flow — the threshold at which its margin theorem applies, not a protection of the minority groups' fit; it is not the same condition as this one, and this note does not assume it.