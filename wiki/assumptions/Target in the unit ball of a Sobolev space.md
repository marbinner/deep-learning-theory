---
type: assumption
summary: The target is a function on the cube whose Sobolev norm is at most one, so it and its derivatives up to a given order are bounded.
axis: target
source: "[[yarotsky2017error]]"
locator: "Section 3.2"
review: draft
---

The target $f^\star$ lies in the unit ball of the [[Sobolev space (definition)]] $\mathcal{W}^{s,\infty}([0,1]^d)$: it is a function on the cube whose weak derivatives up to order $s$ exist and are essentially bounded, and the largest of their essential suprema is at most one. The order $s$ and the dimension $d$ are fixed by the statement that uses the assumption. The domain is the cube $[0,1]^d$, so nothing is assumed of the distribution of the inputs, and the source calls the class `F_{n,d}`.

```quote
Throughout the paper, we denote by $F_{n,d}$ the unit ball in $\mathcal{W}^{n,\infty}([0,1]^{d})$: $$F_{n,d}=\{f\in\mathcal{W}^{n,\infty}([0,1]^{d}):\|f\|_{\mathcal{W}^{n,\infty}([0,1]^{d})}\leq 1\}.$$
```

## Remarks

- The assumption is a condition on the smoothness of the target and not on the size of the network: it says which targets a statement covers, and the statement then says how many weights suffice for them.
- The source writes the class as `F_{n,d}`; here the order is $s$ and the dimension $d$.
- A larger $s$ is a smaller class of targets, and the rate that a statement achieves improves with it. The assumption itself does not say that the target is easy to learn, only that it is smooth.
- The unit bound is a normalization: a target with Sobolev norm $R$ is $R$ times one in the unit ball, and the approximation error of a network for it is $R$ times the error for the normalized target.
