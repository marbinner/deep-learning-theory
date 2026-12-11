---
type: result
summary: The Shampoo update without accumulation is the semi-orthogonal matrix of the gradient, and that matrix is the direction of steepest descent under the largest spectral norm over the layers.
rigor: proved
kind: proposition
provenance: published
source: "[[bernstein2024old]]"
locator: "Proposition 5, Equations 15 and 16"
assumes: ["[[Steepest descent in a norm]]"]
uses: ["[[Induced operator norm]]", "[[Steepest descent separates its step size from its direction]]"]
about: ["[[Steepest descent under a norm]]"]
independent-of: [data, target, architecture, initialization, objective, regime]
review: draft
---

Let $W^{(1)}, \dots, W^{(L)}$ be the weight matrices of the layers of a network, and let $G_l = \nabla_{W^{(l)}} \mathcal{L}$ be the gradient of the training objective with respect to the $l$-th, with reduced singular value decomposition $G_l = U_l \Lambda_l V_l^\top$ and $\Lambda_l$ diagonal. Take the norm of the parameter list to be the largest [[induced operator norm|spectral norm]] of a layer, $\max_l \lVert W^{(l)} \rVert_{\ell_2 \to \ell_2}$. Under [[steepest descent in a norm]] with that norm, the update of layer $l$ is

$$\Delta W^{(l)} = -\eta \, U_l V_l^\top , \qquad \eta = \frac{1}{\kappa} \sum_{k=1}^{L} \operatorname{tr} \Lambda_k ,$$

where $\kappa$ is the sharpness: each layer moves along the semi-orthogonal matrix that is the product of the two orthogonal factors of the singular value decomposition of its gradient, with one step size for the whole network.

Without accumulation, the Shampoo update is the same matrix. With the two preconditioners $G_l G_l^\top$ and $G_l^\top G_l$ it takes the step

$$-\eta \, (G_l G_l^\top)^{-1/4} \, G_l \, (G_l^\top G_l)^{-1/4} = -\eta \, U_l V_l^\top ,$$

so a Shampoo step with the accumulators of its two preconditioners switched off is a steepest descent step under the spectral norm. The source proves that $U_l V_l^\top$ is the semi-orthogonal matrix closest to $G_l$ in Frobenius norm (Proposition 4), which is the same matrix.

```quote
So, Shampoo without accumulation projects the gradient matrix to the closest semi-orthogonal matrix in Frobenius norm. The proof is in Appendix B. Why might this be a good idea, you ask? Well, for one thing, it’s steepest descent—this time under the maximum spectral norm $\|{\cdot}\|_{\ell_{2}\to\ell_{2}}$ (Definition 1) over all the matrices in the network:

#### Proposition 5 (Shampoo as steepest descent under the spectral norm) .

For any list of gradient matrices ${\bm{G}}_{1},...,{\bm{G}}_{L}$ and any sharpness $\lambda>0$, consider the problem:

$$\argmin_{\Delta{\bm{W}}_{1},...,\Delta{\bm{W}}_{L}}\left[\sum_{l=1}^{L}\langle{\bm{G}}_{l},\Delta{\bm{W}}_{l}\rangle+\frac{\lambda}{2}\,\max_{l=1}^{L}\|{\Delta{\bm{W}}_{l}}\|_{\ell_{2}\to\ell_{2}}^{2}\right],$$

(18)

where $\langle\cdot,\cdot\rangle$ denotes the Frobenius inner product and $\Delta{\bm{W}}_{l}$ has the same shape as ${\bm{G}}_{l}$. Suppose that ${\bm{G}}_{l}$ has reduced SVD given by ${\bm{G}}_{l}={\bm{U}}_{l}{\bm{\Sigma}}_{l}{\bm{V}}_{l}^{\top}$ for each $l=1,...,L$. Then Equation 18 is solved with a step size $\eta=\frac{1}{\lambda}\sum_{l=1}^{L}\operatorname{tr}{\bm{\Sigma}}_{l}$ and an update:

$$\Delta{\bm{W}}_{l}=-\eta\cdot{\bm{U}}_{l}{\bm{V}}_{l}^{\top}\quad\text{ for each }l=1,...,L.$$
```

> [!notation]
> - $G_l$ — the gradient of the training objective with respect to the weight matrix of layer $l$.
> - $U_l$, $\Lambda_l$, $V_l$ — the factors of the reduced singular value decomposition of the gradient of layer $l$, with $\Lambda_l$ diagonal.

## Proof

In the source, Proposition 5, proved in Appendix B by the same separation as [[Steepest descent separates its step size from its direction]]: one unit matrix of largest inner product with the gradient under the spectral norm is $U_l V_l^\top$, and the dual norm of the spectral norm is the nuclear norm, the sum of the singular values, which is $\operatorname{tr} \Lambda_l$. Equations 15 and 16 of the source substitute the singular value decomposition into the Shampoo update and give the same matrix.

## Remarks

- The source writes the gradient matrices as `\bm{G}_l`, the singular value factors as `\bm{U}_l`, `\bm{\Sigma}_l` and `\bm{V}_l`, and the sharpness as `\lambda`; this note writes $\Lambda_l$ for the diagonal factor, because $\Sigma$ is the covariance of the inputs in this wiki, and $\kappa$ for the sharpness.
- The source's Proposition 4 states that $U_l V_l^\top$ is the semi-orthogonal matrix closest to $G_l$ in Frobenius norm, and that it is unique when $G_l$ has full rank. The paper notes that the use of one norm over the whole list of layers, rather than one norm per layer, is what its Proposition 5 adds to the earlier work on spectral descent.
- The result is about one step, given the gradient. It is not a convergence result, and the paper proves none.
- The accumulators are what make Shampoo different from this update: the source disables the accumulation, setting each accumulator to the product of the gradient with itself, to reach the identity, and notes separately that practitioners replace the sums in its Equations 12 and 13 with exponential moving averages.
