---
type: definition
kind: procedure
summary: A gradient update of a two-player zero-sum game that updates the minimizing player first and the maximizing player second, using the updated value of the minimizing player.
axis: algorithm
source: "[[gidel2019variational]]"
locator: "Section 3.1, Eq. (11)"
uses: ["[[Two-player zero-sum game]]"]
review: draft
---

**Alternating gradient descent-ascent** updates the two players of a [[Two-player zero-sum game|two-player zero-sum game]] with value $F$ and parameters $u,v$ sequentially at each step, rather than in parallel:

$$u_{t+1}=u_t-\eta\,\nabla_u F(u_t,v_t), \qquad v_{t+1}=v_t+\eta\,\nabla_v F(u_{t+1},v_t),$$

where $\eta>0$ is the learning rate. The maximizing player's step uses the value $u_{t+1}$ that the minimizing player has just produced, whereas all terms of the minimizing player's step use the old pair $(u_t,v_t)$. Compare [[Simultaneous gradient descent]], which updates both players from $(u_t,v_t)$.

For the unconstrained bilinear game $\min_\theta\max_\varphi \theta\varphi$ the source writes the same update as $\theta_{t+1}=\theta_t-\eta\varphi_t$ followed by $\varphi_{t+1}=\varphi_t+\eta\theta_{t+1}$.

```quote
The operator associated with this minimax game is $F(\theta,\phi)=(\phi,-\theta)$.
There are several ways to compute the discrete updates of this dynamics. The two most common ones are the simultaneous and the alternating gradient update rules,

$$\text{Simultaneous update:}\;\;\left\{\begin{aligned} \theta_{t+1}&=\theta_{t}-\eta\phi_{t}\\
\phi_{t+1}&=\phi_{t}+\eta\theta_{t}\end{aligned}\right.\,,\quad\text{Alternating update:}\;\;\left\{\begin{aligned} \theta_{t+1}&=\theta_{t}-\eta\phi_{t}\\
\phi_{t+1}&=\phi_{t}+\eta\theta_{t+1}\end{aligned}\right..$$
```

> [!notation]
> - $u$, $v$ — the minimizing and maximizing players' strategy vectors; the source writes `\theta` and `\phi` in the bilinear example.
> - $F$ — the value of the game, as in [[Two-player zero-sum game]].


## Remarks

- The definition is the deterministic update. Its stochastic version replaces each full gradient by a minibatch estimate; whether the two players' estimates share a minibatch is the distinction the page [[Noise in alternating gradient updates]] asks about.
- The source's example has the minimizing gradient equal to the maximizing coordinate and vice versa up to sign, so the minimizing step decreases one coordinate in the direction of the other and the maximizing step then increases the other in the direction of the new value.
