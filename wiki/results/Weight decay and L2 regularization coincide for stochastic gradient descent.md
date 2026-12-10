---
type: result
summary: With stochastic gradient descent at a fixed learning rate, decaying the weights at every step gives the same iterates as adding a quadratic penalty of the same strength to the loss.
rigor: proved
kind: proposition
provenance: published
source: "[[loshchilov2019decoupled]]"
locator: "Proposition 1, with the proof in Appendix A"
assumes: ["[[Weight decay (definition)]]", "[[L2 regularization (definition)]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [data, target, architecture, initialization, regime]
about: ["[[Weight decay]]"]
review: draft
---

Let [[Stochastic gradient descent (definition)|stochastic gradient descent]] run with a constant learning rate $\eta$ on the batch losses $f_t$, with the [[Weight decay (definition)|weight decay]] of strength $\lambda$, so that

$$\theta_t = (1 - \eta\lambda)\,\theta_{t-1} - \eta\,\nabla f_t(\theta_{t-1}) .$$

Then the iterates are the same as those of stochastic gradient descent without weight decay on the batch loss with the [[L2 regularization (definition)|L2 penalty]] of the same strength:

$$f_t(\theta) + \frac{\lambda}{2}\lVert\theta\rVert^2 .$$

The two are one iteration written twice. The gradient of the penalty is $\lambda\theta$, so a step on the penalized batch loss is

$$\theta_t = \theta_{t-1} - \eta\lambda\,\theta_{t-1} - \eta\,\nabla f_t(\theta_{t-1}),$$

which is the weight-decay step. No condition is needed on the losses, the data or the size of the model: the identity is between two update rules.

```quote
The proof for this well-known fact is straight-forward.
SGD without weight decay has the following iterates on $f_{t}^{\text{reg}}(\bm{\theta})=f_{t}(\bm{\theta})+\frac{\lambda^{\prime}}{2}\left\lVert\bm{\theta}\right\rVert_{2}^{2}$:

$$\bm{\theta}_{t+1}\leftarrow\bm{\theta}_{t}-\alpha\nabla f_{t}^{\text{reg}}(\bm{\theta}_{t})=\bm{\theta}_{t}-\alpha\nabla f_{t}(\bm{\theta}_{t})-\alpha\lambda^{\prime}\bm{\theta}_{t}.$$

(5)

SGD with weight decay has the following iterates on $f_{t}(\bm{\theta})$:

$$\bm{\theta}_{t+1}\leftarrow(1-\lambda)\bm{\theta}_{t}-\alpha\nabla f_{t}(\bm{\theta}_{t}).$$

(6)

These iterates are identical since $\lambda^{\prime}=\frac{\lambda}{\alpha}$. ∎
```

## Proof

In the source, Appendix A, by substituting the gradient of the penalty into the update and comparing the two iterations. The source's `λ′` is the coefficient of the penalty and its `λ` the decay factor per step, and the second is the learning rate times the first; this note writes both as $\lambda$, because its decay factor per step is the learning rate times $\lambda$, so the two coefficients coincide.

## Remarks

- The equivalence is exact for the iterates of the deterministic update. With a stochastic gradient the two rules still agree step by step, as the same $g_t$ enters both, but the statement is about the update rule and says nothing about which gradient is drawn.
- The equivalence is what makes "weight decay" and "L2 regularization" interchangeable for plain SGD, and the reason the two names are often used for one thing. It fails as soon as the optimizer applies a matrix to the gradient that is not a multiple of the identity, which is the next result.
- The result does not say that the decay regularizes: it says that for this optimizer the decay is a penalty on the parameters, and nothing more.
