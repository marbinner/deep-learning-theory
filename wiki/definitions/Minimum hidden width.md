---
type: definition
kind: quantity
summary: The smallest hidden width at which a family of networks approximates every target in a given class to any accuracy.
source: "[[hanin2017approximating]]"
locator: "Section 1"
review: draft
---

For a class $\mathcal{C}$ of targets and a family of networks with activation $\varphi$, the **minimum hidden width** $m_{\min}$ is the smallest $m$ such that for every $f^\star \in \mathcal{C}$ and every $\varepsilon > 0$ there is a network of hidden width at most $m$ whose output $f$ satisfies

$$\lVert f - f^\star \rVert \le \varepsilon ,$$

where the norm is the one of the target class: the supremum norm on a compact set for continuous targets, and the $L^q$ norm for targets in $L^q$. The quantity depends on the target class, the norm, the activation and the input and output dimensions, and it is infinite when no width suffices.

> [!notation]
> - $m_{\min}$ — the minimum hidden width at which the networks approximate every target of the class.
> - $\mathcal{C}$ — the class of targets that the networks must approximate.
> - $\varepsilon$ — the accuracy of the approximation.
> - $q$ — the exponent of the $L^q$ space, a real number in $[1, \infty)$.

```quote
Our main result concerns the numbers $w_{\text{min}}(d_{in},d_{out}),$ defined to be the minimal value of $w$ such that for every continuous function $f:[0,1]^{d_{in}}\rightarrow{\mathbb{R}}^{d_{out}}$ and every $\varepsilon>0$ there is a $\Relu$ net $\mathcal{N}$ with input dimension $d_{in},$ hidden layer widths at most $w$, and output dimension $d_{out}$ that $\varepsilon-$approximates $f:$
```

## Remarks

- The source defines the quantity for continuous targets on the unit cube in the supremum norm, and writes it `w_{\text{min}}(d_{in},d_{out})`; this wiki writes $m_{\min}$ and states the target class and the norm separately, because the quantity changes with both.
- A result that gives a width at which the approximation is possible bounds $m_{\min}$ from above; a result that exhibits a target no network of that width approximates bounds it from below.
- The width here is the hidden width of a [[width-bounded feed-forward network]]; the input and output layers are not counted.
