---
type: result
summary: Under equal time-scales and biased stochastic gradient errors, the iterates of the two time-scale update rule return infinitely often, with probability one, to the contraction region defined by the sizes of the biased errors.
rigor: proved
kind: theorem
provenance: published
source: "[[heusel2017gans]]"
locator: "Theorem 10 (Zhang), Appendix A2.3.1"
assumes: ["[[Lipschitz gradient of the training objective]]", "[[The parameters of the two players stay bounded]]", "[[The update fields are bounded with Hurwitz Jacobians]]"]
independent-of: [data, target, initialization, regime]
uses: ["[[Two time-scale update rule]]"]
about: ["[[Generative adversarial networks]]", "[[Min-max optimization]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

When the two players of a [[Generative adversarial network (definition)|generative adversarial network]] are trained by [[Two time-scale update rule|the two time-scale update rule]] at the *same* learning rate, with stochastic gradient errors that a biased estimation error subsumes, the iterates do not converge to a stationary local Nash equilibrium; what is provable is weaker: define the contraction region

$$A_c = \bigl\{ (v, u) : \alpha \ge c \, \lVert h(v, u) \rVert \ \text{ or } \ \beta \ge c \, \lVert g(v, u) \rVert, \ 0 \le c < 1 \bigr\},$$

where $\alpha$ and $\beta$ bound the biased errors of the generator's and of the discriminator's update, and under [[The update fields are bounded with Hurwitz Jacobians|the conditions of the update fields]] — the fields $g$ and $h$ are continuous, differentiable and bounded, and their Jacobians with respect to each player's own parameters are Hurwitz — the iterates return to $A_c$ infinitely often with probability one (Theorem 10, as reproduced from Zhang 2007 in Appendix A2.3.1 of the source).

```quote
Under above assumptions the iterates return to $A_{\eta}$
infinitely often with probability one (a.s.).
```

> [!notation]
> - $A_c$ — the contraction region: the set of parameter pairs at which one of the two updates is contracting at the rate $c$.
> - $\alpha$ — a bound on the biased stochastic gradient error of the generator's update.
> - $\beta$ — a bound on the biased stochastic gradient error of the discriminator's update.
> - $c$ — the contraction rate of the region, in $[0, 1)$.

## Proof

The source reproduces Theorem 10 of Zhang 2007 in its Appendix A2.3.1, where the functions of the iterates are the derivatives of a Lagrangian with respect to the dual and primal variables, which it takes from the analysis of equal time-scales in the two time-scale stochastic approximation literature.

## Remarks

- The statement is about the iterates of [[Two time-scale update rule|the two time-scale update rule]] run at one rate, not about the two time-scale rule itself; it is the weaker equal-time-scale counterpart of [[The two time-scale update converges to a stationary local Nash equilibrium]].
- The source writes the contraction rate as `$\eta$` and the region as `$A_{\eta}$`; this note writes the rate as `$c$`, because `$\eta$` is the learning rate throughout the wiki. The source writes the parameters as `\bm{\theta}` and `\bm{w}`; this note writes them as $v$ and $u$, as in [[Two time-scale update rule]].
- The region $A_c$ is defined by the sizes of the biased errors, and the source notes that the environment of the solution it revisits "can be very large" — the statement does not say the iterates approach the equilibrium, only that they return near it infinitely often.
- The theorem's assumptions are (A1)–(A4) of Appendix A2.3 of the source: the update fields are continuous, differentiable, bounded, with Hurwitz Jacobians ([[The update fields are bounded with Hurwitz Jacobians]] records (A1) alone); the martingale difference errors have bounded second moments (A2); the learning rate is positive, tends to zero and has divergent sum and convergent sum of squares (A3); and the biased error is bounded (A4). The learning-rate conditions of (A3) are the same shape as the two time-scale conditions of [[The generator learning rate eventually falls below the discriminator's]], with the single rate playing the role of both. Boundedness of the iterates is not an assumption of this theorem; it is assumed for the two time-scale theorem as its (A6) ([[The parameters of the two players stay bounded]]).
- The region is written for the biased errors of the iterates as defined in Appendix A2.3.1, where the functions of the iterates are the derivatives of a Lagrangian with respect to the dual and primal variables; the source's comment C2 notes that for the unbiased case the iterates converge, but only under the saddle point condition of the Lagrangian, and comment C1 notes that the proof of the theorem uses neither the saddle point condition nor that the functions are derivatives of one function.
- The source gives the same revisiting statement for actor-critic iterates in Appendix A2.3.2, from DiCastro & Meir; that statement is about a different pair of update rules, and this note does not record it.
- The equal-time-scale statement is the reason the two time-scale update rule exists: [[The two time-scale update converges to a stationary local Nash equilibrium]] is the convergence statement the same source proves for the rule with $a_n = o(c_n)$, and this result is what is left when the two rates are equal.
