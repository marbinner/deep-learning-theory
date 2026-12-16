---
type: assumption
summary: The graph prediction is a probability for a binary label, and the loss is the margin loss of the signed margin between the true label and the prediction.
axis: objective
source: "[[garg2020generalization]]"
locator: "Section 5, Eq. (3)"
review: draft
---

The GNN outputs a probability $f(G)\in[0,1]$ for a graph $G$ with binary label $y\in\{0,1\}$. With the signed margin

$$q(f(G),y)=y(2f(G)-1)+(1-y)(1-2f(G)),$$

which is negative exactly at a classification error, let $a=-q(f(G),y)$ and let the **margin loss** of margin $\gamma>0$ be

$$\ell_\gamma(a)=\mathbf{1}\{a>0\}+\Big(1+\frac{a}{\gamma}\Big)\mathbf{1}\{a\in[-\gamma,0]\}.$$

```quote
Let $f(G)$ be the output of the entire GNN for input graph $G$ with true label $y\in\{0,1\}$. Our loss is a margin loss applied to the difference in probability between true and incorrect label:

$$p(f(G),y)=y(2f(G)-1)+(1-y)(1-2f(G)),$$

with $p(f(G),y)<0$ if and only if there is a classification error.
The margin loss is then, with $a=-p(f(G),y)$ and indicator function $\mathbf{1}[\cdot]$:

$$\mathrm{loss}_{\gamma}(a)=\mathbf{1}[a>0]+(1+a/\gamma)\mathbf{1}[a\in[-\gamma,0]].$$
```

> [!notation]
> - $G$ — the input graph.
> - $q(f(G),y)$ — the signed margin between the true label and the prediction; the source writes it `$p(f(G),y)$`.
> - $a$ — the negative signed margin, $a=-q(f(G),y)$.
> - $\gamma$ — the margin threshold, a positive number.

## Remarks

The source writes the signed margin as `$p(f(G),y)$`, which this wiki cannot use because $p$ is the number of trainable parameters. The loss equals one when the margin is negative, falls linearly to zero over the margin band $[-\gamma,0]$, and is zero for $a<-\gamma$; the source's empirical margin risk averages it over the training graphs.
