---
type: result
summary: At the only critical initialization of a linear network, orthogonal weight matrices give an input-output Jacobian that is itself orthogonal, while Gaussian weights give one whose largest singular value grows with depth.
rigor: proved
kind: proposition
provenance: published
source: "[[pennington2017resurrecting]]"
locator: "Section 2.4"
assumes: ["[[Deep linear network (definition)]]", "[[Critical initialization with unit mean squared Jacobian factor]]"]
independent-of: [data, target, objective, algorithm, regime]
uses: ["[[Input-output Jacobian]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Vanishing and exploding gradients]]"]
review: draft
---

Let a [[deep linear network (definition)|deep linear network]] have $L$ layers whose weight matrices are drawn independently, each either orthogonal or with i.i.d. Gaussian entries of variance $1/m$ per entry ($m$ the width), with no bias and no activation. At the only critical initialization of the linear network, $\chi = 1$, which here forces the source's weight scale $\sigma_w$ to be $1$ — so the Gaussian entries have variance $1/m$ — and the bias variance to be $0$:

- If every weight matrix is orthogonal, the [[Input-output Jacobian|input-output Jacobian]] $J = W^{(L)} \cdots W^{(1)}$ is itself orthogonal: every one of its singular values is $1$, at every depth.
- If every weight matrix has i.i.d. Gaussian entries of variance $1/m$, the largest singular value of $J$ satisfies $s_{\max}^2 = L^{-L}(L+1)^{L+1}$, which grows like $\mathrm{e} L$ as $L \to \infty$, and the variance of the eigenvalue distribution of $JJ^\top$ is $L$. The Jacobian is then ill-conditioned at every depth beyond the first, and the conditioning worsens linearly with the depth.

```quote
Since criticality ($\chi=1$ in eqn. (5)) implies $\sigma_{w}^{2}=1$ and eqn. (4) reduces to $q^{*}=\sigma_{w}^{2}q^{*}+\sigma_{b}^{2}$, the only critical point is $(\sigma_{w},\sigma_{b})=(1,0)$. The case of orthogonal weights is simple: $\mathbf{J}$ is also orthogonal, and all its singular values are $1$, thereby achieving perfect dynamic isometry. [...] Note that $\phi=\pi/(L+1)$ corresponds to the minimum singular value $s_{\text{min}}=0$, while $\phi=0$ corresponds to the maximum eigenvalue, $\lambda_{\text{max}}=s_{\text{max}}^{2}=L^{-L}(L+1)^{L+1}$, which, for large $L$ scales as $\lambda_{\text{max}}\sim eL$. [...] Thus for linear Gaussian networks, both $s_{\text{max}}$ and $\sigma^{2}_{JJ^{T}}$ grow linearly with depth, signaling poor conditioning and the breakdown of dynamical isometry.
```

> [!notation]
> - $s_{\max}$ — the largest singular value of the [[Input-output Jacobian|input-output Jacobian]] $J$.
> - $s_{\min}$ — the smallest singular value of the [[Input-output Jacobian|input-output Jacobian]] $J$.
> - $\chi$ — the mean of the squared singular values of one layer's Jacobian factor in a random deep network at large width; the mean squared singular value of the whole input-output Jacobian is $\chi^L$.

## Proof

In the source, Section 2.4. A product of orthogonal matrices is orthogonal, so the Jacobian of the linear network, which is the product of its weight matrices, is orthogonal and all its singular values are one. For Gaussian weights the squared singular values of $J$ are the eigenvalues of the product Wishart matrix $JJ^\top$, whose spectral density the source computes in closed form (their Eq. (13)); the extreme eigenvalues follow from it, and the variance of the eigenvalue distribution from the moments of the same density.

## Remarks

- The source writes the linear network with square weight matrices whose entries have variance $\sigma_w^2$ divided by the width, and takes the critical point to be $\sigma_w = 1$, $\sigma_b = 0$; this note states the same initialization in its own words, with the width $m$ and the entry variance $1/m$, since the wiki has no symbol for the source's $\sigma_w$. The source's `e` for the base of the natural logarithm is written $\mathrm{e}$ here, as the [[Notation]] requires.
- The statement is about the conditioning of the Jacobian at initialization, not about training: it says that a Gaussian initialization starts with a Jacobian whose directions stretch and shrink by factors that grow with the depth, and an orthogonal one does not. Whether training is fast or slow is what the source measures on nonlinear networks ([[On CIFAR-10 the most isometric of three critically initialized networks learns orders of magnitude faster]]), and what [[saxe2013exact]] measure on linear ones ([[A random orthogonal initialization gives learning times that do not grow with depth]]).
- The Gaussian half is a statement about the worst direction of the Jacobian. The mean squared singular value is one in both cases at this initialization, so neither initialization has vanishing or exploding gradients on average; the difference is in the spread of the singular values around that mean.
- The source proves the Gaussian half by a closed-form density for the spectrum of a product Wishart matrix; the statement here keeps only its two extreme consequences, which are Eqs. (13) and the two sentences after it.
