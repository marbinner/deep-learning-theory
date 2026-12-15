---
type: open-problem
summary: "When do oscillating generator weights yield a convergent distribution of samples, and when does that distribution itself keep cycling?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> Under simultaneous gradient descent on a generative adversarial game, when does a persistent oscillation of the generator's parameters leave the generated distribution converging, and when does the generated distribution itself stay on a cycle?

## The question

A [[Generative adversarial network (definition)|generative adversarial network]] is trained by moving the generator's and discriminator's parameters according to a game objective. The object of interest at the end of training is not the generator's parameter vector but the distribution of its samples, and its distance from the data distribution. These two objects can behave differently. A training run can fail to settle at a parameter vector while the generated distribution converges to the data distribution, if the generator has redundant parameterizations that all give the same distribution; and a run can settle into a cycle of the generated distribution itself, in which no iterate gives the data distribution and the samples keep moving.

The question is how the two levels are related for the dynamics of the game. Does a persistent cycle of the generator's parameters force a persistent cycle of the generated distribution? If not, what property of the generator's parameterization and of the equilibrium separates convergence in distribution from cycling distribution? This includes the sharp case in which the parameters move on a cycle while the generated distribution stays fixed along it, and the case of a limit cycle of the distribution whose time average is the data distribution even though its last iterate never reaches it.

No paper opened for this page states the question as a conjecture or theorem with both directions, and the wiki holds no conjecture note that states it. What is missing for a precise statement is a definition of a distribution-level cycle that is independent of the parameterization — for example in a metric on distributions, such as the Wasserstein distance used by [[The two time-scale update converges to a stationary local Nash equilibrium|TTUR]] — together with conditions on the generator map and on the equilibrium under which simultaneous updates either contract that distance or leave it bounded away from zero. The published results below supply one side each: explicit models where the two levels coincide and cycle, and a general local convergence theorem stated at the level of the equilibrium manifold of distributions.

## What is known

On the [[Dirac-GAN]], the generated distribution is a point mass at the generator's single parameter, so a cycle of the parameter is a cycle of the distribution. The analysis of [[mescheder2018which]] is complete for the simplest case: the continuous-time dynamics stay on a circle, the discrete dynamics move steadily away, and adding a zero-centered gradient penalty makes the equilibrium locally attracting.

![[The Dirac-GAN gradient flow stays on a circle and never converges]]

![[Simultaneous gradient descent grows away from the Dirac-GAN equilibrium]]

![[A zero-centered gradient penalty makes the Dirac-GAN locally convergent]]

On the [[Mean-learning Wasserstein GAN]] the generator's parameter is its mean shift, and the generated Gaussian distribution moves one-to-one with it. Here the source reports the two levels cycling together in simulations: the mean does not settle at the data mean under simultaneous gradient descent, while optimistic mirror descent reaches it.

![[Simultaneous gradient descent cycles on the mean-learning Wasserstein GAN]]

The general local result goes the other way, and separates the parameter from the distribution. Under a realizable equilibrium, a differentiable discriminator loss with nonzero slope and negative curvature at zero, regularity of the reparameterization manifolds, and either of two zero-centered gradient penalties, simultaneous gradient descent with a small constant learning rate converges locally to the product of the generator and discriminator equilibrium manifolds at least linearly. The generator's parameters need not converge to a single vector; the statement is that they converge to a set on which the generated distribution equals the data distribution, so the distribution converges even when the parameter orbit does not collapse.

![[Zero-centered gradient penalties make GAN training converge to the equilibrium manifold]]

The earlier local stability results of Nagarajan and Kolter, obtained for the generalized GAN objective under a concave loss and shared support of the generator and data distributions, also say that at a good equilibrium the parameter dynamics can be locally exponentially stable, and that a gradient-norm regularizer in the generator's update restores local exponential stability for any concave loss.

![[The simultaneous updates are locally exponentially stable at a good equilibrium]]

![[The gradient-norm regularizer restores local stability for any concave loss]]

In practice, one time-scale DCGAN runs on CelebA and LSUN Bedrooms diverge under the original update rule, while the two time-scale update rule reaches a lower and more stable FID.

![[The one time-scale DCGAN runs diverge on CelebA and LSUN Bedrooms]]

For the broader problem of training zero-sum games, the source of the mean-learning example proves that optimistic mirror descent, unlike gradient descent, converges in the last iterate on bilinear games; this is a statement about the players' parameters, not about a generator's distribution, and it is the theoretical basis for the optimistic method tried in the empirical GAN example.

![[Optimistic mirror descent converges in the last iterate on bilinear games]]


## What a solution would have to show

A solution would have to give one of two kinds of statement, in a setting where generator and distribution are not identified.

The first is a positive result at the level of distributions: a GAN setting with a generator whose parameterization may be redundant, a loss, a discriminator class, an update rule and an initialization, such that the iterates of the generated distribution converge to the data distribution under a metric on distributions, while the generator's parameters need not converge and may cycle; and, within that setting, a condition that separates this from the case where the generated distribution stays on a cycle of positive distance from the data distribution. The local theorem [[Zero-centered gradient penalties make GAN training converge to the equilibrium manifold]] is the closest result, because it converges to the equilibrium manifold of generator parameters rather than to a point; but it is local, it assumes the equilibrium is realizable and the parameterization manifolds regular, and it does not analyze the motion along the manifold or the resulting distributional dynamics away from equilibrium.

The second is a negative or classification result: an explicit GAN game and generator parameterization in which simultaneous gradient descent has a persistent parameter orbit whose generated distributions converge to the data distribution, and another in which the generated distributions themselves have a limit cycle bounded away from the data distribution; or a theorem relating the two levels through the derivative of the generator map at the equilibrium, analogous to the reparameterization-manifold condition in Assumption III of [[mescheder2018which]]. The simulation of the mean-learning example is only numerical evidence for a limit cycle in the simplest affine generator, and the Dirac-GAN analysis exploits a one-parameter generator whose distribution map is a bijection, so neither settles the general relation.

An experiment could train a small GAN with a deliberately overparameterized generator on a fixed target distribution, record both the parameter distance between successive iterates and the Wasserstein distance between the generated and target distributions, and look for runs in which the first stays bounded away from zero while the second goes to zero, alongside runs in which the second stays bounded away from zero. The sources opened here report the parameters and the distributions only when those are identified, so no such comparison is made in them.

## Approaches tried

- [[mescheder2018which]]: analyze the local dynamics of GAN training through the Jacobian of the update vector field at equilibrium, first on the Dirac-GAN and then for general GANs under a realizable equilibrium and zero-centered gradient penalties. It went as far as proving local convergence to the product of the generator and discriminator manifolds, so that the generated distribution converges even when the generator's parameter vector has redundant directions; it stopped at local analysis around the equilibrium and at the scalar Dirac-GAN, where the distribution map is one-to-one with the parameter.
- [[daskalakis2018training]]: identify cycling in training zero-sum games as a failure of last-iterate convergence, propose optimistic mirror descent, and study a mean-learning WGAN. Its mean-learning WGAN is a linear, one-to-one model in which the generated distribution and the mean parameter cycle together under gradient descent, and its convergence theorem for optimistic mirror descent is for bilinear games of the players' parameters rather than for the distribution of a generator; it does not address a generator whose parameterization is redundant.
- [[nagarajan2017locally]]: prove local exponential stability for simultaneous gradient descent on the generalized GAN objective and show that a gradient-norm regularizer restores stability for any concave loss. Its analysis is at the parameter equilibrium and assumes that generator and data distributions share support near equilibrium (Assumption IV), but its Assumption III already allows null directions and local subspaces of equivalent equilibria where parameter changes leave the distribution or function unchanged.
- [[heusel2017gans]]: compare one time-scale and two time-scale update rules on DCGAN and WGAN-GP training runs. It reached empirical evidence that one time-scale runs diverge on CelebA and LSUN Bedrooms while two time-scale runs are more stable, but reports divergence of runs rather than separating parameter cycles from distribution cycles.

No interactive figure of this wiki plots a distribution-level trajectory of this question, so the page shows none.
