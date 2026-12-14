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

```quote
We will show that if the weights $W_{1},\ldots,W_{N}$ are initialized such that (they are approximately balanced and) the end-to-end matrix $W_{1:N}$ has deficiency margin $c>0$ with respect to the target $\Phi$, convergence of gradient descent to global minimum is guaranteed.

[...]

Assume that gradient descent is initialized such that the end-to-end matrix $W_{1:N}(0)$ has deficiency margin $c>0$ with respect to the target $\Phi$, and the weights $W_{1}(0),\ldots,W_{N}(0)$ are $\delta$-balanced with $\delta=c^{2}\big/\big(256\cdot{N}^{3}\cdot\left\|\Phi\right\|_{F}^{2(N-1)/N}\big)$.
```

## Remarks

- The source states the condition as Definition 2 applied to the end-to-end matrix, and assumes it of the matrix at initialization in Theorem 1, which is what this note says.
- The source states the same condition in the words of its introduction and of its abstract: the initial loss is smaller than the loss of any rank-deficient solution.
- For scalar regression, $c = 1$, the condition holds with probability close to one half under a random near-zero initialization, and a non-negligible standard deviation is needed for the margin to be large. The source gives both statements.
- The source shows that a positive deficiency margin makes every critical point of the sublevel set of the initial loss a global minimum, and that this is far from sufficient for convergence, the sublevel sets being unbounded and the loss over them non-convex and non-smooth; it shows in its Appendix C that without approximate balancedness that lack of smoothness can cause divergence.
