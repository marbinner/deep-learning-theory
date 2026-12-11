---
type: definition
kind: procedure
axis: [data, target, algorithm]
summary: The procedure that fits a policy to an expert by minimizing a surrogate loss over the states the expert visits.
source: "[[ross2011reduction]]"
locator: "Section 2.1"
review: draft
---

**Supervised imitation of an expert** is the procedure that returns the policy which minimizes a surrogate loss over the states that the expert visits. With $g^\star$ the expert policy, $\nu_{g^\star}$ the average distribution of the states that it induces over the horizon, $\Pi$ the class of policies that the learner considers, and $\varrho$ a loss of one policy at one state, the procedure returns

$$\hat g = \arg\min_{g \in \Pi} \mathbb{E}_{s \sim \nu_{g^\star}}\bigl[ \varrho(s,g) \bigr].$$

It fixes three parts of the setup: the data, which are the states the expert visits rather than those the learned policy visits; the target, which is the expert's action at each state; and the algorithm, which is a supervised fit on that distribution, by any learner that can minimize the surrogate loss. The states of the fit are those of [[cost of a sequential policy]], with the same horizon and the same notation.

```quote
The traditional approach to imitation learning ignores the change in distribution and simply trains a policy $\pi$ that performs well under the distribution of states encountered by the expert $d_{\pi^{*}}$. This can be achieved using any standard supervised learning algorithm. It finds the policy $\hat{\pi}_{sup}$:
```

> [!notation]
> - $g^\star$ — the expert policy: the rule whose actions the fit imitates.
> - $\hat g$ — the policy that the procedure returns.
> - $\Pi$ — the class of policies that the learner considers.
> - $\varrho$ — the surrogate loss of a policy at a state: how far its action is from the expert's there.

## Remarks

- The source writes the expert as `π*`, the fitted policy as `\hat{π}_{sup}`, the state distribution as `d_{π*}` and the loss as `ℓ`; this note writes them $g^\star$, $\hat g$, $\nu_{g^\star}$ and $\varrho$.
- The loss is the loss of a policy at a state, not of a single action: the source allows it to be the expected 0-1 loss of the policy against the expert, or a squared or hinge loss. [[Zero-one loss against the expert]] is the case that the theorem on the page uses.
- The source calls the procedure the supervised approach to imitation; the catalogue entry [[behavior cloning]] records the same procedure.
