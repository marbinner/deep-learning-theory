---
type: assumption
summary: The product of the initial weight matrices is closer to the target than the smallest singular value of the target, so every matrix on the way stays full rank.
axis: initialization
source: "[[arora2019convergence]]"
locator: "Definition 2 and Theorem 1"
uses: ["[[Deficiency margin]]", "[[Input-output correlation matrix]]", "[[Deep linear network (definition)]]"]
models: ["[[Deep linear network]]"]
review: draft
---

The end-to-end matrix at initialization, $W^{(L)}(0) \cdots W^{(1)}(0)$, has a positive [[deficiency margin]] with respect to the [[input-output correlation matrix]] $C$: there is a constant $\mu > 0$ with

$$\bigl\lVert W^{(L)}(0) \cdots W^{(1)}(0) - C \bigr\rVert_{\mathrm{F}} \le s_{\min} - \mu ,$$

where $s_{\min}$ is the smallest singular value of $C$.

## Remarks

- Equivalently, the initial loss is smaller than the loss of any matrix of rank below $\min(c,d)$: the initial end-to-end matrix is further from every rank-deficient matrix than it is from the target.
- For scalar regression, $c = 1$, the condition holds with probability close to one half under a random near-zero initialization, and a non-negligible standard deviation is needed for the margin to be large. The source gives both statements.
