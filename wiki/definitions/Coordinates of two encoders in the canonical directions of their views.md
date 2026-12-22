---
type: definition
kind: object
aliases: [Gram matrix of two encoders in canonical coordinates]
summary: Two encoders written as one matrix with a column for each canonical direction, in which the cross-view correlation is a diagonal matrix.
source: "[[arbel2026peira]]"
locator: "Proposition A.1 and Appendix B.1, Equation (24)"
uses: ["[[Nonlinear canonical correlations of two views]]", "[[Ridge-regularized symmetric prediction loss]]"]
review: draft
---

Consider pairs $(\chi, \omega)$ of a square-integrable function of the first view and one of the second, with the inner product of $(\chi,\omega)$ and $(\chi',\omega')$ equal to $\mathbb{E}[\chi \chi'] + \mathbb{E}[\omega \omega']$. The map

$$(\chi, \omega) \mapsto \bigl( \mathbb{E}[\omega(x_2) \mid x_1], \; \mathbb{E}[\chi(x_1) \mid x_2] \bigr)$$

is symmetric. For [[Two views with an integrable density ratio|views with an integrable density ratio]] it has an orthonormal basis of eigenvectors. They are the pairs $(u_i, v_i)/\sqrt2$ with eigenvalue $c_i$, the pairs $(u_i, -v_i)/\sqrt2$ with eigenvalue $-c_i$, where $u_i$, $v_i$ and $c_i$ are the [[Nonlinear canonical correlations of two views|canonical directions and correlations]], and pairs with eigenvalue $0$.

Expand two encoders $(U, V)$ in this basis. Let $\Phi$ be the matrix with $m$ rows whose column $j$ is the vector in $\mathbb{R}^m$ that multiplies the $j$-th basis pair, and let $\Delta$ be the diagonal matrix of the eigenvalues. Then the two second moments of the [[Ridge-regularized symmetric prediction loss]] are

$$C_{\mathrm{in}} = \Phi \Phi^\top, \qquad C_{\mathrm{cross}} = \Phi \Delta \Phi^\top .$$

The **Gram matrix** of the encoders in these coordinates is $G = \Phi^\top \Phi$, with a row and a column for each direction.

```quote
Denote by $\mathbf{w}=(\mathbf{w}_{i})_{i\in I}$ the components of an element $W\in\mathcal{W}$ in the eigenbasis $(\zeta_{i})_{i\in I}$ of the operator $A$ defined in Equation 18. Each component $\mathbf{w}_{i}$ is a vector in $\mathbb{R}^{k}$ so that $\mathbf{w}$ can be viewed as an element of $\mathbb{W}$. [...] where $S$ is a bounded compact operator on $\ell^{2}(I)$ that is diagonal in its canonical basis and whose diagonal elements contain the eigenvalues of $A$.
```

> [!notation]
> - $\Phi$ — the two encoders as one matrix with $m$ rows: column $j$ holds the coefficients of the $j$-th canonical pair.
> - $\Delta$ — the diagonal matrix with an entry for each canonical pair: $c_i$, $-c_i$ or $0$.
> - $G$ — the Gram matrix $\Phi^\top\Phi$ of the encoders in canonical coordinates.

## Remarks

- The number of columns is usually infinite. The rows are square-summable, because the encoders are square-integrable. $G$ has rank at most $m$.
- A positive entry of $\Delta$ belongs to a direction along which the embeddings of the two views agree, a negative one to a direction along which they are opposite. The two are equally useful as representations of either view.
- $C_{\mathrm{in}}$ is a sum over directions for each pair of embedding coordinates. $G$ is a sum over embedding coordinates for each pair of directions, and it fixes the encoders up to an orthogonal change of the embedding coordinates. It fixes in the same way all inner products between embeddings of inputs.
- The source writes the matrix `w`, the eigenvalues `S` and the Gram matrix `M`.
