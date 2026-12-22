---
type: result
summary: "One step of full-batch gradient descent on a two-layer linear network changes the neuron covariance by a function of the covariance itself, at every width, every step size and from every start."
rigor: proved
kind: proposition
provenance: published
source: "[[zhang2026global]]"
locator: "Section 3, Eq. (9)"
assumes: ["[[Deep linear network (definition)]]", "[[Loss of a linear network that is a differentiable function of its end-to-end matrix]]", "[[Gradient descent (definition)]]"]
uses: ["[[Neuron covariance of a two-layer linear network]]"]
quantity: ["[[Neuron covariance of a two-layer linear network]]"]
models: ["[[Deep linear network]]"]
independent-of: [data, target, initialization, regime]
about: ["[[Closure of training on a small state]]"]
review: draft
---

Take a [[deep linear network (definition)|linear network]] with $L = 2$ of any width whose loss is a [[Loss of a linear network that is a differentiable function of its end-to-end matrix|function $\mathcal{J}$ of its end-to-end matrix]], and let $\Gamma_t$ be its [[neuron covariance of a two-layer linear network|neuron covariance]] after $t$ steps of full-batch [[gradient descent (definition)|gradient descent]]. Let $D_t$ be the symmetric matrix with $\nabla\mathcal{J}(Z_t)$ in its upper right and $\nabla\mathcal{J}(Z_t)^\top$ in its lower left block, and zeros elsewhere. Then at every step and for every learning rate $\eta > 0$

$$\Gamma_{t+1} = (I - \eta D_t) \, \Gamma_t \, (I - \eta D_t) = \Gamma_t - \eta \bigl( D_t \Gamma_t + \Gamma_t D_t \bigr) + \eta^2 D_t \Gamma_t D_t .$$

Since $Z_t$ is a block of $\Gamma_t$, the next covariance is a function of the present one.

```quote
Equivalently, $W_{k+1}=W_{k}-n\tau\nabla_{W}\mathcal{L}(U_{k},V_{k})$: this is GD for $n\mathcal{L}$ with stepsize $\tau$, or for $\mathcal{L}$ with stepsize $n\tau$. Writing $W_{k+1}=M_{k}W_{k}$ with $M_{k}:=\mathrm{Id}-\tau G_{k}$ gives
```

> [!notation]
> - $D_t$ — the symmetric $(c+d) \times (c+d)$ matrix with the gradient of $\mathcal{J}$ at $Z_t$ in its off-diagonal blocks.

## Proof

Section 3 of the source, in one line: the stacked weights obey $F_{t+1} = (I - \eta D_t) F_t$, and $\Gamma_t = F_t F_t^\top$.

## Remarks

- The recursion is exact and is not an Euler step for the [[Gradient flow on two linear layers closes on the neuron covariance at every width|flow of the covariance]], because of its last term. It does not conserve what the flow conserves.
- The step uses one gradient of $\mathcal{J}$ for all units. So the same line covers a minibatch, with a function $\mathcal{J}$ that changes from step to step. The source treats the full batch.
- That the state closes does not mean that training converges. For that, see [[Gradient descent on two linear layers converges at a linear rate from every start with a positive support gap]].
