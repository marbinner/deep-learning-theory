---
type: concept
summary: "Gradient methods on saddle-point objectives such as those of GANs, where cycling and divergence can replace convergence."
home: "[[Optimization]]"
prerequisites: ["[[Two-player zero-sum game]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Simultaneous gradient descent on a two-player zero-sum game can be attracted to critical points that are not local Nash equilibria. The first paper's remedy adjusts the dynamics so that its only attracting equilibria are the differential Nash equilibria, on the event that the iterates stay bounded ([[mazumdar2019finding]]); the second lifts the game to the distributions of the players' strategies, where one flow's limit is an approximate Nash equilibrium when it converges and another's time-averaged measures reach an approximate mixed Nash equilibrium at a finite horizon ([[domingoenrich2020mean]]).

**Min-max optimization** is the training of two players through one value function: one player descends and the other ascends, and the object of interest is an equilibrium of the game rather than a minimum of a loss. It is the shape of [[Generative adversarial networks|generative adversarial network]] training, of robust training against an adversary, and of many multi-agent problems; the hub [[Optimization]] lists it among the settings in which cycling and divergence can replace convergence. The page states what the game is, what the theory says about what gradient dynamics on it converge to, and what the two remedies in the literature — an adjusted dynamics whose only attracting equilibria are the differential Nash equilibria, and a lift of the game to the distributions of the players' strategies — prove and leave open. It follows two papers: one that diagnoses the failure of simultaneous gradient descent and gives an adjusted dynamics ([[mazumdar2019finding]]), and one that lifts the game to mean-field dynamics over the players' strategies and gives guarantees for two of them ([[domingoenrich2020mean]]).

No interactive figure of this wiki plots the quantity that these results are about, so the page shows none.

## Intuition

A [[Two-player zero-sum game|two-player zero-sum game]] is played between two players over strategy vectors through one value function: the first minimizes it, the second maximizes it. A local Nash equilibrium is a pair of strategies that neither player can improve by moving alone. The natural algorithm is simultaneous gradient descent: each step, the first player descends in its own variables and the second ascends in its own, both reading the same value function.

The intuition for why this should work is the convex-concave case: when the value is convex in the first player's variables and concave in the second's, every critical point satisfies the conditions of a Nash equilibrium, so there are no non-equilibrium critical points for the dynamics to be attracted to ([[mazumdar2019finding]], Section 2.1). The difficulty is that the value of a game is not convex-concave in general, and when it is not, the dynamics can be attracted to points that are not equilibria. The reason is that the Jacobian of the dynamics at a critical point is not the Hessian of the value: it is a block matrix whose diagonal blocks are the two players' Hessians and whose off-diagonal blocks are the mixed second derivatives, and the off-diagonal blocks — the antisymmetric part — can make a critical point that is not an equilibrium locally asymptotically stable. The first paper makes this precise with a two-dimensional example ([[mazumdar2019finding]], Example 4): a critical point at which one player's Hessian block is indefinite can have all the eigenvalues of the dynamics' Jacobian with strictly positive real part, so the dynamics is attracted to it, while the conditions on the Hessian blocks rule out its being a local Nash equilibrium.

The remedies the page states attack the problem from two sides. The first adjusts the dynamics itself: it adds to the gradient field a term built from the Jacobian so that the adjusted flow has the differential Nash equilibria as its only attracting equilibria, and it implements the adjustment with a two-timescale iteration that needs only Jacobian-vector products ([[mazumdar2019finding]]). The second lifts the game: it replaces the players' strategies by the distributions they induce, and runs gradient flows on those distributions; the paper shows that framing the problem in terms of measures provides geometric benefits (Section 6) and proves guarantees for two of its flows (Theorems 1 and 2) ([[domingoenrich2020mean]]). The lift is the same idea as the mixed equilibrium of game theory: a pure equilibrium, a pair of strategies, may not exist, while a mixed one, a pair of distributions, exists under compactness and continuity.

## The smallest model that shows it

The smallest setting that shows the failure is the two-dimensional game of [[mazumdar2019finding]], Section 5: a value function on the plane whose gradient dynamics has four attracting equilibria, of which three are local Nash equilibria and one is not. The non-equilibrium attractor is a critical point at which one of the two players' Hessian blocks is indefinite, and the antisymmetric part of the dynamics' Jacobian can stabilize it. The example is a Jacobian of the form the paper's Example 4 exhibits, with the conditions on its entries that the paper gives; the paper constructs a value function that realises it.

The smallest setting that shows the lift is a game with no pure equilibrium: the paper's Section 3 notes that a continuous game on compact strategy spaces can have none, while a mixed one exists under compactness and continuity (Glicksberg's theorem, which the source cites). On such a game the lifted dynamics has a mixed equilibrium to reach, and the mean-field theorems below bound what its time-averaged measures reach and what its flow converges to when it converges.

## Formal statement

The game itself:

![[Two-player zero-sum game]]

The algorithm that finds its differential Nash equilibria:

![[Local symplectic surgery]]

The failure of simultaneous gradient descent, and the two remedies:

![[Two-player zero-sum games admit critical points that are not local Nash equilibria]]

![[The local symplectic surgery dynamics have the differential Nash equilibria as their only attracting equilibria]]

![[Mean-field Langevin dynamics reach an approximate Nash equilibrium when they converge]]

![[The time-averaged Wasserstein-Fisher-Rao dynamics reach an approximate mixed Nash equilibrium]]

## Evidence and limits

The evidence is the theorems above and the experiments of the two papers. [[mazumdar2019finding]] runs simultaneous gradient descent and the adjusted dynamics on a two-dimensional game, where simultaneous gradient descent converges to all four attracting equilibria, three of them local Nash, while the adjusted dynamics converges only to the local ones, and on a small generative adversarial network training a mixture of eight Gaussians, where simultaneous gradient descent suffers mode collapse and the adjusted dynamics converges to the true distribution (Section 5). [[domingoenrich2020mean]] runs its lifted dynamics on polynomial games over spheres, where it outperforms mirror descent in high dimensions, and on mixture-of-generators generative adversarial network training, where mixtures converge faster than a single generator when the generator is under-parametrized (Section 5).

The limits are as important as the theorems.

- **The adjustment is local to equilibria.** [[The local symplectic surgery dynamics have the differential Nash equilibria as their only attracting equilibria]] says what the adjusted dynamics is attracted to near a critical point; it does not rule out limit cycles elsewhere in the space, and it assumes that local Nash equilibria exist. The tracking of the two-timescale algorithm is on the event that the iterates stay bounded ([[mazumdar2019finding]], Lemma 6 and Theorem 7).
- **The mean-field guarantees are qualitative.** [[domingoenrich2020mean]] says in its conclusions that "our results are qualitative in nature, i.e. without rates" (Section 6). [[Mean-field Langevin dynamics reach an approximate Nash equilibrium when they converge]] characterizes the stationary points of the flow but does not prove that the flow converges in time; the temperature trades the accuracy of the equilibrium against the speed of convergence, and for non-convex potentials the convergence rate of the associated Fokker–Planck equation decreases exponentially with the inverse temperature.
- **The Wasserstein-Fisher-Rao guarantee is on a time average at a finite horizon.** [[The time-averaged Wasserstein-Fisher-Rao dynamics reach an approximate mixed Nash equilibrium]] bounds the Nikaido-Isoda error of the time-averaged measures at the time $(\alpha\gamma)^{-1/2}$, not the measures themselves, and the source says so. Making the error small requires making the position step size $\gamma$ small relative to the weight step size $\alpha$, which the source notes makes mirror descent the main driver of the dynamics, while its experiments prefer much larger ratios $\gamma/\alpha$; a satisfying explanation of the gap is, in the source's words, still sought after.
- **The lift is not the parameter dynamics.** The mean-field theorems are about flows on distributions over the strategies, not about gradient descent on the parameters of two networks. [[domingoenrich2020mean]] proves a law of large numbers relating the empirical measures of the particle systems to the mean-field dynamics (Theorem 3), so the lifted dynamics is the limit of a particle system, but the guarantee is about the limit, and the paper's GAN formulation associates each generator to a single particle in a high-dimensional product space of all network parameters, which the source notes is not scalable to the large population sizes that would approximate the mean-field limit.
- **Nothing here says that alternating updates on two networks converges.** The generative adversarial network page states what the game's optimum is and what the generator's gradient does near it; whether a particular training run reaches a neighbourhood of the optimum is not settled by any result on this page. The non-saturating generator's gradient can have Cauchy coordinates with infinite expectation and variance when the discriminator is near-optimal but noisy ([[arjovsky2017towards]], Theorem 2.6); it is stated in full on [[The non-saturating generator gradient is the reverse KL divergence minus twice the Jensen-Shannon divergence]].

## Relation to other ideas

- [[Generative adversarial networks]] is the architecture whose training is a two-player zero-sum game: the generator minimizes the value and the discriminator maximizes it. The results on this page are about the game; the results on that page are about the optimum of the game and the gradient of the generator near it.
- [[Stochastic gradient descent (definition)]] is the single-player case: the convex-concave value of a game is the setting in which simultaneous gradient descent is known to converge, and the results above are about what happens when that condition fails.
- [[Uniform stability bounds the expected generalization gap]] and the stability bounds on [[Algorithmic stability]] are about a single player's update; the min-max setting adds a second player whose update changes the objective the first sees.
- [[The many-particle limit is a Wasserstein gradient flow]] is the mean-field machinery that the lift uses: the second paper's dynamics are gradient flows over measures, and the law of large numbers of [[domingoenrich2020mean]] is the particle limit that connects them to the particle systems.
- The first paper's GAN experiment shows the failure it diagnoses in practice: simultaneous gradient descent on the mixture-of-Gaussians game quickly suffers mode collapse, while the adjusted dynamics converges to the true distribution ([[mazumdar2019finding]], Section 5.2). This article's own observation: no other page of this wiki names that phenomenon; the closest is [[Dimensional collapse]], which is about the embeddings of a contrastive model occupying a low-dimensional subspace, not about a generator leaving out modes.
- [[Optimization]] is the hub that lists this page, among the settings in which cycling and divergence can replace convergence.

The gap between the guarantees and the practice is where the papers leave the question open. The adjustment is local to equilibria and the mean-field results are without rates, so neither says that a particular training run on a neural network reaches an equilibrium; and the second paper's own experiments prefer step-size ratios that its theorem does not cover ([[mazumdar2019finding]], Section 6; [[domingoenrich2020mean]], Section 6).