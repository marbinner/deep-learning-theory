---
type: result
summary: "In a Gaussian graphical model with a shared latent variable and full-rank conditional covariance, masked regression predicts each coordinate as the two-stage latent regression map plus an error governed by off-diagonal covariance."
rigor: proved
kind: proposition
provenance: published
source: "[[zhang2021inductive]]"
locator: "Proposition 1, Section 4.1"
assumes: ["[[Gaussian graphical model with a shared latent variable]]", "[[Masked regression]]"]
independent-of: [target, architecture, initialization, algorithm, regime]
shows: []
uses: []
review: draft
---

Under the [[Gaussian graphical model with a shared latent variable]] and [[Masked regression]], let coordinate $a$ be regressed on the other coordinates $u_{-a}$. Let $G_a$ be the linear map resulting from the two-stage regression $u_{-a}\to z\to u_a$, and let $\Sigma_{\setminus a,a}$ be the covariance vector obtained by deleting row $a$ and taking column $a$ of the conditional covariance $\Sigma$ of the observed coordinates given $z$. Then the masked regression representation of coordinate $a$ satisfies

$$\hat u_a^{\mathrm{mask}}=G_a u_{-a}+O\bigl(\lVert\Sigma_{\setminus a,a}\rVert_2\bigr).$$

```quote
Assuming that $\Sigma_{{\mathbf{X}}{\mathbf{X}}}$ is full rank, $${\mathbf{x}}_{\text{mask},i}=\beta_{\text{2SLS},i}{\mathbf{X}}_{\setminus i}+O(\left\|{\Sigma_{{\mathbf{X}}{\mathbf{X}},\setminus i,i}}\right\|_{2}),$$ In other words, masked regression implicitly recovers the subspace that we would get if we first explicitly recovered the latent variables ($\beta_{\text{2SLS},i}$) with an error term that scales with the off-diagonal terms in $\Sigma_{XX}$.
```

> [!notation]
> - $G_a$ — the linear map of the two-stage regression from $u_{-a}$ to the latent variable $z$ and then to $u_a$; the source writes it `\beta_{\text{2SLS},i}`.

## Proof

Proved in Appendix C of [[zhang2021inductive]]. The source expresses the two-stage coefficient through the covariance of the observed coordinates and shows that the masked regression coefficient differs from it by the vector $\Sigma_{\setminus a,a}$ multiplied by the inverse covariance of $u_{-a}$.

## Remarks

- The error term is governed by the off-diagonal covariance among observed coordinates rather than by their diagonal noise terms; the source contrasts this with PCA, whose error bound also involves the diagonal covariance.
- The result is a deterministic linear-algebra identity for a linear regression computed from the population Gaussian covariance; it does not state what a finite sample or a nonlinear masked predictor does, and Proposition 1 assumes that the conditional covariance $\Sigma$ is full rank.
