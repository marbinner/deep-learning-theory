---
type: definition
kind: procedure
axis: algorithm
aliases: [Spectral descent with reshaped singular values, Freon, Kaon]
summary: An update of a weight matrix that keeps the singular vectors of the gradient and replaces its singular values by the values of a chosen map.
source: "[[shumaylov2026muon]]"
locator: "Section 2.1; Sections 2.2 to 2.4 for the members"
review: draft
---

Let $W_t$ be a weight matrix, $G_t$ the gradient of the loss with respect to it, and $G_t = U_t \operatorname{diag}(s_t) V_t^\top$ its reduced singular value decomposition, with the singular values in the vector $s_t$. **Preconditioned spectral descent** keeps the singular vectors and replaces the singular values by $h_t(s_t)$:

$$D_t = U_t \operatorname{diag}\bigl(h_t(s_t)\bigr) V_t^\top , \qquad W_{t+1} = W_t - \eta_t \, \langle G_t, D_t \rangle \, D_t ,$$

where $h_t$ maps vectors of positive numbers to vectors of positive numbers and $\langle \cdot, \cdot \rangle$ is the sum of the products of the entries.

The members that the source compares differ only in the map $h_t$:

- **Gradient descent** keeps the singular values, up to one common factor.
- **[[Muon]]** sets them all to one.
- **Freon** with exponent $c$ steps along $(G G^\top)^{-c} G$, up to a common factor, so each singular value is raised to the power $1 - 2c$. At $c = 0$ this is gradient descent and at $c = 1/2$ it is Muon. Above $1/2$ the order is inverted: the smallest singular value becomes the largest.
- **Kaon** replaces them by numbers that look random. It applies the map $u \mapsto 4.1 \, u (1 - u^2)^2$ five times to each singular value of the normalized matrix.
- **TruncatedSGD** sets a chosen share of them to zero, the largest ones, and keeps the rest. The source tries shares from 0.1% to 10%.

> [!notation]
> - $G_t$ — the gradient of the loss with respect to the weight matrix at step $t$.
> - $U_t$, $V_t$ — the matrices of left and right singular vectors of $G_t$.
> - $s_t$ — the vector of the singular values of $G_t$.
> - $h_t$ — the map that gives the singular values of the step from those of the gradient.
> - $D_t$ — the direction of the step at step $t$.
> - $c$ — the exponent of Freon.
> - $u$ — an argument of the map that Kaon iterates.

```quote
We define Preconditioned Spectral Descent updates as updates of the form $X_{k+1}=X_{k}-\alpha_{k}\langle G_{k},D_{k}\rangle D_{k}$ with $D_{k}=U_{k}\operatorname{diag}(p_{k}(\sigma_{k}))V_{k}^{\top}$ for some sequence of vector valued mappings $p_{k}:\mathbb{R}_{>0}^{r}\to\mathbb{R}_{>0}^{r}$. [...] The two simplest members of this family are gradient descent (GD) and Muon (spectral descent). GD sets $p_{k}(S)=S/\|S\|_{2}$, while Muon sets $p_{k}(S)={1}$, practically achieved using Newton–Schulz iterations (Algorithm 1).
```

## Remarks

- The source writes the matrix as `X_k`, the singular values as `\sigma_k` and the map as `p_k`. TruncatedSGD produces zeros, so it is a member only in the limit.
- In its training runs the source applies the maps with momentum: 0.95 for Muon, Kaon and Freon, and 0.9 for SGD and TruncatedSGD (Appendix B).
- For $0 \le c \le 1/2$ Freon is [[Steepest descent in a norm|steepest descent]] in a Schatten norm, the norm of the vector of singular values with some exponent of at least one. For $c > 1/2$ it is steepest descent in no unitarily invariant norm: [[Steepest descent in a unitarily invariant norm keeps the order of the gradient's singular values]].
- Kaon needs only matrix products, as many as Muon. Its numbers are fixed by the input and only look random. For the theorem about random singular values the source draws them at random instead.
