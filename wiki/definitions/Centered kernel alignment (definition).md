---
type: definition
kind: quantity
summary: A normalized inner product between the representational similarity matrices of two layers, invariant to orthogonal transformation and isotropic scaling of either.
uses: ["[[Representational similarity matrix]]"]
source: "[[kornblith2019similarity]]"
locator: "Section 3, Equation 4"
review: draft
---

Let $G$ and $G'$ be the [[representational similarity matrix|representational similarity matrices]] of two layers on the same $n$ examples, and let $C = I_n - \frac{1}{n}\mathbf{1}\mathbf{1}^\top$ be the centering matrix. The **centered kernel alignment** of the two layers is

$$\operatorname{CKA}(G, G') = \frac{\operatorname{HSIC}(G, G')}{\sqrt{\operatorname{HSIC}(G, G) \, \operatorname{HSIC}(G', G')}}, \qquad \operatorname{HSIC}(G, G') = \frac{1}{(n-1)^2} \operatorname{tr}(G C G' C).$$

For activations whose columns are centered, and with the linear kernel, this is

$$\operatorname{CKA}(\Psi, \Psi') = \frac{\lVert \Psi'^\top \Psi \rVert_{\mathrm{F}}^2}{\lVert \Psi^\top \Psi \rVert_{\mathrm{F}} \, \lVert \Psi'^\top \Psi' \rVert_{\mathrm{F}}} ,$$

which is the RV coefficient of the two activation matrices. The value lies in $[0, 1]$, and is $1$ when the two similarity matrices are equal up to a positive multiple.

```quote
HSIC is not invariant to isotropic scaling, but it can be made invariant through normalization. This normalized index is known as centered kernel alignment (Cortes et al., 2012; Cristianini et al., 2002): [...] For a linear kernel, CKA is equivalent to the RV coefficient (Robert & Escoufier, 1976) and to Tucker’s congruence coefficient (Tucker, 1951; Lorenzo-Seva & Ten Berge, 2006).
```

> [!notation]
> - $C$ — the centering matrix $I_n - \frac{1}{n}\mathbf{1}\mathbf{1}^\top$.
> - $\operatorname{CKA}$ — the centered kernel alignment of two layers.
> - $\operatorname{HSIC}$ — the Hilbert-Schmidt independence criterion, the inner product of the two centered similarity matrices divided by $(n-1)^2$.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.

## Remarks

- The kernel need not be linear. With a kernel $k$ on the examples, $G$ is replaced by the kernel matrix $G_{ij} = k(x_i, x_j)$ and the formula is unchanged ([[kornblith2019similarity]], Section 3). The source reports RBF kernels with the bandwidth set to a fraction of the median distance between examples, and finds that linear and RBF kernels give similar results in most of its experiments.
- The source writes the centering matrix as `H`. This wiki reserves $H$ for the Hessian of the training objective, so this note writes it $C$.
- The value is invariant to orthogonal transformation of either activation matrix, including a permutation of the units, and to isotropic scaling of either; it is not invariant to a general invertible linear transformation ([[kornblith2019similarity]], Section 2 and Table 1).
- [[raghu2021vision]] computes the same quantity with minibatches, as its reference [29] introduces it, and calls it CKA.
