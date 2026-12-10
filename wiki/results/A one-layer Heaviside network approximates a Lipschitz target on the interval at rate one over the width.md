---
type: result
summary: A Lipschitz function on the unit interval is approximated uniformly to within any accuracy by a one-layer network of Heaviside units with width of order the Lipschitz constant over the accuracy.
rigor: proved
kind: theorem
provenance: published
source: "[[mukerjee2026approximation]]"
locator: "Theorem 2.1"
independent-of: [data, initialization, objective, algorithm, regime]
quantity: ["[[Approximation error (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Approximation theory]]"]
review: draft
---

Let the target $f^\star$ be a function on the interval $[0,1]$ with Lipschitz constant $\Lambda$, and let the activation be the Heaviside function, $\varphi(t) = \mathbf{1}\{t \geq 0\}$. Then for every accuracy $\varepsilon > 0$ there is a one-hidden-layer network $G$ — a sum of $m$ Heaviside units, the form of equation (1) of the survey's Section 2.1 — with

$$m = \bigl\lceil \Lambda / \varepsilon \bigr\rceil$$

Heaviside units such that the [[Approximation error (definition)|uniform error]] satisfies

$$\lVert G - f^\star \rVert_\infty \leq \varepsilon \quad \text{on } [0,1].$$

The network $G$ is a staircase: its units switch on at the points of a uniform partition of $[0,1]$ into $m$ cells, and the height of each step is the increment of the target between two neighbouring partition points. The width $m = \lceil \Lambda/\varepsilon \rceil$ makes the error of the staircase, $\Lambda/m$, at most $\varepsilon$.

```quote
Theorem 2.1 .
Let $f:[0,1]\to\mathbb{R}$ be a function with Lipschitz (with respect to the Euclidean norm) constant $C_{f}$.
For any $\epsilon>0$, there exists a $1$-layer neural network $F$ with width $\big\lceil\frac{C_{f}}{\epsilon}\big\rceil$ and the Heaviside activation function $\sigma(x):=\mathds{1}_{[0,\infty)}(x)$, such that

$$\|F-f\|_{\infty,\,[0,1]}\leq\epsilon.$$
```

> [!notation]
> - $\Lambda$ — the Lipschitz constant of the target: $|f^\star(x) - f^\star(x')| \le \Lambda\, |x - x'|$ for every $x, x'$ in $[0,1]$. The source writes it as `C_{f}`.
> - $G$ — the one-layer network of Heaviside units the theorem constructs: the staircase that follows the target, with $m$ units. The source writes it as `F`; the wiki uses that letter for a generic network in another note, so this note writes it as $G$.
> - $\varepsilon$ — the accuracy to which the network approximates the target.

## Proof

In the source, lines 153 to 186: the partition points $t_j = j/m$ split $[0,1]$ into cells of width $1/m$; unit $j$ switches on at $t_j$ with the height equal to the increment of the target over the cell that ends at $t_j$; the constructed function is constant on each cell and equal to the value of the target at its left endpoint, and the Lipschitz constant bounds the difference between the two by $\Lambda/m \leq \varepsilon$.

## Remarks

- The source counts the width as the number of Heaviside units; the wiki's $m$ is the number of hidden units, the same count here.
- The target need only be Lipschitz on $[0,1]$; no differentiability is assumed. The proof bounds the error on each cell by $\Lambda/m$: on a cell the constructed function is constant and equal to the target at its left endpoint, and the target moves by at most $\Lambda/m$ across the cell.
- The activation is the Heaviside function, which is not continuous; the universal approximation theorems that assume a continuous activation are separate statements.
- The statement is about the existence of the weights. It says nothing about whether training finds them.
