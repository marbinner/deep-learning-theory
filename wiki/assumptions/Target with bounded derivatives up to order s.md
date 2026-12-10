---
type: assumption
summary: The target is s times continuously differentiable on the cube, and the largest supremum norm of a derivative up to order s is at most one.
axis: target
source: "[[na2025curse]]"
locator: "Section 3 and Lemma 5.7"
implies: ["[[Target in the unit ball of a Sobolev space]]"]
review: draft
---

The target $f^\star$ is $s$ times continuously differentiable on the cube $[0,1]^d$, and the largest supremum norm of a partial derivative of $f^\star$ of order at most $s$ is at most one. The order $s$ is the order of smoothness, as in the [[Sobolev space (definition)|Sobolev space]], and the dimension $d$ is fixed by the statement that uses the assumption.

```quote
$C^{r}(Q)$ denotes the set of functions that are $r$ times continuously differentiable on $Q$. [...] Let $C^{r}(Q)$ denote the space of all $r$-times continuously differentiable functions on $Q$, equipped with the norm $$\|f\|_{C^{r}}:=\max_{|\beta|_{1}\leq r}\|D^{\beta}f\|_{\infty},$$ where $D^{\beta}$ represents the partial derivative of order $\beta\in\mathbb{N}_{0}^{d}$.
```

## Remarks

- The source writes the order as `r`; here it is $s$, the order of smoothness that the notes on approximation rates use.
- This is the unit ball of the space of functions with $s$ continuous derivatives. It is contained in the unit ball of the Sobolev space of order $s$ on the same cube, [[Target in the unit ball of a Sobolev space]], which bounds the same derivatives.
- The class is a smoothness class only: it says nothing about the distribution of the inputs or about the structure of the target beyond its derivatives.
