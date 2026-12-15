---
type: result
summary: In the DCGAN experiments of the source the size of the generator's learning rate does not determine the perturbation it induces into the discriminator's updates but only modulates it, so it may be much larger than the discriminator's.
rigor: empirical
provenance: published
source: "[[heusel2017gans]]"
locator: "Appendix A5, Section 5 (Experiments)"
assumes: ["[[Generative adversarial network (definition)]]", "[[Adam]]"]
architectures: ["[[Generative adversarial networks]]"]
unreported: [data, target, initialization, objective, regime]
review: draft
---

The convergence proof of [[The two time-scale update converges to a stationary local Nash equilibrium]] assumes that the generator's learning rate eventually becomes small enough to ensure convergence of the discriminator's learning. Appendix A5 of [[heusel2017gans]] asks how large the perturbations that the generator induces into the discriminator's updates are, and answers: they are not determined by the generator's learning rate alone but also by the loss function, the current value of the loss, the optimization method, the size of the error signals reaching the generator, the complexity of the learning task, the architecture and regularization. The size of the generator's learning rate *serves to modulate* them, so in the DCGAN experiments the generator's learning rate may be much larger than the discriminator's without inducing large perturbation into the discriminator's learning — the fact that DCGAN runs with a generator rate larger than the discriminator's rate do not contradict the two time-scale theory, which the source notes in Section 5, where the TTUR rates are $b = 10^{-5}$ and $a = 5 \times 10^{-4}$ on CelebA.

```quote
These perturbations are not only determined by the generator learning
rate but also by its loss function, current value of the loss
function, optimization method, size of the
error signals that reach the generator (vanishing or exploding
gradient), complexity of generator’s learning task, architecture of
the generator, regularization, and others.
Consequently, the size of generator learning rate
does not solely determine how
large the perturbations of the discriminator updates are but serve to
modulate them.
Thus, the generator learning rate may be much larger than the
discriminator learning rate without inducing large perturbation into
the discriminator learning.
```

## Method

The source reports in Appendix A5 an experiment with DCGAN on CelebA, where the learning rate was 0.0005 for both the discriminator and the generator: the discriminator loss decreases while the generator loss increases (Figure A14). Appendix A5 draws from it that the learning rate neither determines the perturbations nor the progress in learning for two coupled update rules, and that the choice of the learning rate for the generator should be independent from the choice for the discriminator.

## Remarks

- This is an observation about the DCGAN experiments of the source, not a theorem: it says the generator's learning rate is not the whole story of the perturbation, not by how much the other factors move it.
- The source reads this observation as an explanation of why DCGAN runs with a generator rate larger than the discriminator's do not contradict the two time-scale theory: the theory conditions on the rates of the update rule, and the perturbation of the discriminator's updates depends on more than the generator's learning rate. The source states this reading as its own in Appendix A5.
- The source does not report a measurement of the perturbation itself — only the losses of the two players and the resulting FID.
- The Figure A14 experiment measures the losses at one learning rate for both players on one dataset; it does not vary the generator's learning rate while measuring the perturbation, so the observation is that the rate does not determine the perturbation, not a measurement of how much it does.