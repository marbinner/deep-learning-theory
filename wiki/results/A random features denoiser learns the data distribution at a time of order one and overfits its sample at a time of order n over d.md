---
type: result
summary: With n, d and the number of features proportional, the feature matrix of a random features denoiser has d large eigenvalues that hardly depend on the sample and n small ones, learned later by a factor of order n over d.
rigor: heuristic
provenance: published
source: "[[bonnaire2025why]]"
locator: "Section 3, Theorems 3.1 and 3.2; Appendix C, Propositions C.1 and C.2"
assumes: ["[[Data with sub-Gaussian entries and a covariance of bounded norm]]", "[[Gaussian noising of a data distribution]]", "[[Denoising score matching]]", "[[Random features denoiser at one noise level]]", "[[Gaussian first-layer weights]]", "[[Zero initialization]]", "[[Gradient flow (definition)]]", "[[Proportional asymptotics]]"]
models: ["[[Random features model]]"]
architectures: ["[[Diffusion models]]"]
about: ["[[Why diffusion models generalize]]", "[[Generalization and memorization in diffusion models]]", "[[Early stopping]]", "[[Spectral bias]]"]
review: draft
---

Fix a training set of $n$ examples and a diffusion time $\tau$. Train the readout $A$ of a [[Random features denoiser at one noise level|random features denoiser]] with $m$ features from zero, by the gradient flow $\mathrm{d}A/\mathrm{d}t = -d^2 \nabla_A \mathcal{L}$ on the denoising loss per dimension, averaged over the noise. Let $\hat U \in \mathbb{R}^{m \times m}$ be the second moment of the $m$ features $\varphi(w_j^\top x / \sqrt{d})$ over the noised training inputs. Then a mode of $\hat U$ with eigenvalue $\zeta$ is learned at a training time of order $m / (d\, \Delta_\tau\, \zeta)$.

Let $n, d, m \to \infty$ at fixed ratios. Let the distribution of the eigenvalues of $\Sigma$ converge, with $\Sigma$ positive definite. Then let both $n/d$ and $m/d$ be large with $m > n$. The eigenvalues of $\hat U$ are of three kinds.

- **Learned first.** A group of $d$ eigenvalues of order $m/d$. To leading order they are distributed as they are for infinitely many examples. They are learned at a time of order $1/\Delta_\tau$, whatever $n$ is. The training and the test loss fall together.
- **Learned later.** A group of $n$ eigenvalues between $\alpha_\tau + \beta_\tau \bigl(1 - \sqrt{m/n}\bigr)^2$ and $\alpha_\tau + \beta_\tau \bigl(1 + \sqrt{m/n}\bigr)^2$. For $m$ much larger than $n$ they are of order $m/n$ and are learned at a time of order $(n/d)/\Delta_\tau$. The training loss goes on falling and the test loss rises.
- **Without effect.** The other $m - n - d$ eigenvalues are equal to $\alpha_\tau$. Their eigenvectors change neither loss.

> [!notation]
> - $\tau$ — the diffusion time, which fixes the noise level. It is not the training time $t$.
> - $\Delta_\tau$ — the variance of the noise in a noised input at diffusion time $\tau$.
> - $\hat U$ — the second moment matrix of the $m$ features over the noised training inputs, averaged over the noise.
> - $\zeta$ — an eigenvalue of $\hat U$.
> - $\alpha_\tau$ — a constant that depends on the activation, on the diffusion time and on $\operatorname{tr}(\Sigma)/d$.
> - $\beta_\tau$ — a second constant that depends on the same three things.

```quote
Theorem 3.2 therefore demonstrates the emergence of the two training timescales $\tau_{\mathrm{mem}}$ and $\tau_{\mathrm{gen}}$ in the overparametrized regime of the RFNN model.
[...]
The timescale $\tau_{\mathrm{gen}}$ on which the first relaxation takes place is associated to the formation of the generalization regime. It is related to the bulk $\rho_{2}$ and is or order $1/\Delta_{t}$. This regime only depends on the population covariance $\bm{\Sigma}$ of the data and is independent of the specific realization of the dataset.
[...]
In the overparameterized regime $p\gg n$, $\tau_{\mathrm{mem}}$ becomes large and of order $\psi_{n}/\Delta_{t}$, thus implying a scaling of $\tau_{\mathrm{mem}}$ with $n$. On this timescale, the training loss decreases while the test loss increases
```

```figure
id: random-features-denoiser-two-times
title: The learning time and the overfitting time of a random features denoiser against the examples per dimension *n*/*d*
about: The learning time does not depend on n/d, and the overfitting time grows almost in proportion to it while n is far below m. Each curve is the training time m / (2 d Δ ζ) at which the distance of the slowest mode of one group of eigenvalues to its final value has fallen by a factor e, with Δ = 1 − exp(−2τ). For the overfitting time, ζ is the lower edge of the second group in Theorem 3.2 of the source. For the learning time, ζ is the lower edge of the first group for isotropic data, from the source's Lemma C.3, and does not depend on n/d. The constants are computed by numerical integration from the source's definitions for the activation tanh and standard Gaussian data. Time is the number of steps times the learning rate divided by d². The curves are limits for large n/d and m/d and not a simulation. At n/d = 8 and m/d = 64 the first group is wider than in the limit (Figure 4 of the source), so its slowest mode takes longer than the line says. The overfitting curve ends at n = m.
x: examples per dimension *n*/*d* | 10 .. 1000 | log
y: training time *t* | 1 .. 20000000 | log
control: p | features per dimension *m*/*d* | 64, 256, 1024, 4096 | 1024
control: s | diffusion time *τ* | 0.01, 0.03, 0.1 | 0.1
let: a = if(s < 0.02, 0.001874, if(s < 0.05, 0.005202, 0.013574))
let: b = if(s < 0.02, 0.025542, if(s < 0.05, 0.022213, 0.013841))
let: v = 1 - exp(-2 * s)
let: q = 0.366879 * (sqrt(p) - 1)^2 + 0.027415
series: the sample is overfitted | if(x < p, p / (2 * v * (a + b * (1 - sqrt(p / x))^2)), nan)
series: the data distribution is learned | p / (2 * v * q)
```

## Derivation

The model is linear in $A$, so the gradient flow is solved exactly, and each mode of $\hat U$ relaxes at a rate proportional to its eigenvalue (Proposition C.1). To find the spectrum, the source replaces the features by Gaussian variables with the same first two moments. It then computes the density of the eigenvalues with the replica method, for any limiting spectrum of $\Sigma$ (Theorem 3.1). For large $n/d$ and $m/d$ the equations separate into the groups above (Theorem 3.2, stated as informal). For times that are long against one and short against $n/d$, the test loss exceeds the training loss by at most a term of order $\sqrt{d/n}$ (Proposition C.2, stated as informal). Gradient descent at $d = 100$ agrees with the two times (Section 3, Figure 5).

## Remarks

- **What is learned.** Only the readout is trained, so the denoiser learns coefficients on fixed random features and no features. The training set is fixed, and the noise is averaged out. The solution covers all training times, at one fixed diffusion time. One step of gradient descent at learning rate $\eta$ is a time of $\eta/d^2$, so the ratio $n/d$ of the two times does not depend on the units.
- The result is filed as heuristic although the source calls its statements theorems. The source says that the replica method is not mathematically rigorous. It adds that the outcome also follows from a rigorous method in an earlier paper, and it shows this for isotropic Gaussian data. It outlines the replacement of the features by Gaussian variables and leaves a rigorous version to later work (Appendix C.3 and C.4).
- The statement is about losses and not about generated samples. The source calls the second time the memorization time. What is calculated is the time at which the test loss leaves the training loss.
- The learned score comes closest to the true one between the two times. In simulations with Gaussian data the smallest squared distance falls roughly as $(n/d)^{-0.59}$, an exponent that the source fits and does not derive (Appendix D, Figure 13). With [[Adam]] the overfitting time is still proportional to $n$ (Appendix D, Figure 15).
- If $n > m$, the last group is absent and the second one has $m - d$ eigenvalues. Some overfitting remains at the end of training, and the source cites an earlier paper for the fact that the model can then no longer store the training set (Section 3).
- [[A lazily trained denoiser learns the covariance of the data before the noise of its training copies by a factor n over d]] has the same factor between its two times and another cause. There the later modes carry noises that are frozen before training. Here the noise is averaged, and the later modes come from the finite number of clean examples.
