---
type: conjecture
summary: "A two-layer fully connected linear network from a vanishing initialization is conjectured to learn one rank at a time, in the order of the eigenvectors of the whitened input-output covariance, with explicit loss levels and jump times."
status: open
provenance: published
source: "[[kunin2025alternating]]"
locator: "Section 4, Conjecture 4.1, and Appendix D"
assumes: ["[[General Gaussian input covariance]]", "[[Deep linear network (definition)]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Initialization at a vanishing scale]]"]
independent-of: [regime]
models: ["[[Deep linear network]]"]
about: ["[[Learning order from the data distribution]]"]
review: draft
---

Consider a two-layer fully connected linear network with Gaussian inputs of covariance $\Sigma$ and labels $y = Mx$, as in [[General Gaussian input covariance]], trained by [[Gradient flow (definition)|gradient flow]] on the [[Squared loss|squared loss]] in the limit of vanishing initialization scale $\alpha \to 0$, with learning rate $\eta = -\log(\alpha)$. Then, in the source's conjecture, the network learns one rank at a time: for $0 \le k \le \min(d, m, c)$, the predictor after the $k$-th transition is

$$f^{(k)}(x) = \sum_{i \le k} \mathbf{P}_{u_i} \Sigma_{\mathrm{yx}} \Sigma^{-1} x, \qquad \mathcal{L}^{(k)} = \frac12 \sum_{i > k} \mu_i, \qquad \tau^{(k)} = \sum_{i \le k} \Delta\tau^{(i)},$$

where $(u_i, \mu_i)$ are the eigenvectors and eigenvalues of $\Sigma_{\mathrm{yx}} \Sigma^{-1} \Sigma_{\mathrm{yx}}^\top$, $s_i^{(k)}$ is the $i$-th singular value of $\mathbf{P}_{U_k}^\perp \Sigma_{\mathrm{yx}}$, and

$$\Delta\tau^{(i)} = \frac{1 - \sum_{j=0}^{i-2} s_{i-j}^{(j)} \Delta\tau^{(j+1)}}{s_1^{(i-1)}}, \qquad \Delta\tau^{(0)} = 0.$$

When $\Sigma$ commutes with $\Sigma_{\mathrm{yx}}^\top \Sigma_{\mathrm{yx}}$, this recovers the sequence proposed earlier by Gidel et al.; the source reports that Figure 4 supports the conjecture empirically.

```quote
#### Conjecture 4.1 .

In the initialization limit $\alpha\to 0$, a two-layer fully connected linear network trained by gradient flow, with $\eta=-\log(\alpha)$, learns one rank at a time leading to the sequence

$$\textstyle f^{(k)}(x)=\sum_{i\leq k}\mathbf{P}_{u_{i}}\Sigma_{\mathrm{yx}}\Sigma_{xx}^{-1}x,\qquad\ell^{(k)}=\frac{1}{2}\sum_{i>k}\mu_{i},\qquad\tau^{(k)}=\sum_{i\leq k}\Delta\tau^{(i)},$$

(6)

where $0\leq k\leq\min(d,H,c)$, $(u_{i},\mu_{i})$ are the eigenvectors and eigenvalues of $\Sigma_{\mathrm{yx}}\Sigma_{xx}^{-1}\Sigma_{\mathrm{yx}}^{\intercal}$, $\sigma_{i}^{(k)}$ is the $i^{\mathrm{th}}$ singular value of $\mathbf{P}^{\perp}_{U_{k}}\Sigma_{\mathrm{yx}}$, and $\Delta\tau^{(i)}=\left(1-\sum_{j=0}^{i-2}\sigma_{i-j}^{(j)}\Delta\tau^{(j+1)}\right)/\sigma_{1}^{(i-1)}$ with $\Delta\tau^{(0)}=0$.

When $\Sigma_{xx}$ commutes with $\Sigma_{\mathrm{yx}}^{\intercal}\Sigma_{\mathrm{yx}}$, Conjecture 4.1 recovers the sequence originally proposed by Gidel et al. [19].
Figure 4 empirically supports this conjecture.
See Appendix D for details.
```

> [!notation]
> - $\alpha$ — the scale of the initialization; it goes to zero in the limit of the conjecture.
> - $\Sigma_{\mathrm{yx}}$ — the input-output cross-covariance $M\Sigma$; the source writes it `\Sigma_{yx}`.
> - $u_i$ — the $i$-th eigenvector of $\Sigma_{\mathrm{yx}} \Sigma^{-1} \Sigma_{\mathrm{yx}}^\top$.
> - $\mu_i$ — the $i$-th eigenvalue of $\Sigma_{\mathrm{yx}} \Sigma^{-1} \Sigma_{\mathrm{yx}}^\top$.
> - $U_k$ — the matrix whose columns are the top $k$ eigenvectors of $\Sigma_{\mathrm{yx}} \Sigma^{-1} \Sigma_{\mathrm{yx}}^\top$.
> - $\mathbf{P}$ — the orthogonal projector notation: $\mathbf{P}_{u_i}$ projects onto the span of $u_i$, and $\mathbf{P}_{U_k}^\perp$ projects onto the complement of the span of $U_k$.
> - $s_i^{(k)}$ — the $i$-th singular value of $\mathbf{P}_{U_k}^\perp \Sigma_{\mathrm{yx}}$; the source writes singular values as `\sigma`.
> - $\tau$ — the time of a rank transition in the source's rescaled units: $\tau^{(k)}$ is the time of the $k$-th jump.
> - $\Delta$ — the increment of a transition time: $\Delta\tau^{(i)}$ is the duration of the $i$-th transition.

## Remarks

- The conjecture is open. The source derives it from the Alternating Gradient Flows approximation to two-layer linear networks and proves it only in the commuting case, where the singular vectors of $\Sigma_{\mathrm{yx}}$ simultaneously diagonalize the relevant matrices; for non-commuting covariances the source says that it remains open (Appendix D).
- The source's evidence in the non-commuting case is empirical: Figure 4 compares the singular-value trajectories of gradient descent with the conjecture's dashed predictions for a power-law covariance $\Sigma$ and a random linear map $M$, in both the commuting and non-commuting cases.
- The sequence has one rank per jump and the loss after $k$ jumps is the tail of the eigenvalues $\mu_i$ above $k$; the order of learning is therefore fixed by the eigen-decomposition of $\Sigma_{\mathrm{yx}}\Sigma^{-1}\Sigma_{\mathrm{yx}}^\top$, not directly by the singular values of $\Sigma_{\mathrm{yx}}$ or of $\Sigma$ alone.
- The source writes the hidden width in Conjecture 4.1 as `H`, with $0 \le k \le \min(d, H, c)$; this note writes the width $m$, because $H$ is the Hessian in this wiki's notation.
- In the more general setting, [[martin2026silent]] observes in Section 6 that for a general input covariance the dynamics depends on both the covariance and the cross-moment matrix, so that a single fixed matrix may not fix the learning order in advance.
