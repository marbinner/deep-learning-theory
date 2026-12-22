---
type: definition
kind: object
summary: "A continuous map from the parameters to a few numbers, from which the rest of the loss curve can be computed, exactly or up to a fixed error."
review: draft
---

Training is a rule that gives each start $\theta$ in a set of parameters $U$ a loss curve $t\mapsto\mathcal{L}(\theta_t)$ with $\theta_0=\theta$. A **predictive summary** with $q$ numbers is a continuous map $\psi:U\to\mathbb{R}^q$ from whose value the loss curve can be computed.

- **Exact.** If $\psi(\theta)=\psi(\theta')$, then the loss curves from $\theta$ and $\theta'$ are the same, for as long as both are defined.
- **With accuracy $\varepsilon$.** There is a map that turns each value of $\psi$ into a function of time, and this function differs from the loss curve by at most $\varepsilon$ at every time.

> [!notation]
> - $U$ — the set of parameters that training may start from, or be in when the summary is read.
> - $\psi$ — the summary.
> - $q$ — how many numbers it has.
> - $\varepsilon$ — the largest error of the predicted loss.

## Remarks

- The summary may depend on the training data and on the architecture in any way. Nothing is asked of the map that makes the prediction, not even that it is continuous or can be computed.
- Continuity cannot be dropped. There is a one-to-one map from $\mathbb{R}^p$ to $\mathbb{R}$, so without it one number is always enough.
- A state on which training closes, as in [[Closure of training on a small state]], and that determines the loss is an exact predictive summary if it is continuous. The converse is not asked: a summary need not follow an equation of its own.
