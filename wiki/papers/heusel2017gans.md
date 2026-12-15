---
type: paper
title: "GANs Trained by a Two Time-Scale Update Rule Converge to a Local Nash Equilibrium"
authors: [Martin Heusel, Hubert Ramsauer, Thomas Unterthiner, Bernhard Nessler, Sepp Hochreiter]
year: 2017
venue: "Advances in Neural Information Processing Systems 30 (NIPS 2017)"
arxiv: "1706.08500"
summary: Proposes the two time-scale update rule, proves almost sure convergence to a stationary local Nash equilibrium, and shows on DCGAN and WGAN-GP runs that it gives lower, more stable FID than one time-scale training.
review: draft
---

## What it shows

- With two learning rates, a fast one for the discriminator and a slow one for the generator, with the generator's eventually negligible next to the discriminator's, the joint update converges almost surely to a stationary local Nash equilibrium, provided the gradients are Lipschitz, the stochastic gradient errors are martingale difference sequences with bounded conditional second moments, the update of each player at a fixed parameter of the other has an ordinary differential equation whose solution has a local attractor or converges to one that is Lipschitz in the parameter, and the iterates stay bounded (Theorem 1, Borkar's two time-scale stochastic approximation; assumptions (A1)–(A6)).
- Under equal time-scales only a weaker statement is provable: with biased errors the iterates return infinitely often to a region defined by the sizes of the biased errors (Theorem 10 of Zhang et al. 2007, as reproduced in Appendix A2.3.1).
- Adam with the step sizes of the update rule follows a heavy-ball-with-friction ODE, and the convergence extends to Adam through that equation (Theorem 2).
- Experiments: on DCGAN, WGAN-GP and a character-level language model, TTUR reaches lower FID (or JSD) than one time-scale training at the same datasets, and on CelebA and LSUN Bedrooms all one time-scale DCGAN runs diverge (Table 1, Figures 4–7).
- Appendix A5: the perturbations that the generator induces into the discriminator's updates are not determined by the generator's learning rate alone but also by the loss function, the optimization method, the size of the error signals, the architecture and others; the learning rate modulates them, and in the DCGAN experiments the generator's learning rate is larger than the discriminator's without contradiction.

## Limits

- The convergence theorem is local: it needs the update of each player at a fixed parameter of the other to have a locally asymptotically stable attractor or to converge to one that is Lipschitz in the parameter (assumptions (A4) and (A5)), so it says nothing about what happens far from a local equilibrium, and it says nothing about the global optimum of the game, which the generator may not reach.
- The theorem is a statement about the update rule with the learning rates of assumption (A2); the paper notes that a two time-scale update is not ensured by solely adjusting the learning rates when the discriminator's update rule is a fixed relation between the two gradients (Appendix A4, on BEGAN).
- The equal-time-scale result is about the iterates returning to a region of the solution infinitely often, not about converging to it.
- The experiments compare one time-scale training with TTUR on the reference implementations of DCGAN and WGAN-GP; they do not test other ways of balancing the two updates.