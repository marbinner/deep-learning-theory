---
type: result
summary: "ReLU networks of hidden width w approximate every continuous map from the unit interval to the plane uniformly if and only if w is at least three."
rigor: proved
kind: theorem
provenance: published
source: "[[park2020minimum]]"
locator: "Theorem 2"
assumes: ["[[Width-bounded feed-forward network]]", "[[Rectified linear activation]]", "[[Continuous vector-valued target on a compact set]]"]
independent-of: ["data", "initialization", "objective", "algorithm", "regime"]
quantity: ["[[Minimum hidden width]]"]
uses: []
models: []
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

For continuous maps from the unit interval $[0,1]$ to $\mathbb{R}^2$, the [[minimum hidden width]] of a ReLU network is three: [[width-bounded feed-forward network|width-bounded]] ReLU networks of hidden width $w$ approximate every continuous $f^\star \colon [0,1] \to \mathbb{R}^2$ uniformly if and only if $w \ge 3$. Since $\max\{d+1, c\} = \max\{2, 2\} = 2$ for $d = 1$ and $c = 2$, the formula of [[The minimum width for Lq approximation by ReLU networks is the larger of d plus one and c|the Lq result]] does not carry over to the uniform norm.

```quote
ReLU networks of width $w$ are dense in $C([0,1],\mathbb{R}^{2})$ if and only if $w\geq 3$.
```

## Proof

The upper bound is the construction of [[hanin2017approximating]], which gives width $d+c = 3$ for $d=1$ and $c=2$. The lower bound is proved in Section 5 by a topological argument: the paper constructs a continuous path in the plane and shows that every width-two ReLU network merges two parts of the interval that the path keeps apart, so no such network approximates the path to a fixed positive accuracy.

## Remarks

- The statement is proved only for $d = 1$ and $c = 2$. The paper says that the same conclusion for general output dimensions is not established there, and that the known lower bounds before it only reached width $d$.
- This is the case that separates the uniform norm from the $L^q$ norm: the $L^q$ minimum width is smaller for the same input and output dimensions.
- The result is for the ReLU activation. The same paper's Theorem 3 shows that adding a threshold activation lowers the uniform minimum width back to $\max\{d+1, c\}$.
- The construction chooses the weights; it says nothing about training.
