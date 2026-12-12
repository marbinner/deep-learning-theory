---
type: definition
kind: procedure
family: rl-algorithm
summary: "Fits a policy to an expert by supervised learning on the states that the expert visits, without interacting with the environment during training."
axis: [data, target, algorithm]
source: "[[ross2011reduction]]"
locator: "Sections 1 and 2.1"
approach:
on-policy: no
value-function: no
world-model: no
trust-region: none
baseline: none
action-space: [discrete, continuous]
review: draft
---

**Behavior cloning** is the [[supervised imitation of an expert]] fitted to a finite sample of demonstrations: it returns the policy that minimizes a surrogate loss on the states that the expert visits. With $\Pi$ the class of policies that the learner considers, $g^\star$ the expert policy, $\nu_{g^\star}$ the average distribution of the states that it induces, and $\varrho$ a loss of one policy at one state, the source's procedure returns

$$\hat g = \arg\min_{g \in \Pi} \mathbb{E}_{s \sim \nu_{g^\star}}\bigl[ \varrho(s, g) \bigr],$$

and behavior cloning is its finite-sample form: with $\mathcal{T} = \{(s_i, a_i)\}_{i=1}^{n}$ a sample of $n$ state-action pairs from the expert's distribution, it returns

$$\hat g = \arg\min_{g \in \Pi} \frac{1}{n}\sum_{i=1}^{n} \varrho(s_i, g).$$

The fit is a standard supervised learner on the states that the expert visits, so it is trained without interacting with the environment, and at run time the policy acts on its own.

```quote
A typical approach to imitation learning is to train a classifier or regressor to predict an expert’s behavior given training data of the encountered observations (input) and actions (output) performed by the expert. [...] The traditional approach to imitation learning ignores the change in distribution and simply trains a policy $\pi$ that performs well under the distribution of states encountered by the expert $d_{\pi^{*}}$. This can be achieved using any standard supervised learning algorithm.
```

> [!notation]
> - $\mathcal{T}$ — the set of demonstrations: $n$ pairs $(s_i, a_i)$ of a state and the expert's action at it.

## Remarks

- The source calls the procedure the supervised approach to imitation and does not use the name behavior cloning.
- The source's experiments use a continuous steering value in the racing game and discrete button combinations in the platform game, so the note records both action spaces.
- The source's guarantee for the procedure is [[A sequentially trained predictor costs at most quadratically in the horizon]]: for a task cost with values in the unit interval, the fitted policy's cost is at most the expert's cost plus the square of the horizon times its zero-one loss under the expert's distribution, or an upper bound on that loss.
