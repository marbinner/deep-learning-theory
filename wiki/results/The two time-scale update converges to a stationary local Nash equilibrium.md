---
type: result
summary: Under the two time-scale stochastic approximation assumptions, the updates of the two time-scale update rule converge almost surely to a stationary local Nash equilibrium.
rigor: proved
kind: theorem
provenance: published
source: "[[heusel2017gans]]"
locator: "Theorem 1 (Borkar), Appendix A2.1"
assumes: ["[[Lipschitz gradient of the training objective]]", "[[The generator learning rate eventually falls below the discriminator's]]", "[[Each player's update has a local attractor]]", "[[The parameters of the two players stay bounded]]"]
independent-of: [data, target, initialization, regime]
uses: ["[[Two time-scale update rule]]"]
about: ["[[Generative adversarial networks]]", "[[Min-max optimization]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

Train the two players of a [[Generative adversarial network (definition)|generative adversarial network]] with the [[Two time-scale update rule]], so that the discriminator has the fast learning rate $c_n$ and the generator the slow one $a_n$ with $a_n = o(c_n)$. Under assumptions (A1)–(A6) of [[heusel2017gans]] — the update fields $g$ and $h$ are Lipschitz (A1), the learning rates satisfy the conditions of [[The generator learning rate eventually falls below the discriminator's]] (A2), the stochastic gradient errors are martingale difference sequences with bounded conditional second moments (A3), for each generator parameter the discriminator's update follows an ordinary differential equation with a locally asymptotically stable equilibrium (A4), for each discriminator parameter the generator's update follows an ordinary differential equation whose solution converges to an attractor that is Lipschitz in the parameter (A5), and the parameters stay bounded (A6) — the iterates converge almost surely to $(\theta^\star, r^\star)$, where $r^\star$ is the attractor of the discriminator's update at fixed generator parameters and $\theta^\star$ the attractor of the generator's update at that attractor. The limit is a stationary local Nash equilibrium of the [[Generative adversarial game (definition)|generative adversarial game]].

```quote
#### Theorem 1 (Borkar) .

If the assumptions are satisfied,
then the updates Eq. (1)
converge to $(\bm{\theta}^{*},\bm{\lambda}(\bm{\theta}^{*}))$ a.s.

The solution $(\bm{\theta}^{*},\bm{\lambda}(\bm{\theta}^{*}))$ is a
stationary local Nash equilibrium [50], since
$\bm{\theta}^{*}$ as well
as $\bm{\lambda}(\bm{\theta}^{*})$ are local asymptotically stable
attractors with $\bm{g}\big(\bm{\theta}^{*},\bm{\lambda}(\bm{\theta}^{*})\big)=\bm{0}$ and
$\bm{h}\big(\bm{\theta}^{*},\bm{\lambda}(\bm{\theta}^{*})\big)=\bm{0}$.
```

> [!notation]
> - $r^\star$ — the attractor of the discriminator's update at fixed generator parameters, as in [[Each player's update has a local attractor]].

## Proof

The source proves it by the two time-scale stochastic approximation of Borkar 1997, with the perturbed ordinary differential equations of Hirsch 1989; the proof relies on the perturbation of the slow update rule eventually becoming small enough to allow the fast update rule to converge (Appendix C of Bhatnagar, Prasad & Prashanth 2013).

## Remarks

- The theorem is local: assumption [[Each player's update has a local attractor]] says each player's update has a *local* attractor, so the result says nothing about what happens far from a local equilibrium, and it does not say the generator reaches the global optimum of the game.
- The theorem assumes (A1)–(A6) of [[heusel2017gans]] (Appendix A2.1), including (A4), (A5) and (A6): for each fixed parameter of one player the other player's update follows an ordinary differential equation with a locally asymptotically stable equilibrium or an attractor that is Lipschitz in the parameter, and the iterates stay bounded. The note [[The parameters of the two players stay bounded]] records (A6) alone; (A4) and (A5) have no note of their own.
- The convergence is almost sure, and the rates $a_n$, $c_n$ are the sequences of [[The generator learning rate eventually falls below the discriminator's]]; the source extends the result to [[Adam]] (Theorem 2 of the source) only under conditions it states there: the momentum and second-moment parameters of Adam are set from the step rate, the full gradient of a lower bounded, continuously differentiable objective is used, the second moments of the gradient are stationary, and the gradient is Lipschitz.
- With equal time-scales this statement is not available: [[Under equal time-scales the updates revisit the solution infinitely often]] is the weaker statement the same source gives.