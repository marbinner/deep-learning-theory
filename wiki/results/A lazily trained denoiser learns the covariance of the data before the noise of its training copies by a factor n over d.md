---
type: result
summary: In the lazy regime with n proportional to d and frozen noise copies, the kernel modes of the data covariance are learned at a time of order one and those of the copies' noises at a time of order n over d.
rigor: heuristic
provenance: published
source: "[[urfin2026first]]"
locator: "Section 2.1, Theorem 2.1 and Proposition 2.1; Eq. (5); Appendices D.3 to D.6"
assumes: ["[[Training images that are a linear image of independent sub-Gaussian entries]]", "[[Gaussian noising of a data distribution]]", "[[Finitely many frozen noise copies of each training example]]", "[[Denoiser in the lazy regime with a smooth inner-product kernel]]", "[[Gradient flow (definition)]]", "[[Zero output at initialization]]", "[[Proportional growth of the sample and the input dimension]]"]
uses: ["[[Neural tangent kernel (definition)]]"]
independent-of: []
architectures: ["[[Diffusion models]]"]
about: ["[[Why diffusion models generalize]]", "[[Generalization and memorization in diffusion models]]", "[[Early stopping]]", "[[Spectral bias]]"]
review: draft
---

Fix a set of $n$ training examples as in [[Training images that are a linear image of independent sub-Gaussian entries]], a diffusion time $\tau$, and $M \ge 2$ [[Finitely many frozen noise copies of each training example|frozen noise copies]] of each example. Train a [[Denoiser in the lazy regime with a smooth inner-product kernel|lazy denoiser]] from zero output by the gradient flow $\mathrm{d}\theta/\mathrm{d}t = -d^2 \nabla_\theta \mathcal{L}$. Let $\hat K$ be its kernel matrix on the $n M$ noised inputs. Then a mode of $\hat K$ with eigenvalue $\mu$ is learned at a training time of order $n M / (d \mu)$.

Let $n, d \to \infty$ at a fixed ratio $\omega = n/d$ and with $M$ fixed, let the distribution of the eigenvalues of the data covariance $\Sigma$ converge, and then let $\omega$ be large. For each eigenvalue $\nu_k$ of $\Sigma$, write $\nu_{k,\tau} = \mathrm{e}^{-2\tau} \nu_k + \Delta_\tau$ for the variance of the noised data in that direction. Apart from one outlier and eigenvalues whose eigenvectors do not enter the score, $\hat K$ has two groups of $d$ eigenvalues:

$$\mu_k^{\mathrm{gen}} \simeq c_1\, \omega M\, \nu_{k,\tau}, \qquad \mu_k^{\mathrm{mem}} \simeq c_2 + c_3 (M - 1) \frac{\Delta_\tau}{\nu_{k,\tau}} .$$

- The first group is of order $n M / d$. Its eigenvectors are the projections of the noised inputs on the principal directions of the data. It is learned at a time of order one.
- The second group is of order $M$. Its eigenvectors contain the part of the noises that differs between the copies of one example, together with a term in the mean of the copies. It is learned at a time of order $n/d$. With one copy of each example it does not exist.

```quote
The spectrum of $\bm{\mathrm{G}}-\mu_{0}\bm{1}_{N}\bm{1}_{N}^{\top}$ consists of two bulks of $d$ eigenvalues each:
generalization bulk: $\lambda_{\mathrm{gen}}\simeq\mu_{1}\psi_{n}m\lambda_{t}=\Theta(nm/d)$,
memorization bulk: $\lambda_{\mathrm{mem}}\simeq\mu_{I}+\mu_{B}(m-1)\Delta_{t}/\lambda_{t}=\Theta(m)$,
[...]
These two bulks are separated by a wide spectral gap: the generalization bulk scales as $\Theta(nm/d)$, while the memorization bulk remains $\Theta(m)$. Because of the filtering of Eq. (5), this gap enforces a strict separation of timescales: the generalization modes are learned first whereas the memorization ones are learned much later, on a timescale that is parametrically larger in $n$.
```

> [!notation]
> - $\hat K$ — the kernel matrix of the denoiser on the $n M$ noised training inputs.
> - $\mu$ — an eigenvalue of $\hat K$; $\mu_k^{\mathrm{gen}}$ and $\mu_k^{\mathrm{mem}}$ are those of the first and of the second group.
> - $\nu_k$ — the $k$-th eigenvalue of the data covariance $\Sigma$; $\nu_{k,\tau}$ is that of the covariance of the noised data.
> - $c_1$, $c_2$, $c_3$ — constants that depend on the profile of the kernel, on the diffusion time and on $\operatorname{tr}(\Sigma)/d$.

## Derivation

In the lazy regime the fitted score is a fixed linear function of the targets, filtered by $1 - \mathrm{e}^{-d \mu t / (n M)}$ on each mode, which gives the time at which a mode is learned (Eq. 5). The source then replaces the kernel matrix by a linear one with the same spectrum, extending a theorem for independent inputs to inputs that come in groups of copies (Theorem D.1). The copies add a block matrix that is constant within each group, and this is where the second group of eigenvalues comes from. The spectrum of the linear matrix is found with the replica method (Appendix D.5) and, for large $\omega$, by computing the eigenvectors directly (Appendix D.6).

## Remarks

- **What is learned.** The kernel is fixed, so the denoiser learns coefficients on fixed features and no features. The training set is fixed and so are its noises. The time is that of training, at one fixed diffusion time.
- The statement is about modes of the kernel and not about generated samples. That the second group stands for memorization is the source's reading. It adds that, at a sample size that is a power of the dimension, only an approximation of the empirical score can be learned (Section 2.3).
- The source calls the replica method non-rigorous (Appendix D.5), so the result is filed as heuristic although the source states a theorem.
- The ratio of the two times does not depend on the units. The times themselves do: the source multiplies the gradient by $d^2$ to have a finite limit. [[The test risk of gradient-flow kernel denoising score matching is smallest at a training time of order the input dimension]] uses other units.
- That theorem and this one differ in the noise. There the loss averages over all noises, and the source of that theorem finds a long phase in which the denoiser overfits and does not yet reproduce the training set. Here the number of noises is finite and frozen (Appendix C.3 of the source compares the two).
