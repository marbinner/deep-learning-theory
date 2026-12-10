---
type: definition
aliases: [Perturbed gradient descent, Noisy gradient descent]
kind: procedure
summary: Gradient descent in which a small random perturbation is added to the parameters whenever the gradient stays small for many steps.
axis: algorithm
source: "[[du2017gradient]]"
locator: "Section 2, Algorithm 1"
review: draft
---

A **perturbed gradient descent** run on the training objective $\mathcal{L}$ from $\theta_0$ with step size $\eta$ takes steps of [[Gradient descent (definition)|gradient descent]] and, whenever the gradient has stayed below a threshold for $s$ consecutive steps without the iterate having moved far, adds a perturbation of radius $r$ drawn uniformly from the ball of that radius and restarts the counter:

$$\theta_{t+1} = \theta_t - \eta \nabla_\theta \mathcal{L}(\theta_t) + \xi_t ,$$

with $\xi_t$ zero at every step but the perturbation step, where it is drawn uniformly from the ball of radius $r$ around the current iterate. The three numbers $s$, $r$ and $\eta$ are the algorithm's parameters and the source sets them from the smoothness constants of $\mathcal{L}$ and from the accuracy sought, so that the run reaches an approximate [[Critical point|second-order stationary point]] in a number of steps polynomial in the dimension when those constants are.

```quote
While perturbed GD takes a constant amount of time to escape each saddle point, GD will get closer and closer to the saddle points it encounters later, and thus take an increasing amount of time to escape. Eventually, GD requires time that is exponential in the number of saddle points it needs to escape, thus $e^{\Omega(d)}$ steps.
```

> [!notation]
> - $\xi_t$ — the perturbation added at step $t$: zero at every step but the one that perturbs.
> - $s$ — the number of consecutive steps of a small gradient after which the algorithm perturbs.
> - $r$ — the radius of the ball the perturbation is drawn from.

## Remarks

- The source calls the algorithm PGD and states it as Algorithm 1, quoting the bound of Jin, Ge, Netrapalli, Kakade and Jordan (2017), which this wiki has not opened and has no note for; the definition on this page is the source's own description of what the algorithm does, and the guarantee is [[du2017gradient]]'s quotation of it, not a result of this wiki.
- The perturbation is what makes the difference between this and [[Gradient descent (definition)|plain gradient descent]] in [[Gradient descent takes exponential time to escape a chain of strict saddles]]: on the function that paper constructs, plain gradient descent needs exponentially many steps to leave each saddle of a chain and the perturbed run needs about the same at each one, so the whole run is polynomial.
- It is not momentum and not a stochastic gradient: the perturbation is added deliberately, is isotropic, and is not the noise of a minibatch. Whether the perturbation is needed at all is the question [[du2017gradient]] leaves open in its Section 6.