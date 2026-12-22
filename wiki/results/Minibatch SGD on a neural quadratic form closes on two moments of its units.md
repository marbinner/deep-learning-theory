---
type: result
summary: "For a model that is one quadratic form summed over its units, the sum of the units and the sum of their outer products determine every later step of minibatch SGD, exactly and at every width."
rigor: proved
kind: theorem
provenance: published
source: "[[ziyin2026neural]]"
locator: "Theorem 2; proof in Appendix A.10"
assumes: ["[[Neural quadratic form]]", "[[Stochastic gradient descent (definition)]]"]
models: ["[[Quadratic models of training]]"]
independent-of: [data, target, initialization, objective, regime]
about: ["[[Closure of training on a small state]]"]
review: draft
---

Train a [[neural quadratic form]] with coefficients $a(x)$, $A(x)$ and $C(x)$ and $m$ units by [[Stochastic gradient descent (definition)|SGD]] on a differentiable loss, where the gradient of a step is the sum over the batch $\mathcal{S}_t$ of that step. Let $\mu$ be the sum of the units and $\Psi$ the sum of their outer products. Write $\zeta_x$ for the derivative of the loss of an example with input $x$ in the prediction, which depends on the weights through $\mu$ and $\Psi$ alone, and set

$$r = \sum_{x \in \mathcal{S}_t} \zeta_x \bigl( a(x) + 2 C(x) \mu \bigr) , \qquad G = 2 \sum_{x \in \mathcal{S}_t} \zeta_x \, A(x) .$$

Then one step changes the two moments by

$$\Delta \mu = - \eta \, ( m r + G \mu ) ,$$

$$\Delta \Psi = - \eta \bigl( r \mu^\top + \mu r^\top + G \Psi + \Psi G \bigr) + \eta^2 \bigl( m \, r r^\top + r \mu^\top G + G \mu r^\top + G \Psi G \bigr) .$$

So two such models of the same width that start with the same $\mu$ and $\Psi$ and see the same batches have the same $\mu$ and $\Psi$, and the same outputs, after every number of steps.

```quote
with identical data sampling, two neural quadratic models have $M_{a}(t)=M_{b}(t),\ \mu_{a}(t)=\mu_{b}(t)$ at any time $t$ if at initialization: [...] The learning dynamics are completely determined by $M$, $\mu$:
```

> [!notation]
> - $\mathcal{S}_t$ — the inputs of the batch at step $t$.
> - $\Delta$ — the change of a quantity in one step.
> - $\zeta_x$ — the derivative of the loss of the example with input $x$ in the prediction.
> - $r$ — a vector in $\mathbb{R}^q$ that the batch, $\mu$ and $\Psi$ determine.
> - $G$ — a symmetric $q \times q$ matrix that the batch, $\mu$ and $\Psi$ determine.

## Proof

Appendix A.10 of the source. If the units are the columns of a matrix, the gradient of a step is $r$ times a row of ones plus $G$ times that matrix. Multiplying the updated matrix by a vector of ones and by its own transpose gives the two equations.

## Remarks

- The state has $q + q(q+1)/2$ entries, where $q$ is the number of parameters of one unit. It does not grow with the width, and it does grow with the input dimension.
- The network has to be quadratic in its weights. A network with nonlinear units is so only to leading order at small weights: [[A layer with permutable units is a quadratic form in them at small weights]]. The source gives no bound on how the difference grows during training.
- Let $k$ be the dimension of the span of the vectors $a(x)$ and of the columns of $A(x)$ and $C(x)$ over the training set. If $m > k + 1$, a form with $k + 1$ units, a rescaled $A(x)$ and a rescaled learning rate has the same outputs on the training inputs at every step, when both see the same batches (Theorem 3 of the source).
- For a stack of such layers, in which the coefficients of a layer depend on the output of the layer below, the pairs of moments of all layers together close in the same way (Theorem 14 in Appendix B.4).
- With weight decay or Polyak momentum, the state at a step is determined by the history of the two moments (Corollary 2 in Appendix B.3). Adam is not covered.
- Gradients that are averaged over the batch, as in the wiki's definition of SGD, give the same equations with $\eta$ divided by the batch size.
