---
type: open-problem
summary: "Which observable of a training run determines how many discriminator steps improve the next generator update before the gradient loses useful information?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> No source states a threshold on the number of discriminator steps per generator step beyond which the next generator update stops improving, and no wiki page names an observable that predicts it; what is missing is the observable and the threshold, or a proof that no such pair exists. (The "step budget" reading of the question is the writer's own framing of the gap, not a claim of any source.)

## The question

Training a [[Generative adversarial network (definition)|generative adversarial network]] alternates two updates: the discriminator is improved on its own objective, and the generator descends its objective as the discriminator stands. The question is how many discriminator steps the one update earns before the next generator update stops improving: at what point of a training run does further discriminating stop helping the generator, and what observable of the run marks that point? The reading of the gap as a "step budget" — a number of discriminator steps past which the next generator update stops improving — is the writer's own framing of what the sources leave out, not a quantity any of them states; the sources speak of rates, local stability and the losses of the two players, and none of them states a budget of steps along a run.

No paper states this as a conjecture with a threshold, so no conjecture note is embedded here. What the opened sources give is a balance in the other direction: [[nagarajan2017locally]] analyzes the limit of one step each, and [[heusel2017gans]] analyzes two rates, fast for the discriminator and slow for the generator. What is missing for a precise statement of the question is an observable — a quantity computable from a training run that does not depend on the unobservable optimum of the game — and a threshold on it that a run could be tested against.

## What is known

The known statements are all about the balance of the two updates at the level of rates and of local stability, not about a step budget, which is the writer's framing of the gap (see The question).

With the discriminator fast and the generator slow, at rates satisfying [[The generator learning rate eventually falls below the discriminator's]], and under [[Lipschitz gradient of the training objective]], [[Each player's update has a local attractor]] and [[The parameters of the two players stay bounded]], the updates of the [[Two time-scale update rule]] converge almost surely to a stationary local Nash equilibrium.

![[The two time-scale update converges to a stationary local Nash equilibrium]]

With the two rates equal, nothing stronger than the contraction statement survives.

![[Under equal time-scales the updates revisit the solution infinitely often]]

With one step each on the [[Generative adversarial game (definition)|generalized GAN objective]] under a [[The loss of the generalized GAN objective is concave|concave loss]] with $\psi''(0) < 0$ and $\psi'(0) \ne 0$ (Assumption II), simultaneous gradient steps are locally exponentially stable at an equilibrium where the generator matches the data and the discriminator is zero on its support.

![[The simultaneous updates are locally exponentially stable at a good equilibrium]]

The Wasserstein GAN can cycle indefinitely around an equilibrium under simultaneous updates even though its loss is linear, and adding the gradient-norm regularizer restores local exponential stability for any concave loss, under appropriate conditions similar to those of Theorem 3.1.

![[The gradient-norm regularizer restores local stability for any concave loss]]

In practice, on CelebA and LSUN Bedrooms all one time-scale DCGAN runs diverge, while the two time-scale update rule reaches a lower and more stable FID.

![[The one time-scale DCGAN runs diverge on CelebA and LSUN Bedrooms]]

The size of the generator's learning rate does not by itself determine how much the generator perturbs the discriminator's updates.

![[The generator learning rate does not determine the perturbation of the discriminator's updates]]

None of these bounds the number of discriminator steps between generator updates by an observable of the run: the convergence results condition on the rates of the update rule, the stability results are local to an equilibrium, and the empirical results compare rules rather than measure when a gradient stops helping.

## What a solution would have to show

A solution would give one of two things. Either an observable of a training run — computed from the run itself, without access to the data distribution or the optimum of the game — together with a threshold, such that a run that keeps taking discriminator steps past the threshold makes its next generator update worse in a precisely stated sense; or a proof that no such observable-threshold pair exists, for instance by exhibiting runs in which any observable computed from the past takes every value while the generator's next update improves or stops improving. The results above leave both out: the local stability results of [[The simultaneous updates are locally exponentially stable at a good equilibrium]] and [[The gradient-norm regularizer restores local stability for any concave loss]] are stated at an equilibrium and say nothing about the transient between them, and the convergence result [[The two time-scale update converges to a stationary local Nash equilibrium]] takes the rates as given rather than deriving a budget from the run.

## Approaches tried

- [[heusel2017gans]]: balance the two updates by their learning rates, the discriminator fast and the generator slow (the [[Two time-scale update rule]]). It went as far as almost sure convergence to a stationary local Nash equilibrium, and its equal-time-scale analysis shows what is lost when the rates are equal. It stopped at the rates: it does not say how many discriminator steps a generator update earns, and its own DCGAN runs use a generator rate larger than the discriminator's, which the source notes does not contradict the TTUR theory because the perturbation of the discriminator's updates depends on more than the generator's learning rate (Appendix A5).
- [[nagarajan2017locally]]: analyze the limit of one step each, simultaneous gradient descent on the generalized GAN objective. It went as far as local exponential stability at good equilibria, the cycling of the WGAN, and a gradient-norm regularizer that restores stability. It stopped at the equilibrium: the stability is local, the conditions are the strong ones of the realizable case, and the analysis says nothing about a budget of steps along a run.
- [[arora2017generalization]]: existence of an approximate equilibrium in the discriminator/generator game, for a generator class of mixtures at moderate capacities and dataset sizes. It bore on the target of the updates rather than their balance, and says nothing about how many discriminator steps the generator should wait for.

No interactive figure of this wiki plots the quantity that these results are about, so the page shows none.
