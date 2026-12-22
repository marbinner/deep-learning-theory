---
type: result
summary: With a sample size between two consecutive powers of the dimension, a lazily trained denoiser learns the polynomials of degree j at a time of order d to the j minus one and the noise of its training copies at a time of order n over d.
rigor: heuristic
provenance: published
source: "[[urfin2026first]]"
locator: "Section 2.3, Theorem 2.3; Appendix D.7, Theorem D.3"
assumes: ["[[Training images that are a linear image of independent sub-Gaussian entries]]", "[[Gaussian noising of a data distribution]]", "[[Kernel diagonal in the orthogonal polynomials of the noised data]]", "[[Finitely many frozen noise copies of each training example]]", "[[Denoiser in the lazy regime with a smooth inner-product kernel]]", "[[Gradient flow (definition)]]", "[[Zero output at initialization]]", "[[Sample size strictly between two consecutive powers of the input dimension]]"]
independent-of: []
architectures: ["[[Diffusion models]]"]
shows: ["[[Simplicity-to-complexity learning order]]"]
about: ["[[Why diffusion models generalize]]", "[[Spectral bias]]"]
review: draft
---

Train a [[Denoiser in the lazy regime with a smooth inner-product kernel|lazy denoiser]] on $M \ge 2$ [[Finitely many frozen noise copies of each training example|frozen noise copies]] of each of $n$ fixed training examples, at one diffusion time, by the gradient flow $\mathrm{d}\theta/\mathrm{d}t = -d^2 \nabla_\theta \mathcal{L}$. Let $n, d \to \infty$ with $d^k \ll n \ll d^{k+1}$, where $k$ and $M$ are fixed, and let the kernel be [[Kernel diagonal in the orthogonal polynomials of the noised data|diagonal in the orthogonal polynomials of the noised data]]. Apart from two eigenvalues of high multiplicity, the kernel matrix on the $n M$ noised inputs has

- for each degree $j \in \{1, \dots, k\}$, a group of order $d^j$ eigenvalues of order $n M / d^j$, which is learned at a training time of order $d^{j-1}$;
- one more group of order $d^k$ eigenvalues of order $M$, which is absent for $M = 1$ and is learned at a training time of order $n/d$.

The last time is longer than $d^{k-1}$, so every degree that the sample can resolve is learned before the modes of the second kind.

```quote
Since a mode of eigenvalue $\lambda$ is learned on the timescale $\tau_{\lambda}\sim nm/(d\lambda)$, the generalization sub-bulks are learned degree by degree, on timescales $\tau_{p}\sim d^{p-1}$: at $m=1$ this is the classical hierarchical picture of kernel regression [31], in which low-order moments of the data are learned first and higher-order statistics later [68, 10]. Data repetition ($m>1$) preserves this hierarchy but adds the memorization bulk at $\Theta(m)$, learned on $\tau_{\mathrm{mem}}\sim n/d$.
```

## Derivation

The source expands the kernel in the orthogonal polynomials of the noised data. The terms of degree above $k$ act like a multiple of the identity plus a block matrix that is constant within the copies of one example, and those of degree below $k$ give separate groups of large eigenvalues. The eigenvectors of the last group come from polynomials of degree $k$, split into the part that the copies of one example share and the part in which they differ (Appendix D.7).

## Remarks

- **What is learned.** The features are fixed by the kernel. The training set and its noises are fixed. The time is that of training, at one fixed diffusion time.
- For kernel regression on independent inputs the order by degree is [[Kernel regression learns the modes of a dot-product kernel degree by degree]]. What is new is the last group.
- The source says that a score that reproduces the training samples needs $n$ to grow faster than every power of $d$. At a fixed $k$ memorization is partial.
