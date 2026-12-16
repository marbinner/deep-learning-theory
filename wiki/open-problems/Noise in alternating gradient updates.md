---
type: open-problem
summary: "When does using the same minibatch for both players stabilize an alternating update that diverges with independent minibatches?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> When does reusing the same minibatch for both players in a stochastic alternating gradient update stabilize the dynamics, when the same update with independent minibatches per player diverges?

> [!notation]
> - $u$, $v$ — the minimizing and maximizing players' strategy vectors.
> - $F$ — the value function of the game.
> - $g^u_t$ — the minimizing player's stochastic gradient estimate at step $t$.
> - $h^v_t$ — the maximizing player's stochastic gradient estimate at step $t$.
> - $\varepsilon$ — the parameter of the divergence theorem of [[chavdarova2019reducing]]; the game is $\varepsilon/2$-strongly monotone and the divergent step sizes satisfy $\eta>\varepsilon$.
> - $\mathcal{I}$ — a minibatch; the theorem requires $2|\mathcal{I}|\le n$.

## The question

Consider a [[Two-player zero-sum game]] with value $F(u,v)$ whose expected objective is a finite sum over data indices, so that each player's full gradient can be replaced by a minibatch estimate. In a [[Stochastic alternating gradient descent-ascent|stochastic alternating gradient update]], at step $t$ the minimizing player moves to $u_{t+1}=u_t-\eta g^u_t$, with $g^u_t$ an estimate of $\nabla_u F(u_t,v_t)$, and then the maximizing player moves to $v_{t+1}=v_t+\eta h^v_t$, with $h^v_t$ an estimate of $\nabla_v F(u_{t+1},v_t)$. The question is about the coupling of those two estimators:

- **Independent minibatches:** $g^u_t$ and $h^v_t$ are computed from independently drawn minibatches.
- **Same minibatch:** both $g^u_t$ and $h^v_t$ are computed from one minibatch drawn at the start of the step, so the maximizing player evaluates its estimate at the updated point $u_{t+1}$ on the same sample that produced $u_{t+1}$.

The question asks for conditions on the game, the batch size, the step size and the initialization under which the same-minibatch update is stable where the independent-minibatch update is not. "Stable" could mean that the last iterate converges, that it stays bounded, or that a uniformly averaged iterate converges; a solution should say which.

No opened paper states this question as a conjecture or theorem, and the wiki holds no conjecture note that states it. The nearest results are about deterministic [[Alternating gradient descent-ascent]] and about [[Same-sample stochastic extragradient|same-sample]] and [[Independent-sample stochastic extragradient|independent-sample stochastic extragradient]], not about alternating stochastic updates with a shared minibatch. What is missing for a precise statement is a theorem or counterexample for one explicitly specified update, a specified class of finite-sum zero-sum games, and a specified convergence criterion. The framing of the gap in terms of the two minibatch couplings is the writer's reading of the literature, not a claim of any cited paper.

## What is known

### Deterministic alternating updates already damp the oscillation

On the unconstrained bilinear game $\min_u\max_v uv$, [[Simultaneous gradient descent]] diverges geometrically from every nonzero start, while [[Alternating gradient descent-ascent]] with a step size below two, starting from any nonzero point, keeps the iterates bounded without converging to zero; the uniform average of the alternating iterates converges at a sublinear rate.

![[Alternating updates keep a bilinear game bounded where simultaneous updates diverge]]

This is a deterministic baseline. It shows that alternation alone changes divergence into bounded oscillation and that averaging can recover convergence from that oscillation. It says nothing about stochastic gradient estimates or about whether the two players' estimates share a minibatch.

### Independent minibatches can make stochastic extragradient diverge

For [[Independent-sample stochastic extragradient]], where the extrapolation and update steps use independent minibatches, for every $\varepsilon\ge0$ there is a finite-sum zero-sum game that is $\varepsilon/2$-strongly monotone and on which, from every start other than the equilibrium and with minibatches satisfying $2|\mathcal{I}|\le n$, the iterates diverge geometrically for every step size $\eta>\varepsilon$.

![[Independent-sample stochastic extragradient diverges on a finite-sum bilinear game]]

In the same paper, an experiment on a finite-sum bilinear problem with 100 terms and 100 coordinates observes that the uniformly averaged standard stochastic alternating update AltSGD fails to converge, while averaged variance-reduced extragradient converges on the same problem.

![[Chavdarova's averaged alternating stochastic update fails on their finite-sum bilinear problem]]

The experiment is evidence that a stochastic alternating update can also fail on an unconstrained finite-sum bilinear problem, but the source does not state how the two players' minibatches were coupled in AltSGD, and it proves no divergence theorem for the alternating update.

### Reusing one sample can stabilize stochastic extragradient

For [[Same-sample stochastic extragradient]], which reuses one sample in both steps, the update approximates an implicit update of the sampled operator. For strongly monotone variational inequalities with a proper lower semi-continuous strongly convex regularizer, an unbiased, almost surely monotone and Lipschitz sampled operator, and bounded variance at the solution, it converges linearly to a noise-dependent neighborhood.

![[Same-sample stochastic extragradient converges for strongly monotone variational inequalities]]

For square stochastic bilinear games, which are not strongly monotone without regularization, the last iterate of same-sample stochastic extragradient need not converge to the equilibrium, but its uniform average converges at the statistically optimal rate under bounded moments and independence of the random coupling matrix and intercept noise.

![[Same-sample stochastic extragradient with averaging converges on stochastic bilinear games]]

Both results reuse the sample that produced the first half-step at the second evaluation, and both concern stochastic extragradient, whose two half-steps are simultaneous extrapolation and update of a joint vector, not the sequential two-player update of [[Alternating gradient descent-ascent]]; the convergence statement for bilinear games needs iteration averaging rather than the last iterate alone.

### Sharing a sample is not a universal stabilizer

Same-sample stochastic extragradient can diverge almost surely under the asymmetric DSEG step-size rule that gives almost-sure convergence for independent-sample stochastic extragradient under Assumptions 2.1, 2.2, 2.4 and 2.6 on monotone Lipschitz stochastic variational inequalities over $\mathbb{R}^d$.

![[Same-sample stochastic extragradient can diverge under step sizes that converge independently]]

In two-dimensional monotone examples, the two sampling rules swap stability: on one stochastic operator same-sample extragradient is unstable while independent-sample extragradient converges, and on another the roles reverse.

![[Neither sampling rule dominates stochastic extragradient]]

Thus, in the adjacent setting of stochastic extragradient, reusing the sample can help on some games and hurt on others. No result on this page says which of these behaviors carries over to alternating gradient updates with a shared minibatch. The source also leaves open whether some other step-size rule can rescue same-sample stochastic extragradient on the divergent example.

## What a solution would have to show

A solution would fix a class of finite-sum zero-sum games, an alternating update with an explicit minibatch coupling, a step-size regime, a batch size and an initialization, and a convergence criterion: last-iterate convergence, boundedness, or convergence of an averaged iterate. It would then have to prove one of the following.

- **A positive stabilization theorem:** for some class of games and parameters, the same-minibatch alternating update converges or stays bounded, while the independent-minibatch alternating update has a specified divergence or instability property. Such a theorem would need to distinguish the two couplings directly, not only compare each with a deterministic limit. The existing positive results for same-sample stochastic extragradient ([[Same-sample stochastic extragradient converges for strongly monotone variational inequalities]] and [[Same-sample stochastic extragradient with averaging converges on stochastic bilinear games]]) do not supply this comparison for alternating updates.
- **A negative or classification theorem:** a game and step-size regime in which the independent-minibatch alternating update diverges but the same-minibatch alternating update also diverges or cycles, or two games with the same step-size rule in which sharing a minibatch changes stability in opposite directions. The results of [[yoon2026same]] show such a non-dominance for stochastic extragradient ([[Neither sampling rule dominates stochastic extragradient]] and [[Same-sample stochastic extragradient can diverge under step sizes that converge independently]]), but not for alternating updates.
- **An empirical comparison on a fixed example:** on a specified unconstrained finite-sum bilinear game, with both couplings implemented for the same alternating update and the same step sizes and initialization, a comparison of last iterates and averaged iterates. The existing AltSGD experiment of [[chavdarova2019reducing]] does not state or vary the minibatch coupling ([[Chavdarova's averaged alternating stochastic update fails on their finite-sum bilinear problem]]).

All of these would have to say what happens to the last iterate separately from what happens to an average: for stochastic bilinear games, the same-sample extragradient bound requires averaging, and the deterministic alternating iterates are bounded but do not converge to the equilibrium.

## Approaches tried

- [[gidel2019variational]]: its Proposition 1 analyzes deterministic simultaneous and alternating updates on the unconstrained bilinear game: simultaneous updates diverge geometrically while alternating updates stay bounded and their uniform average converges ([[Alternating updates keep a bilinear game bounded where simultaneous updates diverge]]). The paper also analyzes stochastic gradient estimates for simultaneous VIP updates in Section 4, including ReExtraSGD (Alg. 5), which reuses the mini-batch in the extrapolation step, but it does not compare same-minibatch and independent-minibatch alternating updates.
- [[chavdarova2019reducing]]: proves that independent-minibatch stochastic extragradient diverges geometrically on a finite-sum strongly monotone game ([[Independent-sample stochastic extragradient diverges on a finite-sum bilinear game]]) and observes that averaged AltSGD fails on a related finite-sum bilinear problem with 100 terms and 100 coordinates, where averaged variance-reduced extragradient converges ([[Chavdarova's averaged alternating stochastic update fails on their finite-sum bilinear problem]]). It went as far as a divergence theorem for extragradient with independent minibatches and an empirical failure of alternating SGD, but did not prove a divergence theorem for alternating SGD or compare same-minibatch and independent-minibatch alternating updates.
- [[mishchenko2020revisiting]]: proposes reusing one sample in the two steps of stochastic extragradient, argues that this approximates an implicit update, and proves convergence to a neighborhood for strongly monotone variational inequalities ([[Same-sample stochastic extragradient converges for strongly monotone variational inequalities]]). Its Theorem 2 gives convergence under strong monotonicity and bounded variance at the solution, and its Theorem 3 gives an ergodic merit-function rate for convex $g$ (including $g=0$) and almost surely monotone Lipschitz $F$, which covers the unregularized bilinear setting with bounded pointwise variance; it does not give a theorem for alternating updates.
- [[li2022convergence]]: analyzes same-sample stochastic extragradient on stochastic bilinear games, proves convergence of uniformly averaged iterates without strong monotonicity ([[Same-sample stochastic extragradient with averaging converges on stochastic bilinear games]]), and proves limits on the convergence of the last iterate in its appendix. It went as far as convergence rates for averaged same-sample extragradient in bilinear games; it did not compare same-sample and independent-sample samples in an alternating update.
- [[yoon2026same]]: compares same-sample and independent-sample stochastic extragradient for monotone variational inequalities. It gives both high-probability gap bounds, counterexamples where one variant diverges and the other converges ([[Same-sample stochastic extragradient can diverge under step sizes that converge independently]]), and trajectories showing neither rule dominates ([[Neither sampling rule dominates stochastic extragradient]]). It stopped at variational inequalities and stochastic extragradient, and leaves open whether another step-size rule can rescue same-sample SEG.

No interactive figure of this wiki plots alternating-update trajectories under the two minibatch couplings, so the page shows none.
