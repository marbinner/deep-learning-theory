---
type: result
summary: With a score model of sufficient capacity, the minimizer of denoising score matching is the score of the noised empirical distribution, whose reverse process reproduces training samples.
rigor: proved
kind: theorem
provenance: published
source: "[[gu2025memorization]]"
locator: "Section 1, Eq. (2), Appendix A.1 and Appendix A.2"
assumes: ["[[Empirical distribution of a finite sample]]", "[[Denoising score matching]]", "[[Sufficient capacity of the score model]]", "[[Exact minimizer of the training objective]]"]
independent-of: [regime]
architectures: ["[[Diffusion models]]"]
shows: ["[[Memorization of the training set]]"]
review: draft
---

Let the training set be a finite sample $x_1, \dots, x_n$, and let $\hat P$ be its [[Empirical distribution of a finite sample|empirical distribution]]. Train a denoiser by [[Denoising score matching]], and suppose the score model has [[Sufficient capacity of the score model|sufficient capacity]] and the fitted parameters are an [[Exact minimizer of the training objective|exact minimizer]] of the objective. Then at every noise level the minimizer is the score of the law of $a x + \sigma \varepsilon$, where $x \sim \hat P$, $a$ is the scaling that the forward process applies to the clean image at that level and $\varepsilon$ is standard Gaussian — that is, of $\hat P$ scaled by $a$ and convolved with a Gaussian of standard deviation $\sigma$. The reverse process that uses these scores leads towards the empirical distribution, and its output is a nearest neighbour of its input among the training examples (Appendix A.2), so the model can only produce samples that replicate the training data.

```quote
Interestingly, it is not difficult to identify the optimal solution of equation 1 (assuming sufficient capacity of $\theta$, see proof in Appendix A.1): [...] which, however, leads the reverse process towards the empirical data distribution, defined as [...] Consequently, the optimal score model in equation 2 can only produce samples that replicate the training data, as shown in Figure 1, suggesting a memorization behavior (van den Burg & Williams, 2021).
```

> [!notation]
> - $\hat P$ — the empirical distribution of the training sample.
> - $a$ — the scaling that the forward process applies to the clean image at a noise level.

## Proof

The source derives the minimizer in Appendix A.1. For a fixed noise level, the denoising score matching objective is a convex function of the score at each noisy input, and setting its gradient to zero gives the score of the Gaussian mixture with components centred at $a x_i$ and standard deviation $\sigma$. Appendix A.2 shows that the output of the reverse process of these scores is a nearest neighbour of its input among the training samples, so it replicates the training data.

## Remarks

- The statement is about the minimizer of the objective, not about a network trained by gradient descent. The objective is non-convex in the parameters, and the source says that reaching the optimum needs sufficient capacity and that the optimization may get stuck in a local optimum.
- The source writes `\alpha_t` and `\sigma_t` for the scaling and the noise at level `t`; this note writes $a$ and $\sigma$.
- The result does not say that a trained diffusion model memorizes. It says that the optimum of its objective does, so a model that is far from the optimum can still generalize. This is the gap that [[Denoisers trained on disjoint subsets learn the same model at a large sample size]] reports from the other side.
