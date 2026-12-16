---
type: definition
kind: procedure
summary: An alternating gradient update of the two players of a zero-sum game in which each player's gradient is replaced by a stochastic minibatch estimate.
axis: algorithm
source: "[[chavdarova2019reducing]]"
locator: "Section 3.3, description of AltSGD"
uses: ["[[Alternating gradient descent-ascent]]", "[[Two-player zero-sum game]]"]
review: draft
---

**Stochastic alternating gradient descent-ascent** is the stochastic version of [[Alternating gradient descent-ascent]] on a [[Two-player zero-sum game|two-player zero-sum game]] with value $F$ and parameters $u,v$. At step $t$, the minimizing player takes a step with a stochastic estimate $g^u_t$ of $\nabla_u F(u_t,v_t)$ and the maximizing player then takes a step with a stochastic estimate $h^v_t$ of $\nabla_v F(u_{t+1},v_t)$:

$$u_{t+1}=u_t-\eta\,g^u_t, \qquad v_{t+1}=v_t+\eta\,h^v_t,$$

where $\eta>0$ is the learning rate. The source calls this standard method **AltSGD** and describes it as stochastic gradient with alternating updates of each player; it uses uniform sampling in its finite-sum experiment. Which minibatches produce $g^u_t$ and $h^v_t$ is not fixed by the word "stochastic": they may be independent, or they may be the same minibatch when the value is a finite sum.

```quote
(i) AltSGD: the standard method to train GANs–stochastic gradient with alternating updates of each player.
```

> [!notation]
> - $u$, $v$ — the minimizing and maximizing players' strategy vectors.
> - $F$ — the value of the game, as in [[Two-player zero-sum game]].
> - $g^u_t$, $h^v_t$ — stochastic estimates of the two players' gradients at step $t$.

## Remarks

- The definition records the alternating order and the use of stochastic gradient estimates; it leaves the coupling between the two samples open, which is why the page [[Noise in alternating gradient updates]] treats same-minibatch and independent-minibatch updates separately.
- The source's AltSGD experiment is on a finite sum over $n$ terms with uniform sampling; the definition itself applies to any unbiased stochastic gradient oracle.
