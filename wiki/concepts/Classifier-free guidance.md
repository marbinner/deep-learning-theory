---
type: concept
summary: "Combining the conditional and the unconditional score to sharpen samples, and which distribution the guided sampler draws from."
home: "[[Architectures]]"
prerequisites: ["[[Diffusion models]]"]
frameworks: []
models: []
architectures: ["[[Diffusion models]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> Classifier-free guidance replaces the conditional score in a diffusion sampler by a fixed linear combination of the conditional and the unconditional score, which sharpens the samples towards the condition at the cost of diversity. It does not sample a power-tempered conditional distribution, and what it does sample depends on the sampler and on the data distribution: the exact answers that exist are for Gaussian-mixture conditionals, where guidance scales the component features and reweights the mixture towards one sample, and, in a two-component equal-variance mixture, guidance leaves the basin a trajectory has entered independent of the guidance strength.

> [!notation]
> - $u$ — a point in the data space: the input of a density, or the state of the sampler at a diffusion time.
> - $q$ — a density on the data space: the unconditional, conditional or noised density that the formula names.
> - $\tau$ — the diffusion time, running from the data at $0$ to the noise at $1$.
> - $c$ — a conditioning value: a class label or a prompt.
> - $\gamma$ — the classifier-free guidance strength.
> - $\alpha_1$ — the inner edge of the support intervals of the one-dimensional mixture components.
> - $\alpha_2$ — the outer edge of the support intervals of the one-dimensional mixture components; see $\alpha_1$.

**Classifier-free guidance** (CFG) is the sampling-time combination of the two score estimates a diffusion model is trained to give, the conditional one $\nabla_u \log q_\tau(u\mid c)$ and the unconditional one $\nabla_u \log q_\tau(u)$, into the single field $\gamma\,\nabla_u\log q_\tau(u\mid c) + (1-\gamma)\,\nabla_u\log q_\tau(u)$ that the sampler integrates, with $\gamma$ the guidance strength. [[ho2022classifierfree]] introduced it as a way to obtain the low-temperature, truncated-sampling effect of [[Diffusion models]] guidance without training an auxiliary classifier, and it is the dominant conditioning method of text-to-image diffusion models ([[bradley2024classifierfree]], Section 1; [[jin2025stagewise]], Section 1). The theory of what the guided sampler actually outputs stands on shaky footing next to that use: [[bradley2024classifierfree]] show that the shortcut most often assumed — that CFG samples the conditional distribution raised to a power — is false, and the exact answers that exist are for Gaussian-mixture conditionals, where the output is a reweighted, scaled mixture ([[pfrommer2026understanding]], Theorem 3.4) or an entropy bound ([[wu2024theoretical]]). This page states the method, the distribution it does not sample, and the restricted settings in which its output is known.

## Intuition

The conditional score points towards regions where the conditioned data is dense; the unconditional score points towards regions where all the data is dense. Taking more of the conditional score than the unconditional one, $\gamma > 1$, tilts the field towards the condition and away from the data as a whole: the field adds the conditional score with a weight $\gamma$ that grows with the guidance and subtracts the unconditional score with the weight $\gamma-1$ that grows with it, so each step moves the sample away from where all the data is dense and towards where the conditioned data is. In the words of the source, guidance "decreases the unconditional likelihood of the sample while increasing the conditional likelihood" ([[ho2022classifierfree]], Section 5), and the same tilt sharpens the generated samples towards the points of the condition that are farthest from the other components ([[chidambaram2024what]], Section 7) while making them less varied.

The tilt is not the gradient of a classifier's log-likelihood in general. With exact scores the field $\gamma\,\nabla_u\log q_\tau(u\mid c) + (1-\gamma)\,\nabla_u\log q_\tau(u)$ equals the score modified by classifier guidance with the *implicit* classifier $q(c\mid u)\propto q(u\mid c)/q(u)$ — the classifier obtained by inverting the generative model with Bayes' rule — at the same guidance strength: with exact scores both routes give the same combination of the two exact score estimates at the source's weight `$w$`, which is $\gamma-1$ ([[ho2022classifierfree]], Section 3). What differs is what each route uses: classifier guidance with a trained classifier uses the gradient of that classifier, which is not the implicit one, while CFG combines the two score estimates of one network, which with learned, unconstrained models form a non-conservative vector field and need not be the score of any scalar potential at all. The tilt is also not the same as tempering a distribution by raising it to a power: [[chidambaram2024what]] motivate guidance as sampling from the *unconditional* distribution $q$ reweighted by the conditional likelihood — the source writes the tilted density as `p(x) * p(z|x)^(1+w)` (Section 1, Eq. 2) — a power of the likelihood factor, never of the conditional density — and raising a distribution to a power before adding noise and adding noise afterwards do not commute; the combination the sampler uses is the second of the two ([[chidambaram2024what]], Section 1).

One picture of what guidance does, from the analysis of [[chidambaram2024what]], is a competition between the two components of a mixture. When the current sample sits closer to the component that is *not* the condition, the unconditional score there is dominated by that component and the guided field pushes hard towards the guided one, with speed proportional to $\gamma$; when the sample already sits near the guided component, the two scores nearly cancel and the field moves at a speed that does not grow with $\gamma$ ([[chidambaram2024what]], Section 2.2). The source offers this force picture as intuition rather than theorem: in its words, guidance "somehow biases the distribution of the correct component to points that are 'farther' from the other component" ([[chidambaram2024what]], Section 2.2); what it proves is that the output lies in the interval $(\alpha_2(1-O(1/\sqrt{\log w})),\,\alpha_2)$ near the outer edge of the guided component, with probability close to one ([[chidambaram2024what]], Theorem 4).

## The smallest model that shows it

The model the sources on this page solve exactly is one-dimensional with a Gaussian conditional: the equal-weight mixture $q(u)=\tfrac12\mathcal{N}(u;1,1)+\tfrac12\mathcal{N}(u;-1,1)$, with the condition selecting the positive component, and the [[Variance-preserving Gaussian interpolant|variance-preserving noising process]]. [[wu2024theoretical]] call sampling from Gaussian mixture models the prototypical problem that allows precise theoretical characterizations (Section 1.2), and [[chidambaram2024what]] analyze this mixture, proving that for guidance strength $\gamma$ large enough the output is positive with probability close to one and lies at distance of order $\sqrt{\gamma}$ from the origin with probability close to one:

![[Guidance concentrates an equal-variance Gaussian mixture near the positive edge]]

Two features of the method are already visible here. The output is not the conditional distribution tempered by any power: the tempered distribution would stay a mixture of two Gaussians with fixed weights, while the guided output concentrates almost all of its mass at order $\sqrt{\gamma}$ on the positive side ([[chidambaram2024what]], Theorem 5), and the proof notes a bifurcation at the initialization: samples starting to the left of $-2w-1$ in the source's parameter never become positive ([[chidambaram2024what]], Section 4.2). And the push is not uniform: the source splits the evolution into three regimes by the posterior probabilities of the two components at the current time, and when the sample sits closer to the component that is *not* the condition the guided field pushes towards the guided one with speed proportional to the guidance, while once the sample is already closer to the guided component the speed does not grow with the guidance ([[chidambaram2024what]], Section 2.2).

## Formal statement

The method itself is a rule for the sampler, recorded as a condition of the setup. With the conditional and unconditional velocities of the noised distributions, [[Classifier-free guidance of a diffusion flow with exact scores]] records the exact-score form, and [[Continuous-time classifier-free guidance with DDIM or DDPM sampler]] records the two continuous samplers it is applied inside.

What the rule produces is the question. The most natural guess is the gamma-powered conditional, $q_\gamma(u\mid c)\propto q_0(u)^{1-\gamma}q_0(u\mid c)^{\gamma}$, which is what tilting the *data* distribution before noising would give. [[bradley2024classifierfree]] rule it out, and show that the two samplers disagree with each other as well:

![[Classifier-free guidance does not sample the gamma-powered conditional distribution]]

![[DDPM classifier-free guidance is a DDIM predictor with a Langevin corrector]]

The first statement says the guess fails for some joint distribution of data and condition; the second says what the stochastic sampler is at least: in the continuous-time limit the DDPM variant is a DDIM denoising step followed by a Langevin corrector step for the gamma-powered distribution at strength $2\gamma-1$. The deterministic variant is left open, and no formula for the output in the general multimodal case is known ([[bradley2024classifierfree]], Section 5.2).

Where the output is known exactly, it is a reweighted scaled mixture. For a conditional that is a Gaussian mixture whose components share one covariance and sit at one Mahalanobis radius from a center, with the unconditional a single Gaussian at that center, [[pfrommer2026understanding]] solve the guided flow in closed form:

![[The guided density of a common-radius Gaussian mixture is a reweighted scaled mixture]]

The density is the mixture with its means and covariance scaled by $\gamma$, multiplied by a reweighting that, for $\gamma>1$, peaks at the sample reached from zero initial noise and decays at infinity ([[pfrommer2026understanding]], Theorem 3.4): the source names the two effects Component-Specific Magnification — the covariance and the component-specific features, the offsets of the component means from the center, scaled by $\gamma$ — and Mode Collapse — the reweighting focusing the density around the single sample reached from zero initial noise — and says they explain the exaggeration of class-specific features and the loss of sample diversity ([[pfrommer2026understanding]], Section 3). [[jin2025stagewise]] analyze a mixture of equal-variance isotropic Gaussians and separate the dynamics into stages: with the same initial noise, the early guided trajectory stays in expectation closer to the guidance-scaled class-weighted mean than the conditional one,

![[Early guidance pulls trajectories toward the scaled class mean]]

the middle stage separates the modes but, in a two-component mixture with equal-norm means, leaves the basin of attraction of the weaker mode independent of the guidance strength over the times up to which the source tracks it,

![[The weaker mode of an equal-variance Gaussian mixture keeps a guidance-independent basin]]

and the analysis of [[wu2024theoretical]] bounds the aggregate: under its Gaussian-mixture model, a non-degenerate covariance and the ordering of initial entropies in the theorem, guidance never increases the differential entropy of the guided DDIM output ([[wu2024theoretical]], Theorem 4.2).

![[Guidance never increases the differential entropy of the guided DDIM output]]

And guidance does not rescue an imperfect score. With scores estimated only to squared $L^2$ error $\varepsilon$, there is a compactly supported mixture and a guidance strength growing like $\sqrt{\log\log(1/\varepsilon)}$ for which the guided ODE lands outside the support of the data with probability close to one:

![[Small score errors push the guided ODE off the support of the data]]

## Evidence and limits

The empirical case is the one [[ho2022classifierfree]] make on class-conditional ImageNet. Sweeping the guidance weight from $0$ to $4$, the best FID comes at a small guidance ($w=0.1$ or $0.3$) and the best Inception score at a strong one ($w\ge 4$), with FID decreasing and Inception score increasing monotonically in between (Table 1 and Figure 4 at $64\times 64$, Table 2 and Figure 5 at $128\times 128$); at $w=0.3$ the model's FID on $128\times 128$ ImageNet outperformed the classifier-guided ADM-G of [[dhariwal2021classifier]] (2.43 against 2.97, Table 2). The same sweep shows the cost the method pays: increasing guidance decreases sample variety, which the authors state as a design question for deployed models ([[ho2022classifierfree]], Sections 4.1 and 5).

What the theory does not settle is as clear as what it does. The counterexamples of [[bradley2024classifierfree]] are one-dimensional and mostly unimodal in the conditional, and the predictor-corrector characterization covers only the stochastic sampler; the deterministic variant is open, as is any explicit formula for the output in general ([[bradley2024classifierfree]], Section 5.2). The exact-density results assume a Gaussian mixture with one shared covariance and, in [[pfrommer2026understanding]], components at one Mahalanobis radius from the center — the source itself calls sharing the covariance between conditional and unconditional unrealistic and leaves more general distributions to future work — and [[jin2025stagewise]] gives all components one isotropic variance. The image experiments of [[jin2025stagewise]] measure global diversity — the multimodal coverage across the class — and within-mode contraction, the similarity of samples within one mode under perturbation; they do not measure the mass of each mode within a conditioning class. [[pfrommer2026understanding]] tracks the share of one mode for selected prompts (its Figure 8) but not the mass of every mode, and neither measures the width of a mode. The open problem [[Effect of guidance on diversity]] states what is missing: a model in which mode width varies independently of weight and separation, and a per-mode mass as a function of guidance. The results on this page are Gaussian or shared-covariance settings: [[bradley2024classifierfree]] and [[chidambaram2024what]] are one-dimensional, and [[pfrommer2026understanding]], [[jin2025stagewise]] and [[wu2024theoretical]] are in $\mathbb{R}^d$ with shared- or isotropic-covariance mixtures.

## Relation to other ideas

Classifier-free guidance is the classifier-free form of [[Diffusion models]] guidance: [[dhariwal2021classifier]] temper the conditional score with the gradient of an auxiliary classifier, and [[ho2022classifierfree]] replace that gradient by the difference of the conditional and unconditional scores of one jointly trained network, at the price of two forward passes per sampling step. The connection is resemblance rather than identity: the modified score of classifier guidance is proportional to the conditional density times the classifier likelihood raised to the guidance weight, and the exact-score combination of the two score estimates plays the role that tempered classifier score plays ([[ho2022classifierfree]], Section 3), but the two are not the same field.

It is also the default answer to the question of how to condition a diffusion model: the conditioned model alone underperforms in practice, for reasons that are unclear ([[bradley2024classifierfree]], Section 1), and the guided sampler has no simple distributional identity, which the source lists as an open problem (Section 5.2). The page [[Effect of guidance on diversity]] collects the open question of how guidance redistributes mass between modes of different widths within one conditioning class, which none of the results on this page answers.

The results on this page concern what the guided sampler outputs for a given data distribution. They say nothing about what the network learns: [[Small score errors push the guided ODE off the support of the data]] constructs score estimates within a prescribed error whose guided trajectories leave the support of the data, and the generalization decomposition of [[bradley2024classifierfree]] (Section 5.1) separates the ideal-guidance distribution from the real sampler's output. Sampling with guidance is one of the ways a diffusion model's output distribution departs from its data distribution; [[Sampling guarantees for diffusion models]] is the page on the unguided case.

> [!claim]
> The page shows no figure. No figure in `dlt figures` draws the subject of this page — the guided field as a combination of two score estimates, or the guided output density of a mixture — and a figure that shows what no cited statement says would be original research, which this page does not add.