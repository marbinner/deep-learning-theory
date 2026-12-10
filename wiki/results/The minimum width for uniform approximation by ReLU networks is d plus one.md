---
type: result
summary: "The minimum hidden width of a ReLU network that approximates every continuous real-valued function of d variables on the unit cube is exactly d+1."
rigor: proved
kind: theorem
provenance: published
source: "[[hanin2017approximating]]"
locator: "Abstract and Theorem 1"
assumes: ["[[Width-bounded feed-forward network]]", "[[Rectified linear activation]]", "[[Continuous target on a compact set]]"]
independent-of: ["data", "initialization", "objective", "algorithm", "regime"]
shows: ["[[Universal approximation property]]"]
quantity: ["[[Minimum hidden width]]"]
uses: []
models: []
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let $d \ge 1$. The [[minimum hidden width]] of a ReLU network that approximates every continuous real-valued function on the unit cube $[0,1]^d$ uniformly is exactly $d+1$. That is, for every continuous $f^\star \colon [0,1]^d \to \mathbb{R}$ and every accuracy there is a [[width-bounded feed-forward network]] with the [[Rectified linear activation]] and hidden width $d+1$ whose output is within the accuracy of $f^\star$ in the supremum norm, and there is a continuous $f^\star$ that no ReLU network of hidden width $d$ approximates to a fixed positive accuracy. More generally, for output dimension $c$ the same paper proves

$$d+1 \le m_{\min}(d,c) \le d+c ,$$

so for a scalar output the two bounds meet.

```quote
It turns out that this minimal width is exactly equal to $d_{in}+1.$ That is, if all the hidden layer widths are bounded by $d_{in}$, then even in the infinite depth limit, $\Relu$ nets can only express a very limited class of functions, and, on the other hand, any continuous function on the $d_{in}$-dimensional unit cube can be approximated to arbitrary precision by $\Relu$ nets in which all hidden layers have width exactly $d_{in}+1.$
```

## Proof

The upper bound is proved in Section 2: Proposition 3 approximates a continuous function on a compact set by a max-min string whose length is of order the diameter of the set over the inverse modulus of continuity of the target, raised to $d+1$, and Proposition 2 turns a max-min string of length $L$ into a ReLU network of hidden width $d+c$ and depth $L$. The lower bound is proved in Section 3: for the target $f^\star(x) = \sum_{j=1}^{d} (x_j - 1/2)^2$, the level set at $1/4$ is a sphere that separates a ball from infinity, and every ReLU network of hidden width $d$ has level sets that are either affine on a convex set or unbounded, so it cannot follow both sides of the sphere.

## Remarks

- The source's width is the maximum over the hidden layers only; its `d_{in}` and `d_{out}` are this wiki's $d$ and $c$, and its `w_{\text{min}}` is $m_{\min}$.
- The construction uses no skip connections. The paper remarks that with skip connections a network of hidden width one is already universal if the depth is unbounded, so the threshold is a statement about feed-forward networks without them.
- The lower bound is proved from the shape of the level sets of a width-$d$ network, not from a count of parameters.
- The result is for the ReLU activation. For $L^q$ targets on a compact set, in the $L^q$ norm, [[park2020minimum]] gives the upper bound $\max\{d+2,c+1\}$ for a general continuous non-polynomial activation that is continuously differentiable at one point with nonzero derivative; it gives no uniform bound.
