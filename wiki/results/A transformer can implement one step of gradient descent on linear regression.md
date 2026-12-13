---
type: result
summary: A transformer with a constant number of layers and O(d) hidden units can be given weights that compute the prediction of one gradient descent step on a ridge-regularized linear regression objective.
rigor: proved
kind: theorem
provenance: published
source: "[[akyurek2023what]]"
locator: "Theorem 1"
uses: ["[[Gradient descent (definition)]]", "[[In-context learning (definition)]]"]
models: ["[[Linear regression]]"]
review: draft
---

Let $(x_i, y_i)$ be an in-context example and $x_{\text{query}}$ a query input, with $x_i, x_{\text{query}} \in \mathbb{R}^d$. A transformer with a constant number of layers and $O(d)$ hidden units can be given parameters such that, on an input matrix holding the in-context examples and the query, its output contains the scalar

$$\left(w - 2\eta\left(\left(w^\top x_i - y_i\right) x_i + \lambda w\right)\right)^\top x_{\text{query}},$$

the prediction after one step of [[Gradient descent (definition)|gradient descent]] with learning rate $\eta$ on the ridge-regularized objective

$$\left(w^\top x_i - y_i\right)^2 + \lambda \lVert w\rVert^2 ,$$

starting from the weight vector $w$. The construction returns the scalar in the column of the input matrix where $x_{\text{query}}$ is input.

```quote
A transformer can compute Eq. 11 (i.e. the prediction resulting from single step of gradient descent on an in-context example) with constant number of layers and $O(d)$ hidden space, where $d$ is the problem dimension of the input $x$. [...] the transformer’s output matrix $H^{(L)}$ contains an entry equal to ${\bm{w}}^{\prime\top}{\bm{x}}_{n}$ (Eq. 11) at the column index where $x_{n}$ is input.
```

## Proof

Theorem 1 of [[akyurek2023what]], proved by construction in their Appendix A. The construction uses the operations `mov`, `mul` and `aff`, each of which a single decoder layer can implement (their Lemma 1), to form the residual, multiply it by the input and subtract the result from the weight vector.

## Remarks

- The theorem is an upper bound on what a transformer can compute, not a statement about what training finds. The paper's behavioural experiments are separate.
- One step per group of layers can be stacked, so a pass through $n$ examples needs $O(n)$ layers; the paper states this.
- The source writes the learning rate as `α` and carries a factor of two from the derivative of the squared error; this note keeps the factor and writes the step as $w - 2\eta(\ldots)$, the step of [[Gradient descent (definition)|gradient descent]] with learning rate $\eta$ on the objective above.
