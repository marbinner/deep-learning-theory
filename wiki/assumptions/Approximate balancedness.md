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

> [!notation]
> - $\delta$ — the tolerance of balancedness.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.

## Remarks

- At $\delta = 0$ the matrices $W^{(l+1)\top}W^{(l+1)}$ and $W^{(l)}W^{(l)\top}$ are equal for every $l$, so all the weight matrices share the same non-zero singular values, and each of them is the $L$-th root of the corresponding singular value of the end-to-end matrix.
- The source shows that gradient descent keeps the weights approximately balanced along its trajectory if they start that way, and that a layer-wise independent Gaussian initialization with a small enough standard deviation is approximately balanced with high probability. It does not show that both of its conditions hold together with high probability under such an initialization, and leaves that open.
- The condition is tied to the rescaling symmetry of a product of matrices, the subject of [[Balancedness and conservation laws]].
