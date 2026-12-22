---
type: result
summary: A closed-form denoiser that sees part of the noisy image collapses onto one training image when the log of the sample size is below the information in what it sees, and spreads over many when it is above.
rigor: heuristic
provenance: published
source: "[[hunt2026exact]]"
locator: "Section 4, Eqs. (4) and (5); Appendix D.5, Theorems D.1 and D.2"
assumes: ["[[Bayesian information-restricted denoiser]]", "[[Concentrated surprisal of a restricted observation of the noised image]]", "[[Independent samples from a distribution]]", "[[Sample size tending to infinity]]", "[[Gaussian noising of a data distribution]]"]
uses: ["[[Mutual information]]", "[[Entropy of a random variable]]"]
independent-of: [initialization]
architectures: ["[[Diffusion models]]"]
shows: ["[[Memorization of the training set]]"]
about: ["[[Why diffusion models generalize]]", "[[Generalization and memorization in diffusion models]]"]
review: draft
---

Let $\hat D_j$ be a [[Bayesian information-restricted denoiser]] built from $n$ independent training images, and let $\zeta_j$ be the restricted observation of a noised test image. Under [[Concentrated surprisal of a restricted observation of the noised image]], as $\log n$ and the mutual information $\mathrm{I}(x; \zeta_j)$ between the clean image and the observation grow together, the mean entropy of the posterior weights is, to leading order,

$$\mathbb{E}\bigl[\mathrm{H}(\hat\pi(\zeta_j))\bigr] = \begin{cases} \log n - \mathrm{I}(x; \zeta_j) & \text{if } \log n > \mathrm{I}(x; \zeta_j), \\ 0 & \text{if } \log n \le \mathrm{I}(x; \zeta_j). \end{cases}$$

In the second case the weights collapse onto one training image, which the source calls memorization. The boundary between the two is $\log n = \mathrm{I}(x; \zeta_j)$. The information grows as the noise falls, so a denoiser with a fixed observation can be on one side of the boundary early in the reverse process and on the other side late.

```quote
Thus the phase transition boundary is exactly given by the equation
$$\ln|\mathcal{D}|=I(\varphi;\mathcal{C}_{x,t}).$$
[...]
Intuitively, more mutual information than the entropy $\ln|\mathcal{D}|$ of the uniform prior on the training data makes Bayesian guessing easy with zero posterior entropy $S[P_{train}(\varphi|\mathcal{C}_{x,t})]$ leading to memorization, while less mutual information makes Bayesian guessing hard with positive posterior entropy.
```

> [!notation]
> - $\hat\pi(\zeta_j)$ — the vector of posterior weights of the $n$ training images, given the observation.
> - $\mathrm{H}$ — the entropy of a probability distribution, in nats.

## Derivation

The source reads the weights as the Boltzmann distribution of a random energy model. The energy of a training image is minus the log-likelihood of the observation, and the number of states is $n$. For a fixed observation the energies are independent, because the training images are. A saddle point approximation gives the entropy: it is $\log n$ minus the divergence of the posterior of the clean image from its prior while this is positive, and zero after the model freezes (Theorem D.1). Averaging over test observations turns the divergence into the mutual information (Theorem D.2).

## Remarks

- **What is learned.** Nothing is trained. The training set is fixed, the denoiser is computed from it in closed form, and the time that enters is the diffusion time through the noise level.
- The source states the result as a theorem. It is filed as heuristic, because the proof counts states with a saddle point approximation at leading order and makes assumptions on the rate function of the energies that are not checked for image data.
- That collapse needs at least $\log n$ of information follows from Fano's inequality without these assumptions. The converse does not (Section 4 and Appendix E.1 of the source).
- For a noised training image, in place of a test image, the source needs a further concentration assumption (Theorem D.3).
- For real images the information is not known, and the source compares the entropy measured on CIFAR-10 and CelebA with a Gaussian upper bound on it (Figure 3).
