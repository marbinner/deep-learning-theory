---
type: assumption
summary: In a one-dimensional deep linear network, every scalar parameter starts within a small power of the depth from one, so that their product starts at a constant.
axis: initialization
source: "[[shamir2019exponential]]"
locator: "Assumption 3"
uses: ["[[Deep linear network (definition)]]"]
models: ["[[Deep linear network]]"]
review: draft
---

For absolute constants $c_{1}, c_{2}, c_{3} > 0$ independent of the depth, gradient descent on the one-dimensional objective $f(\prod_{i=1}^{k} w_i)$ is initialized at a point $w(1)$ with

$$\max_{j} \bigl|w_j(1) - 1\bigr| \le k^{-c_{1}} \qquad \text{and} \qquad c_{2} \le \prod_{i=1}^{k} w_i(1) \le c_{3} .$$

```quote
For some absolute constants $c_{1},c_{2},c_{3}>0$ independent of $k$, gradient descent is initialized at a point $\mathbf{w}(1)$ which satisfies $\max_{j}|w_{j}(1)-1|~\leq~k^{-c_{1}}$ and $c_{2}\leq\prod_{i}w_{i}(1)\leq c_{3}$.
```

> [!notation]
> - $c_{1}, c_{2}, c_{3}$ — absolute constants of the source's assumptions, independent of the depth.

## Remarks

- The source justifies it: if the parameters were drawn independently and not all within $1 \pm k^{-c_1}$, their product would with high probability explode or vanish with $k$ (Section 3.2). The source states it deterministically, and says of the deterministic assumptions of the section that they are satisfied with high probability for reasonable distributions. It states no distributional condition of its own: the conditions of Assumption 2 of the source — bounded density near zero and mean absolute value below one — belong to the random initialization of Theorem 1, a different assumption of the same paper.
- The source states this assumption on its own terms and never mentions balancedness; [[Approximate balancedness]] states the corresponding condition for a deep linear network with matrix layers. This comparison is the wiki's.