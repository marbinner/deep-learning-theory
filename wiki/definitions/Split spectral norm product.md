---
type: definition
kind: quantity
title: "Split spectral norm product"
summary: A product over the layers of the largest spectral norm of a layer's weights on the rows and columns that can be active at once; it bounds the network's Lipschitz constant.
source: "[[shi2026optimal]]"
locator: "Section 2.2, the definition of I(W, b), of the layer norm and of Eq. (3)"
review: draft
---

Let a deep ReLU network have layers $\ell = 1, \dots, L + 1$ with weight matrices $W^{(\ell)}$ and biases $b^{(\ell)}$, and let $\mathcal{I}_\ell$ be the sets of rows of layer $\ell$ that the ReLU of that layer can make active at once: a set $I$ belongs to $\mathcal{I}(W^{(\ell)}, b^{(\ell)})$ when no two rows of the layer are opposite affine forms, $(W^{(\ell)}_i, b^{(\ell)}_i) \ne -(W^{(\ell)}_j, b^{(\ell)}_j)$ for $i \ne j$ in $I$, which is exactly the condition that the coordinates in $I$ can be positive simultaneously. The **split spectral norm product** of the network is

$$\rho(f) = \prod_{\ell=1}^{L+1} \lVert W^{(\ell)} \rVert_{\mathrm{ssnp}}, \qquad \lVert W^{(\ell)} \rVert_{\mathrm{ssnp}} = \max_{I \in \mathcal{I}_\ell,\, J \in \mathcal{I}_{\ell-1}} \lVert W^{(\ell)}_{I,J} \rVert,$$

where $W^{(\ell)}_{I,J}$ is the submatrix of rows indexed by $I$ and columns indexed by $J$ — the rows and columns that can be active at the output of layer $\ell$ and of layer $\ell-1$ — and $\lVert \cdot \rVert$ is the spectral norm. Here $L$ is the wiki's depth of the network, so the product runs over the $L+1$ weight matrices from the first hidden layer to the output. The Lipschitz constant of the network is at most this product, $\lvert f(x) - f(x') \rvert \le \rho(f) \lVert x - x' \rVert$ for all inputs (Lemma 14 of the source), and in the source's example $Z_1$ the bound is attained: the represented function has Lipschitz constant $1$ and the product is $1$; the classical spectral norm product and the induced infinity-norm product can exceed it by an unbounded factor when a layer's units cannot be active together ([[shi2026optimal]], Section 2.2).

```quote
Since two coordinates with opposite affine forms cannot be positive simultaneously, $\mathcal{I}(W,b)$ contains every possible set of active coordinates of the ReLU map $u\mapsto\sigma(Wu+b)$ [...] For each layer, define $\|W^{(\ell)}\|_{\text{ssnp},\Theta}=\max_{I\in\mathcal{I}_{\ell},J\in\mathcal{I}_{\ell-1}}\|W^{(\ell)}_{I,J}\|_{\text{op}}$ for every $1\leq\ell\leq\mathcal{D}+1$, where $W^{(\ell)}_{I,J}$ is the submatrix formed by the rows indexed by $I$ and the columns indexed by $J$, and $\|\cdot\|_{\text{op}}$ denotes the spectral norm. [...] $$\rho(f_{\Theta})=\prod_{\ell=1}^{\mathcal{D}+1}\|W^{(\ell)}\|_{\text{ssnp},\Theta}.$$ [...] The SSNP defined in (3) satisfies $\text{Lip}(f_{\Theta})\leq\rho(f_{\Theta})$, as proved in Lemma 14 of Appendix C.
```

> [!notation]
> - $\rho(f)$ — the split spectral norm product of the network $f$; the source writes it with the Greek letter rho.
> - $\lVert \cdot \rVert_{\mathrm{ssnp}}$ — the split spectral norm of one layer's weight matrix, the largest spectral norm of its submatrix on the rows and columns that can be active at once; the source writes the subscript `ssnp`.
> - $J$ — a set of columns of a layer's weight matrix that can be active at once, indexed by $\mathcal{I}_{\ell-1}$; the source writes it with the capital letter J.
> - $\mathcal{I}_\ell$ — the collection of the sets of rows of layer $\ell$ that can be active at once; the source writes it with a script letter I.
> - $Z_1$ — the source's example network on $[0,1]$ with two hidden units, whose Lipschitz constant is $1$; the source writes it with the letter Z and a subscript.

## Remarks

- The product depends on the representation of the function, not on the function alone: different weight settings of the same function have different split spectral norm products, and the source stresses that the bound is computed for a specified representation ([[shi2026optimal]], Section 2.2).
- It is a tighter bound on the Lipschitz constant than the plain product of spectral norms: for the source's example $Z_1(x) = 1/2 - \varphi(x-1/2) - \varphi(1/2-x)$, whose Lipschitz constant is $1$, the spectral norm product gives $2$ and the induced infinity-norm product of Jiao et al. [2023b] gives $3$, while the split spectral norm product gives $1$ ([[shi2026optimal]], Section 2.2). The source writes the activation of its example with the Greek letter sigma; this wiki writes the activation $\varphi$.
- The bound is a worst-case bound on the Lipschitz constant, like [[Lipschitz constant]] itself; it does not say how the network behaves on average over the inputs.
- A network meets [[The weights satisfy a split spectral norm product bound]] when its split spectral norm product is at most a fixed budget; the source's constrained class collects the networks of a given depth, width bound and budget.