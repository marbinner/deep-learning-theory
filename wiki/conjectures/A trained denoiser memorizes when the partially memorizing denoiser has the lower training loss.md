---
type: conjecture
summary: A trained denoiser memorizes its training set exactly when the training loss of a partially memorizing denoiser with the same number of parameters is no larger than that of a generalizing denoiser.
status: open
provenance: published
source: "[[buchanan2025edge]]"
locator: "Section 3"
assumes: ["[[Denoising score matching]]", "[[Sample size a polynomial multiple of the dimension]]"]
independent-of: [data, target, architecture, initialization, algorithm]
about: ["[[Why diffusion models generalize]]"]
review: draft
---

For a denoiser trained by [[denoising score matching]] on a sample of $n$ inputs, there is a weighting of the loss over the noise levels such that the trained denoiser memorizes its training set if and only if the training loss of a partially memorizing denoiser with the same number of parameters is no larger than the training loss of a generalizing denoiser. The partially memorizing denoiser is a softmax-weighted average of a subset of the training inputs, one for each of its parameters, and has no component at the distribution the data were drawn from; the generalizing denoiser is the denoiser of that distribution.

```quote
There exists a loss weighting $\lambda$ such that a trained denoiser $\bar{\bm{x}}_{\theta}$ with $M$ parameters memorizes if and only if $\mathcal{L}_{N}(\bar{\bm{x}}_{\mathrm{pmem},M},\lambda)\leq\mathcal{L}_{N}(\bar{\bm{x}}_{\star},\lambda)$.
```

## Remarks

- The source states this as a hypothesis, not as a theorem, and says that it has not been formally explored by prior work (Section 3). It tests the hypothesis in a laboratory of Gaussian mixtures, where a trained denoiser is itself a Gaussian mixture with as many components as it has parameters, and reports that the location of the memorization transition follows the predicted crossover (Section 4).
- The criterion compares training losses on the sample alone, so the conjecture does not depend on the data distribution, the architecture, the initialization or the optimizer; the one restriction is the scaling of the sample size, recorded under `assumes`. The source's estimate of the crossover is made under a Gaussian-mixture model, and the paper says that extending the laboratory to intrinsic dimensionality and partial data replication is future work.
- The source writes the number of parameters as `M` and the number of samples as `N`; this note uses the wiki's $n$ for the sample size.
- The source studies this regime with the number of samples a polynomial in the dimension, which it argues is the correct scaling for the question (Section 2). It argues that when the number of samples is $\exp(d\log d)$, there is no meaningful distinction between memorization and generalization in sufficiently high dimensions, so the condition is recorded under `assumes` rather than left out.
