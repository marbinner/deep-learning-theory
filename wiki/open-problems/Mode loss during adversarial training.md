---
type: open-problem
summary: "When does competition for a shared generator parameter cause a low-probability mode to disappear even though the discriminator can distinguish it?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> When a single generator parameter serves both a high-probability mode and a low-probability mode, under what conditions does an adversarial update drive the generator's mass on the low-probability mode to zero even though the discriminator can distinguish that mode?

## The question

A [[Generative adversarial network (definition)|generative adversarial network]] trains one generator $g_\theta$, with one parameter vector $\theta$, against a discriminator $D$. When the data distribution has several modes, different latent vectors $z$ are mapped through the same parameters $\theta$ to different modes; there is no separate parameter for each mode. The question asks when this sharing, together with the low probability of one mode, causes that mode to disappear during adversarial training even though the discriminator can distinguish it.

> [!notation]
> - $D$ — the discriminator of the generative adversarial network discussed on this page.

The phrase "can distinguish it" is meant to exclude the statistical failure that has already been studied: a discriminator of too small a capacity cannot separate a full distribution from one that lacks its modes, as the result [[A low-capacity discriminator cannot detect a lack of diversity]] of [[arora2017generalization]] shows. The question is instead about a discriminator that has, or retains along the training run, a signal that separates the low-probability mode from generated samples, while the generator's shared parameter update nevertheless moves away from producing that mode. What is not fixed by any opened source is a precise setting with both ingredients at once: a formal notion of a mode of probability $\pi$ below that of another mode, a statement of how the generator's parameters are shared across modes, and a formal condition saying in what sense the discriminator distinguishes the rare mode along the run.

No paper opened for this page states the question as a conjecture or theorem, and no conjecture note is embedded here. The closest source, [[eide2020sample]], argues heuristically for a mechanism in which samples from one mode dominate updates of shared generator parameters, but its illustrative case has two modes of equal data probability ([[Two disjoint modes with one overrepresented]]), so it does not make the low-probability condition precise. [[li2018limitations]] studies a concrete two-mode model whose two means are parameters of one mixture, but with equal mixing weights and equal variances, and proves convergence only for an optimal discriminator. What is missing for a precise statement is therefore a parameter $\pi$ for the low-probability mode, a class of generators whose parameters are shared between modes, a definition of sustained distinguishability of that mode by the discriminator, and a threshold or characterization in terms of these quantities. The framing of the question in terms of competition for a shared parameter is the writer's reading of the gap and of the mechanism in [[eide2020sample]], not a claim that either source states such a threshold.

## What is known

**At the optimum the discriminator singles out a rare mode.** For a fixed generator, the discriminator that maximizes the game is the density ratio. The result below is from [[goodfellow2014generative]].

![[The optimal discriminator of a generative adversarial network is the density ratio]]

At a point of a data mode where the data density is positive and the generator's density is close to zero, this optimal discriminator is close to one, so it distinguishes that mode from the generator's current samples. This is the precise sense in which an optimal discriminator can satisfy the distinguishability premise of the question even when the generator puts almost no mass on a mode.

**The non-saturating objective rewards leaving modes out at the optimum.** With the discriminator fixed at its optimum, the gradient of the non-saturating generator objective is the gradient of a reverse Kullback–Leibler divergence minus twice the Jensen–Shannon divergence. The source says this justifies the common conjecture that GANs leave out an extensive amount of modes.

![[The non-saturating generator gradient is the reverse KL divergence minus twice the Jensen-Shannon divergence]]

This is an identity about the generator's gradient at the optimal discriminator, not a statement about a training run in which the discriminator is learned at the same time and the generator has finite capacity.

**The non-saturating objective changes the weight of each generated sample.** [[eide2020sample]] rewrites the non-saturating minibatch gradient as the minimax gradient of each sample multiplied by the discriminator odds.

![[The non-saturating objective reweights generated samples by discriminator odds]]

For a generated sample the weight is $(1-D_p)/D_p$, so samples the discriminator scores as realistic receive a small weight and samples it scores as fake receive a large one. Combined with the optimal discriminator formula, a region where the generator's density is low has a small weight; the source notes that the weighting and the frequency with which a region is sampled then reinforce each other.

**A heuristic shared-parameter mechanism for mode loss.** [[eide2020sample]] uses the sample weighting to argue that an overrepresented mode can crowd out an underrepresented one. In its two-mode illustration the modes are disjoint and equiprobable in the data, one is overrepresented among generated samples, and the parameter update is shared by both modes; the source says the dominant mode's updates threaten to erode the configuration needed for the other mode and that the effect grows as the other mode becomes rarer.

![[The non-saturating gradient favors an overrepresented mode]]

The statement is heuristic: the source does not prove that the erosion occurs, give a rate or a threshold, or analyze a mode whose data probability is small. It does isolate the interaction the question names — conflicting gradients from different modes through shared generator parameters, with one mode outvoting another — and it derives the per-sample weighting exactly.

**What an optimal discriminator does in a two-mode model.** In the GMM-GAN of [[li2018limitations]], the data and generator are mixtures of two unit-variance Gaussians with equal mixing weights, a shared pair of generator means is the parameter, and the discriminator class consists of unions of at most two intervals, which realizes total variation distance on this family ([[Two equal-weight unit-variance Gaussian modes]]). For this model the source proves global convergence of the optimal-discriminator dynamics and explicitly rules out mode collapse along the trajectory.

![[The optimal discriminator dynamics converge for a two-Gaussian generator without mode collapse]]

Because the modes have equal data probability and equal variance, this theorem does not test whether a low-probability mode disappears; and because the discriminator is always optimized to its optimum, it does not yet describe first-order adversarial training.

**First-order updates in the same model often fail.** In the same equal-weight two-Gaussian model, the source reports that simultaneous first-order updates and unrolled updates often fail to converge, even with many discriminator steps, through mode collapse, oscillation, vanishing gradients and a phenomenon it names discriminator collapse.

![[First-order GAN dynamics on a two-Gaussian generator often fail to converge]]

Discriminator collapse is a loss of the discriminator's own representational power: an interval of positive width shrinks to zero in a region where the generator's density exceeds the data's, after which it contributes no gradient to the generator. The finding shows that existence of an optimal discriminating discriminator is not by itself enough for first-order training to preserve modes, and it does so in a model whose modes have equal probability.

**A sufficient condition from discriminator approximation rules out mode dropping at a small IPM.** On the statistical side, [[bai2018approximability]] shows in the realizable case, where the data distribution belongs to the generator class, that if the discriminator class can approximate Wasserstein distance on that generator class, then a small integral probability metric forces the generator to be close in Wasserstein distance and hence unable to drop significant modes.

![[Restricted discriminator approximability rules out mode dropping at a small IPM]]

This guarantee is conditional on the training run attaining a small IPM; the source conjectures that the lack of diversity in real experiments may be caused by sub-optimality of the optimization rather than statistical inefficiency.

**The capacity side is a different failure.** [[arora2017generalization]] proves that a discriminator with $p$ parameters cannot distinguish a distribution from its empirical version supported on $\tilde{O}(p/\varepsilon^2)$ points.

![[A low-capacity discriminator cannot detect a lack of diversity]]

That result explains mode loss when the discriminator is too weak to see the missing mode. The question of this page assumes distinguishability is not the bottleneck and asks what happens when the generator's shared parameter update reallocates or erases a mode despite that signal. None of the results above supplies a threshold in the data probability of a mode, a proof of erosion under shared-parameter first-order dynamics, or a theorem characterizing when a low-probability mode survives.

## What a solution would have to show

A solution would have to fix a setting with all three features at once: a data distribution with at least two modes of unequal probability, a generator whose parameter vector is shared between samples from the modes (for example a mixture whose component weights and locations all depend on one network, or a neural generator with no mode-specific parameters), and a discriminator condition expressing that it distinguishes the low-probability mode along the run rather than only at an optimum.

Within such a setting, a positive answer would identify conditions — on the data probability $\pi$ of the mode, the generator's parameterization and initialization, the discriminator's steps or capacity, the batch size and optimizer — under which the generator's mass on the rare mode tends to zero (or falls below a stated threshold) in finite or asymptotic time while the discriminator keeps a stated distinguishing margin there. A negative or classification answer would prove that under some stated conditions the rare mode cannot disappear when the discriminator distinguishes it, or exhibit two setups with the same data probabilities and separate discriminators but opposite outcomes. An experiment could also settle a precisely stated version by training generators with shared and mode-specific parameters on a two-mode distribution while varying $\pi$ and measuring the low mode's mass together with the discriminator's achieved separation on it.

The known results leave each of these out. The optimal-discriminator identities of [[goodfellow2014generative]] and [[arjovsky2017towards]] fix the discriminator at its optimum and say nothing about the joint trajectory. The shared-parameter mechanism of [[eide2020sample]] is heuristic and stated for equiprobable modes, with no rate or threshold. The theorem of [[li2018limitations]] has equal mode weights and an optimal discriminator, while its first-order evidence is empirical. The restricted-approximability guarantee of [[bai2018approximability]] assumes a small IPM has already been reached and therefore does not say whether first-order training reaches it for a rare mode. The low-capacity result of [[arora2017generalization]] concerns the opposite premise, a discriminator unable to see the missing mode.

## Approaches tried

- [[goodfellow2014generative]] and [[arjovsky2017towards]]: analyze the game at the optimal discriminator, giving the density-ratio formula and the reverse Kullback–Leibler identity for the non-saturating objective. They went as far as identifying why mode dropping is compatible with the generator's objective at the optimum. They stopped at the optimal discriminator and the space of distributions; they do not analyze a first-order training run, a shared parameter competition or the effect of mode probability.
- [[eide2020sample]]: derives the discriminator-odds weight of each non-saturating sample gradient and argues that overrepresented modes dominate shared-parameter updates and can erode underrepresented modes; compares sample-weighting variants empirically on toy and image datasets. It went as far as the exact minibatch identity and a qualitative mechanism. It stopped at a heuristic argument for two equiprobable modes, without a proof, a probability threshold or a controlled low-probability experiment.
- [[li2018limitations]]: proposes the equal-weight two-Gaussian GMM-GAN with a union-of-intervals discriminator, proves convergence without mode collapse for optimal discriminator updates, and reports that first-order updates often fail through discriminator collapse, mode collapse, oscillation and vanishing gradients. It went as far as a global convergence theorem in the optimal-discriminator case and empirical failure evidence for first-order training. It stopped at equal mode weights, and it does not prove a failure theorem or isolate a rare mode that the discriminator can still distinguish.
- [[bai2018approximability]] and [[arora2017generalization]]: analyze the statistical side, showing that restricted approximability rules out mode dropping once the IPM is small, and that a low-capacity discriminator cannot detect a mode-dropped empirical distribution. They went as far as polynomial sample guarantees and an upper bound on what a $p$-parameter discriminator can distinguish. They stopped at the discriminator-approximation and optimization-success conditions; neither analyzes the finite training dynamics of a shared generator parameter on an imbalanced distribution.

No interactive figure of this wiki plots the mass of a low-probability mode against its data probability under adversarial training with shared generator parameters, so the page shows none.
