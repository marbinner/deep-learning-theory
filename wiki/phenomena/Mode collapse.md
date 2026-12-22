---
type: phenomenon
summary: "A generative adversarial network's generator produces only a subset of the modes of its target distribution, or moves between modes instead of covering them."
home: "[[Phenomena]]"
prerequisites: []
frameworks: []
models: []
architectures: ["[[Generative adversarial networks]]"]
status: partial
review: draft
---

> [!claim]
> A generative adversarial network can produce realistic samples while covering only a few of the modes of its data, or can move its mass from one mode to another rather than reproducing the whole distribution.

**Mode collapse** is a failure of a [[Generative adversarial network (definition)|generative adversarial network]] in which the generator's distribution misses part of the target distribution, or assigns almost all of its mass to a few regions and none to others ([[Mode collapse (definition)]]). It matters because a GAN can score well on sample-quality measures while omitting a large part of the data distribution: the samples look sharp, but the generator does not model the diversity of the data. The phenomenon was reported in the early GAN literature and formalized by [[lin2018pacgan]], who define it through a set on which the target has large probability and the generator small, and measure it directly on synthetic mixtures with known modes. It is distinct from [[Model collapse]], which is the degradation of models trained recursively on their own generated data.

> [!notation]
> - $\varepsilon$ — the additive error in the discriminator distance bound; the source writes `\epsilon`.

## The phenomenon

Mode collapse is a property of the marginal distribution of generated samples, not of the map from latent vectors to samples. [[lin2018pacgan]] distinguishes two notions that are often both called mode collapse: a generator that loses modes present in the target, and two distant latent vectors that map to the same or similar generated sample. Its formal definition and this page concern the first: a generator exhibits mode collapse when there is a set that carries a substantial probability under the target and very little under the generator. The source notes that the two failures can occur separately, so a definition based on the generated distribution does not detect the second.

The direct measurement on distributions with known modes shows the failure clearly. On a mixture of eight Gaussians on a circle and a mixture of 25 on a grid, a baseline GAN recovers only part of the modes, and changing the discriminator to take several samples jointly recovers many more with the same generator:

![[Packing the discriminator recovers more modes on the ring and the grid]]

The baseline GAN recovered about six of eight modes on the ring and about seventeen of 25 on the grid, while packing two samples recovered almost all of the ring's modes and nearly 24 of the 25 grid modes. Across packing factors two to four, the improvement was large; the source's preliminary parameter-size experiment found no significant evidence that the metrics improve with discriminator parameter count, suggesting that the gain does not primarily come from the extra parameters. A different small GAN, with four hidden layers of 16 tanh units, also collapses on the same ring under a different training dynamic, as the next sections describe.

## The smallest model that shows it

A small model in which the failure is proved with a generator that has enough capacity to represent the target is a three-point distribution on a circle with exact best-response training ([[arora2017generalization]], Appendix C). The target is uniform on three equally spaced angles, the generator places three equal-weight atoms at angles it chooses, and the discriminator is a sum of three Gaussian bumps around its own three angles. Alternating the two exact best responses also fails:

![[Best-response training of a three-point generator collapses onto one mode and moves between modes]]

The generator can represent the target exactly by choosing its three angles at the three target points, but the best-response iteration makes all three generator points equal to each other within $0.1$ of one target point, and in each iteration the cluster moves to a different target point. This is mode collapse in the precise sense that the generator assigns no mass to two of the three target modes while placing all its mass near the third; the cycling is an additional failure of convergence. The example shows that lack of generator capacity is not the only cause: even an expressive generator can collapse when the two players optimize in alternation.

## Explanations

Three explanations appear in the sources, and they concern different parts of the training setup.

**The objective rewards missing modes less than fake samples.** For the non-saturating generator objective with an optimal discriminator, the gradient identity is

![[The non-saturating generator gradient is the reverse KL divergence minus twice the Jensen-Shannon divergence]]

The source reads this identity as follows:

![[The non-saturating GAN objective assigns a low cost to mode dropping]]

This explanation is a heuristic reading of a proved gradient identity, not a proof about a trained generator. It attributes the tendency to mode dropping to the objective: the reversed Kullback–Leibler divergence puts a large cost on generating samples where the target has little mass and a small cost on mode dropping, and the source says the symmetric Jensen–Shannon term should not alter this behaviour.

**A finite-capacity discriminator cannot notice the missing diversity.** A second explanation does not rely on the objective's asymmetry but on the discriminator's finite parameter budget:

![[A low-capacity discriminator cannot detect a lack of diversity]]

In this result, a discriminator class with $p$ parameters cannot distinguish between a distribution and a distribution with support of order $p/\varepsilon^2$ points up to logarithmic factors when the sample is large enough, and the source adds that giving the discriminator many more samples from the distribution does not help because its capacity is limited to $p$ parameters. The result is a statement about distinguishability of distributions by a discriminator class, not about the dynamics of training.

**The training dynamics can lead to mode collapse even when the game has a good equilibrium:** On the eight-Gaussian ring the same small architecture and data were trained by simultaneous gradient descent and by local symplectic surgery:

![[Simultaneous gradient descent collapses a GAN on the eight-Gaussian ring]]

Simultaneous gradient descent quickly collapses to a few modes (five of the eight in the additional run of Appendix D), while local symplectic surgery converges to the true distribution; the source attributes the difference to their asymptotic dynamics near Nash equilibria.

## How robust is it?

Within the sources, the phenomenon is reported under different training rules, discriminator packing and discriminator width on synthetic distributions with known modes:

- **Different training dynamics.** On the eight-Gaussian ring and fully connected architecture, simultaneous gradient descent collapses while local symplectic surgery converges from the same initialization ([[Simultaneous gradient descent collapses a GAN on the eight-Gaussian ring]]). The source says the adjusted dynamics can lead to convergence to better equilibria (Section 5.2).
- **Different discriminator capacity.** A $p$-parameter discriminator class cannot distinguish between a distribution and a distribution with support of order $p/\varepsilon^2$ points up to logarithmic factors, and allowing the discriminator many more samples does not help because its capacity is limited to $p$ parameters ([[A low-capacity discriminator cannot detect a lack of diversity]]).
- **Packing the discriminator.** On both the 2D ring and the 2D grid, packing two or more samples into the discriminator recovers substantially more modes than the baseline GAN; the source's preliminary parameter-size experiment reports no significant evidence that the metrics improve with discriminator parameter count, suggesting that the benefit does not primarily stem from the extra parameters ([[Packing the discriminator recovers more modes on the ring and the grid]]). The improvement is in mode coverage rather than in individual sample quality.
- **Different numbers of modes and geometries.** The experiments cover a ring of eight modes and a grid of 25 modes, and the three-point best-response theorem covers a circle. The formal definition itself is geometry-free, and the source gives a toy example where two generators with the same total variation distance from the target have very different mode-collapse patterns, showing that total variation alone does not measure it.

The statements and experiments carry the limits their sources state. [[lin2018pacgan]] says its theoretical analysis assumes an optimal discriminator and infinite data samples (Section 6.1), and its synthetic metrics apply only to datasets with known modes (Section 3); its parameter-size results are preliminary, with large standard errors, and call for more trials (Section 3.1.1). The three-point theorem of [[arora2017generalization]] states its conclusion for the best-response procedure on the explicit three-point game with its stated starting point. The reversed-KL reading of [[arjovsky2017towards]] justifies a common conjecture about mode dropping rather than reporting a measured amount of it.

## What is not understood

Each source states its result within a restricted setting. The three-point theorem of [[arora2017generalization]] is about exact best responses from its stated starting point in an explicit finite game; the identity of [[arjovsky2017towards]] and its reading concern the gradient at an optimal discriminator; the low-capacity result of [[arora2017generalization]] is a bound on distinguishing two distributions by a $p$-parameter discriminator class; and the analysis of [[mazumdar2019finding]] is local near equilibria, as the source notes (Section 6). The experiments of [[lin2018pacgan]] and [[mazumdar2019finding]] measure coverage on the synthetic mixtures described above.

[[lin2018pacgan]] notes that no formal and agreed-upon definition of mode collapse exists in the GAN literature (Section 4.1). The source separates missing modes from the collapse of distinct latent vectors onto one sample and formalizes only the former; the two are often conflated in the literature, and the source notes that it has been suggested that the latter may cause the former.

[[arjovsky2017towards]] frames its statement about mode dropping as an explanation of what is commonly conjectured, not as a measurement of missing mass in a trained generator (Section 2.2.2). The theoretical analyses of [[lin2018pacgan]] assume an optimal discriminator and infinite data samples, and its synthetic metrics require known modes (Sections 3 and 6.1).

## See also

- [[Model collapse]], the distinct degradation of generative models trained recursively on their own outputs.
- [[Coverage collapse]], a related loss when a language model is trained on a reward: the probability of the best response goes to near zero while the average reward rises. It is proved for exact policy gradient on a constructed example with one prompt ([[Exact policy gradient can make the best response exponentially rare while the reward rises]]). There is no discriminator and no target distribution, so the explanations on this page do not carry over. What happens to several strategies that are rewarded equally is the question of [[Diversity under reward optimization]].
- [[Generative adversarial networks]], the architecture and the game in which mode collapse occurs.
