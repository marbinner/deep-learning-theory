---
type: result
summary: "In a linear Gaussian latent variable model with fixed encoder variance, the global minimum has complete posterior collapse exactly when the largest whitened singular value is at most the prior mean penalty."
rigor: proved
kind: theorem
provenance: published
source: "[[wang2022posterior]]"
locator: "Theorem 1"
assumes: ["[[Linear Gaussian variational autoencoder]]", "[[The evidence lower bound is weighted by beta]]"]
independent-of: [data, target, initialization, algorithm, regime]
models: []
architectures: ["[[Variational autoencoders]]"]
about: ["[[Latent variables ignored by a decoder]]"]
review: draft
---

Consider a [[Linear Gaussian variational autoencoder|linear Gaussian VAE]] with input $x$, latent $z$ and target $y$, trained under [[The evidence lower bound is weighted by beta|the beta-weighted evidence lower bound]]. The encoder variance is fixed to the prior variance and the decoder variance is fixed. Let $\zeta_1 \ge \zeta_2 \ge \cdots$ be the singular values of the whitened cross-covariance between the input and the target, and let $\eta_{\mathrm{dec}}$ be the standard deviation of the Gaussian decoder. Then the global minimum of the objective has complete posterior collapse—both the encoder and the decoder weights are zero and the latent distribution equals the prior—if and only if

$$\max_i \zeta_i - \sqrt{\beta}\,\eta_{\mathrm{dec}} \le 0.$$

The source also gives a threshold for partial collapse, in which some latent coordinates collapse with the prior while others remain active, and shows that the effect of $\beta$ is identical to that of $\eta_{\mathrm{dec}}$ because they enter the condition through the same product (Section 4.2).

```quote
There are three interesting observations of the global minimum. First of all, it depends crucially on the sign of $\zeta_{i}-{\sqrt{\beta}\eta_{\rm dec}}$ for all $i$. When the sign is negative for some $i$, the learned model becomes low-rank. Namely, some of the dimensions collapse with the prior. When the signs are all negative, we have a complete posterior collapse: both $U$ and $V$ are identically zero, so the latent variables have a distribution identical to the prior. A complete posterior collapse happens if and only if $\max_{i}\zeta_{i}-{\sqrt{\beta}\eta_{\rm dec}}\leq 0$. A partial posterior collapse happens if there exists $i$ such that $\zeta_{i}^{2}-{\sqrt{\beta}\eta_{\rm dec}}\leq 0$. These two conditions give the precise conditions of posterior collapse in this scenario. This implies that having a sufficiently small $\beta$ will always prevent posterior collapse. The second observation is that the effect of $\beta$ is identical to that of $\eta_{\rm dec}$ because $\sqrt{\beta}$ and $\eta_{\rm dec}$ always appear together, and so one alternative way to fix posterior collapses is to use a sufficiently small $\eta_{\rm dec}$.
```

> [!notation]
> - $z$ — the latent variable.
> - $\zeta_i$ — the $i$-th largest singular value of the whitened cross-covariance between input and target; the source writes it `\zeta_i`.
> - $\eta_{\mathrm{dec}}$ — the standard deviation of the Gaussian decoder; the source writes it `\eta_{\rm dec}`.

## Proof

In the source, Appendix E proves Propositions 1 and 2 first: with a fixed diagonal encoder variance the objective reduces to a regularized matrix factorization, and its minimizer has diagonal singular-value matrices with entries $\lambda_i$ and $\theta_i$ that are positive exactly when $\zeta_i$ exceeds the threshold. Substituting the fixed encoder variance equal to the prior variance into those expressions gives Theorem 1; the weights of both encoder and decoder vanish, and the latent distribution equals the prior, exactly when all threshold terms vanish ([[wang2022posterior]], Section 4.2 and Appendix E).

## Remarks

- The source reads the condition as a competition between the likelihood, which rewards fitting the input-target relation, and the regularization of the latent mean from the prior; the variance part of the KL term does not affect the threshold, and the prior variance does not enter the condition (Section 4.5).
- A sufficiently small weight prevents collapse but can make the decoder norm large; the source says this can hurt optimization and generalization (Section 4.2). With a learnable encoder variance the global minimum still has an explicit low-rank form (Corollary 1), and with a learnable decoder variance the collapse condition changes but can still occur (Section 4.4 and Appendix D).
- The theorem is about the global minimum of a linear Gaussian model, not about the trajectory of an optimizer or about nonlinear decoders; the source states that the origin's Hessian is positive semidefinite exactly when the origin is the global minimum (Theorem 3).
