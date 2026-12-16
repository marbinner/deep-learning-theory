---
type: open-problem
summary: "How does guidance strength change the relative masses of modes of different widths within a single conditioning class?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> Within a single conditioning class whose data distribution has several modes of unequal widths, how does the strength of classifier-free guidance change the probability mass of each mode in the samples of a diffusion model?

## The question

No paper on this page states this question as a conjecture, and none proves a result about the relative output masses of modes of different widths within one conditioning class. A precise statement of an answer would have to name the conditional data distribution and say how its modes differ in width, the unconditional distribution, the guidance rule and the sampler (an exact-score probability-flow ODE or a stated discretization or stochastic sampler), and a quantity that measures each mode's output mass as a function of guidance strength, either for every initial noise draw or in probability.

What this page reads as missing for a precise statement is a model in which the width of a mode can vary independently of its weight and its separation from the other modes, together with a computation of mode mass rather than of an aggregate quantity such as entropy, sample variety or distance from a reference point. The closest theoretical analyses on this page give all components one variance or one covariance matrix, or condition on a single component, and the empirical study that follows modes across guidance does not measure their widths. This page's reading is that without such a model the question cannot yet be posed in a form that a theorem or an experiment could settle.

## What is known

The sources on this page establish an empirical quality-diversity tradeoff and analyze several restricted settings. None of the results on this page compares the guided masses of two modes of different widths inside one conditioning class, as this page reads them.

**The method and the empirical tradeoff.** [[ho2022classifierfree]] introduces classifier-free guidance as a linear combination of conditional and unconditional score estimates and reports on class-conditional ImageNet that increasing guidance raises Inception score while lowering sample variety, with FID best at small guidance; its two-dimensional illustration places one isotropic Gaussian per class rather than several modes within one class. The guidance assumption used throughout this page is stated in [[Classifier-free guidance of a diffusion flow with exact scores]], and the continuous-time DDIM and DDPM forms in [[Continuous-time classifier-free guidance with DDIM or DDPM sampler]].

**A solvable shared-covariance model.** [[pfrommer2026understanding]] models the conditional distribution for a fixed class as a Gaussian mixture with one shared covariance matrix and component means at one common Mahalanobis radius from a center, and the unconditional distribution as a single Gaussian with that center and covariance. In this setting the guided density has a closed form and the sample share of one mode can be tracked empirically:

![[The guided density of a common-radius Gaussian mixture is a reweighted scaled mixture]]

![[The share of the zero-initial-noise mode grows with guidance in image diffusion models]]

The exact density assumes one shared covariance matrix across components; the experiment tests the predicted effects on pretrained image diffusion models without imposing that assumption. The source says in Appendix B that sharing the covariance matrix between conditional components and the unconditional distribution is unrealistic, and leaves a more general class of distributions for future work. The experiment identifies the two modes of selected prompts but does not measure or control their widths, as this page reads it.

**Equal-variance and shared-covariance mixtures.** [[jin2025stagewise]] analyzes a conditional Gaussian mixture whose components share one isotropic variance and shows how guidance changes an early-stage expectation and the basin of the weaker mode:

![[Early guidance pulls trajectories toward the scaled class mean]]

![[The weaker mode of an equal-variance Gaussian mixture keeps a guidance-independent basin]]

Both results use the same variance for every component. The source's experiments measure image diversity under guidance schedules rather than the mass of each mode within a conditioning class, and the analysis does not assign different widths to different modes.

[[wu2024theoretical]] also starts from a Gaussian mixture with one covariance matrix shared by every class component. Its diversity guarantee is a statement about differential entropy:

![[Guidance never increases the differential entropy of the guided DDIM output]]

In the source's model each class label indexes one Gaussian component, so the entropy bound is an aggregate statement about the output distribution and does not split the mass of several modes inside one class, nor compare modes of different widths.

[[chidambaram2024what]] analyzes a one-dimensional mixture of two equal-variance Gaussians when conditioning singles out one component:

![[Guidance concentrates an equal-variance Gaussian mixture near the positive edge]]

The two components have equal weight and equal variance, and the conditioning is toward the positive component rather than placing several modes inside one conditioning class, so this result does not compare widths either.

**What the guided output distribution is not.** [[bradley2024classifierfree]] rules out the shortcut that classifier-free guidance samples a gamma-powered conditional distribution and characterizes the stochastic DDPM form as a predictor-corrector:

![[Classifier-free guidance does not sample the gamma-powered conditional distribution]]

![[DDPM classifier-free guidance is a DDIM predictor with a Langevin corrector]]

The first result uses counterexamples whose conditional distributions are unimodal, and the second characterizes the stochastic DDPM variant; the source leaves explicit characterizations of the output distribution in the general multimodal case open, as well as the deterministic DDIM variant. Neither result computes the mass of modes inside one conditioning class.

## What a solution would have to show

A proof would have to choose a conditional distribution with at least two modes of different widths — for example Gaussian components with different covariance matrices, or non-Gaussian modes with different support widths — and a fixed unconditional distribution, specify the exact-score guidance rule and a sampler, and then state how the output mass of each mode depends on guidance strength. The statement could be a monotonicity claim, a formula for the mass ratio as a function of guidance strength, or a comparison of modes that differ only in width; it would have to let width vary while the weights and separation of the modes are held fixed, because all closed-form and equal-variance analyses on this page use one shared variance or covariance matrix. This requirement is this page's reading of the gap, not a claim those papers make about different widths.

A solution would also have to say which sampler it concerns. [[bradley2024classifierfree]] shows that the DDIM and DDPM variants of classifier-free guidance need not produce the same distribution and leaves the deterministic variant and general output characterization open, while the solvable density of [[pfrommer2026understanding]] is for the continuous-time flow. A theorem about mode masses should therefore state whether it holds for the probability-flow ODE, for the DDPM SDE or for a discretized sampler with bounded score error. Distinguishing a change in within-mode spread from a change in relative mass between modes is this page's own inference about what a solution to the question would have to do: the shared-covariance analysis of [[pfrommer2026understanding]] identifies two coexisting effects of guidance, scaling the covariance and component-specific features and reweighting the scaled mixture toward the guided zero-noise point, while [[wu2024theoretical]] uses differential entropy as its measure of diversity, which this page reads as an aggregate of spread rather than a per-mode mass.

An experiment that settles the question would have to construct or select one conditioning class with at least two modes whose widths are known or measured, vary their width independently of their weight and separation, and report the output mass of each mode across guidance strengths. Measuring the width of the generated modes as well as their mass would distinguish concentration inside a mode from transfer of mass between modes. Reusing the same initial noise draws across guidance strengths, as in the experiment of [[pfrommer2026understanding]], would let a change in mode share be attributed to guidance rather than to a fresh draw, and testing both deterministic and stochastic samplers would connect the measurement to the two theoretical variants. No source on this page performs such a controlled comparison; this paragraph states what this page reads as missing, not a result reported by any of the papers.

## Approaches tried

**Exact guided density for a shared-covariance mixture.** [[pfrommer2026understanding]] derives the guided velocity and the unique guided density for a conditional common-radius Gaussian mixture with a matching single Gaussian unconditional, obtaining a reweighting that concentrates mass at the guided endpoint of zero initial noise, and complements the theory with image experiments on FLUX-Klein-9B and Stable Diffusion 1.5. The approach goes as far as a closed-form density and a measured mode share for selected prompts, and stops at the shared-covariance and common-radius assumptions: the source says in Appendix B that equal covariance is unrealistic and leaves more general distributions to future work, and the experiment does not measure the widths of the two modes.

**Stage-wise analysis of equal-variance Gaussian mixtures.** [[jin2025stagewise]] separates the effect of guidance into an early direction shift toward a scaled class mean, a middle mode-separation stage with a guidance-independent basin for the weaker mode, and late within-mode contraction. It reaches a precise description of the two-component equal-variance case and shows that the weaker mode is not destroyed geometrically once a trajectory enters its basin. Its limit for this question is that all components share one isotropic variance, the analysis does not assign different widths to modes, and the experiments report image-level diversity rather than per-mode mass inside one conditioning class.

**Entropy and confidence for shared-covariance mixtures.** [[wu2024theoretical]] proves, for model (1.1), that guidance does not lower the posterior confidence in the guided class along the DDIM trajectory (and almost surely along the DDPM trajectory) when Assumption 3.1 holds — an isotropic common covariance, approximately orthogonal component means and strictly positive prior weights — and the guided and unguided initial states satisfy the initial ordering that the guided state's inner product with every difference of two component means is at least that of the unguided state; it also proves that guidance does not increase the differential entropy of the guided DDIM output under ordered initial entropies, with positive weights, a non-degenerate covariance and finite initial differential entropies, with a discretized analogue under step-size conditions. The approach stops short of relative mode masses because each class is one component of a shared-covariance mixture and the entropy bound is a single aggregate quantity; the source's discretization-dependent phase-transition example also uses a shared covariance and does not isolate mode width.

**Edge concentration for equal-variance or compactly supported mixtures.** [[chidambaram2024what]] analyzes the guided probability-flow ODE and shows concentration near the outer edge of a guided component for compactly supported mixtures and large positive mass at order the square root of the guidance strength for an equal-variance two-Gaussian mixture, besides showing that score error can push samples off the support. It goes far in describing the destination of a guided particle in a simple mixture, but its equal-variance components and its conditioning toward one component rather than a mixture inside one class leave out the comparison of modes of different widths.

**Counterexamples and predictor-corrector characterization.** [[bradley2024classifierfree]] shows by one-dimensional Gaussian counterexamples that DDIM and DDPM classifier-free guidance need not agree or sample the gamma-powered distribution, and identifies the SDE limit of DDPM guidance as a predictor-corrector. The counterexamples have unimodal conditionals, and the source leaves explicit output characterizations in general, and the deterministic DDIM variant, open; it gives no formula for the mass of modes inside a multimodal conditioning class. [[ho2022classifierfree]] supplies the original method and the empirical quality-diversity tradeoff, but its ImageNet metrics and one-Gaussian-per-class illustration do not separate modes or measure width within one class.
