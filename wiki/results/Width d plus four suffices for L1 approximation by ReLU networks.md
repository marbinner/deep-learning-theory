---
type: result
summary: "For every Lebesgue-integrable function of d variables and every accuracy, a fully connected ReLU network of hidden width d+4 approximates it in L1 on the whole of R^d."
rigor: proved
kind: theorem
provenance: published
source: "[[lu2017expressive]]"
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

Let $d \ge 1$ and let the target be a function $f^\star$ in $L^1(\mathbb{R}^d, \mathbb{R})$, so that $\int_{\mathbb{R}^d} \lvert f^\star(x) \rvert \, \mathrm{d}x < \infty$. Then for every accuracy there is a [[width-bounded feed-forward network]] with the [[Rectified linear activation]], input dimension $d$, output dimension one and hidden width at most $d+4$, whose output $\hat f$ satisfies

$$\int_{\mathbb{R}^d} \lvert f^\star(x) - \hat f(x) \rvert \, \mathrm{d}x < \varepsilon .$$

The theorem places no bound on the depth. The paper defines the width as the maximal number of nodes in a layer, input and output included; its construction carries the $d$ input coordinates through every layer with four units for the rest of the computation, so the bound $d+4$ is also a bound on the hidden width. The [[minimum hidden width]] is therefore at most $d+4$ for this target class.

```quote
For any Lebesgue-integrable function $f\colon\mathbb{R}^{n}\to\mathbb{R}$ and any $\epsilon>0$, there exists a fully-connected ReLU network $\mathscr{A}$ with width $d_{m}\leq n+4$, such that the function $F_{\mathscr{A}}$ represented by this network satisfies

$$\int_{\mathbb{R}^{n}}|f(x)-F_{\mathscr{A}}(x)|\mathrm{d}x<\epsilon.$$
```

## Proof

The source proves it in Appendix A.1 by explicit construction. A block of depth $4d+1$ and width $d+4$ approximates the indicator of a small cube, stores the approximation of the previous blocks in two units, and sums them in two more, while the other $d$ units pass the input coordinates through; covering the support of the target by such cubes and summing the blocks gives the bound.

## Remarks

- The source writes the input dimension as $n$, the accuracy as `\epsilon`, the width as `d_m` and the output as `F_{\mathscr{A}}`; this wiki writes $d$, $\varepsilon$, $m$ and $\hat f$. The source's `\epsilon` is the accuracy here, not the label noise.
- The theorem is stated for $L^1$ on the whole of $\mathbb{R}^d$, not for continuous targets in the supremum norm on a compact set. The compact-domain statement is a lower bound in the same paper (Theorem 3), not an upper bound.
- The width $d+4$ is not claimed to be minimal. [[park2020minimum]] later shows that the minimum width for $L^q$ targets is $\max\{d+1, c\}$, which is exactly $d+1$ for a scalar output and so implies this result.
