---
type: definition
kind: object
axis: objective
summary: The loss of a policy at a state that is zero when the policy takes the expert's action there and one otherwise.
source: "[[ross2011reduction]]"
locator: "Section 2"
review: draft
---

The **zero-one loss against the expert** is the loss of a policy at a state that is zero when the policy takes the action that the expert takes there and one otherwise:

$$\varrho(s,g) = \mathbf{1}\bigl\{ g(s) \neq g^\star(s) \bigr\},$$

and its expectation over the action of the policy is the probability that the policy and the expert choose different actions at $s$. A loss that upper bounds this one is used in the same way: the theorem that uses it allows such an upper bound, and its conclusion then holds with the expected value of that loss in place of the zero-one rate, which is the form in which [[supervised imitation of an expert]] is analysed.

```quote
For instance $\ell(s,\pi)$ may be the expected 0-1 loss of $\pi$ with respect to $\pi^{*}$ in state $s$, or a squared/hinge loss of $\pi$ with respect to $\pi^{*}$ in $s$. Importantly, in many instances, $C$ and $\ell$ may be the same function-- for instance, if we are interested in optimizing the learner’s ability to predict the actions chosen by an expert.
```

## Remarks

- The source writes the policy as `π`, the expert as `π*` and the loss as `ℓ`; this note inherits $g$ and $g^\star$ from [[supervised imitation of an expert]] and writes the loss $\varrho$.
- The loss is a loss of the policy at a state, and the expert's action there is fixed; the randomness in its expectation is over the policy's own choice when the policy is stochastic.
- The task cost $c$ of [[cost of a sequential policy]] and this surrogate loss can be the same function, and then the cost of the policy is the expected number of states at which it differs from the expert.
