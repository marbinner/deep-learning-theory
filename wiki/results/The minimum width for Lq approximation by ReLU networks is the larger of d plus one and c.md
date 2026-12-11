---
type: result
summary: "For every finite q, ReLU networks of hidden width max(d+1, c) approximate every target in Lq of R^d with values in R^c, and no smaller width does."
rigor: proved
kind: theorem
provenance: published
source: "[[park2020minimum]]"
locator: "Theorem 1"
assumes: ["[[Width-bounded feed-forward network]]", "[[Rectified linear activation]]", "[[Target in an Lp space]]"]
independent-of: ["data", "initialization", "objective", "algorithm", "regime"]
shows: ["[[Universal approximation property]]"]
quantity: ["[[Minimum hidden width]]"]
uses: []
models: []
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let $d, c \ge 1$ and let the target class be $L^q(\mathbb{R}^d, \mathbb{R}^c)$ for a finite exponent $q \ge 1$. [[Width-bounded feed-forward network|Width-bounded]] ReLU networks of hidden width $m$ approximate every target in the class to any accuracy in the $L^q$ norm if and only if

$$m \ge \max\{d+1, c\} .$$

The [[minimum hidden width]] is therefore exactly $\max\{d+1, c\}$: it is $d+1$ unless the output dimension exceeds $d+1$, in which case it is the output dimension.

```quote
For any $p\in[1,\infty)$, ReLU networks of width $w$ are dense in $L^{p}(\mathbb{R}^{d_{x}},\mathbb{R}^{d_{y}})$ if and only if $w\geq\max\{d_{x}+1,d_{y}\}$.
```

## Proof

The paper proves the upper bound in Section 4 by a coding scheme: an encoder maps the input vector to one scalar codeword using $d+1$ units, a memorizer maps the codeword to a target codeword with two units, and a decoder maps the target codeword back to $c$ outputs using $c$ units, so the widest part needs $\max\{d+1, c\}$ units. The lower bound has two parts: width at least $c$ is needed by a volumetric argument, and width at least $d+1$ is needed by the argument of [[lu2017expressive]] that a width-$d$ network cannot approximate all $L^1$ functions.

## Remarks

- The source writes the exponent as `p`, the input dimension as `d_x` and the output dimension as `d_y`; this wiki writes $q$, $d$ and $c$.
- The statement is about $L^q$ targets in the $L^q$ norm. Continuous targets in the uniform norm are a different case, and the same paper's Theorem 2 shows that they need more width: [[The minimum width for uniform approximation of maps from the interval to the plane is three]].
- The width does not depend on the exponent $q$ or on the accuracy.
- The construction chooses the weights and the depth grows with the accuracy and the target.
