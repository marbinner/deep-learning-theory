---
type: assumption
summary: Each weight matrix has nearly the same non-zero singular values as its neighbours, in that the difference of their two Gram matrices is small in Frobenius norm.
axis: initialization
source: "[[arora2019convergence]]"
locator: "Definition 1"
uses: ["[[Deep linear network (definition)]]"]
models: ["[[Deep linear network]]"]
review: draft
---

For a tolerance $\delta \ge 0$, the weight matrices $W^{(1)}, \dots, W^{(L)}$ of a [[deep linear network (definition)|deep linear network]] are **approximately balanced**, or $\delta$-balanced, if

$$\bigl\lVert W^{(l+1)\top} W^{(l+1)} - W^{(l)} W^{(l)\top} \bigr\rVert_{\mathrm{F}} \le \delta \qquad \text{for every } l = 1, \dots, L-1 .$$

```quote
For $\delta\geq 0$, we say that the matrices $W_{j}\in{\mathbb{R}}^{d_{j}\times{d}_{j-1}}$, $j{=}1,\ldots,N$, are $\delta$-balanced if:

$$\left\|W_{j+1}^{\top}W_{j+1}-W_{j}W_{j}^{\top}\right\|_{F}\leq\delta\quad,\,\forall{j}\in\{1,\ldots,N-1\}\text{\,.}$$
```

> [!notation]
> - $\delta$ — the tolerance of balancedness.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.

## Remarks

- At $\delta = 0$ the two Gram matrices are equal for every $l$, and the source says that all the weight matrices then share the same set of non-zero singular values, each of them the $L$-th root of the corresponding non-zero singular value of the end-to-end matrix. It states both for $0$-balancedness and takes the second by citing the proof of its Theorem 1 in Arora et al. 2018; approximate versions of the two for $\delta > 0$ are what this paper proves.
- The source shows that gradient descent keeps the weights approximately balanced along its trajectory if they start that way, and that a layer-wise independent Gaussian initialization with a small enough standard deviation is approximately balanced with high probability. It states neither condition for the other: the question of how likely it is that both be met simultaneously, and how that depends on the standard deviation of the Gaussian, it leaves for future work.
- The condition is tied to the rescaling symmetry of a product of matrices, the subject of [[Balancedness and conservation laws]].
