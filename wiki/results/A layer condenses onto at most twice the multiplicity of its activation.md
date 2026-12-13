---
type: result
summary: For a layer whose weights start small and whose activation is smooth, if the activation has multiplicity one or the layer input is one-dimensional, the maximal number of stable orientations is twice the multiplicity.
rigor: proved
kind: proposition
provenance: published
source: "[[zhou2021condensation]]"
locator: "Proposition 1"
assumes: ["[[Small initialization of the weights]]", "[[Valid leading-order Taylor expansion of the activation]]", "[[Gradient flow (definition)]]"]
independent-of: ["data", "target", "objective", "regime"]
shows: ["[[Condensation of hidden weights]]"]
uses: ["[[Multiplicity of an activation function]]", "[[Condensation of hidden weights]]"]
models: []
architectures: ["[[Multilayer perceptron]]"]
supports: ["[[Maximal number of condensed orientations is twice the multiplicity of the activation]]"]
review: draft
---

Consider a fully connected network with $L$ hidden layers trained by [[Gradient flow (definition)|gradient flow]] on the mean squared error, with every weight initialized small (so that [[Small initialization of the weights]] holds) and with the activation expanded to leading order around the origin (so that [[Valid leading-order Taylor expansion of the activation]] holds). Let the activation have [[Multiplicity of an activation function|multiplicity]] $\mu$. Take the leading-order Taylor expansion of the direction field of any hidden layer's weights, in the limit as the initialization goes to zero. If either $\mu=1$ or the input of that layer is one-dimensional, then the maximal number of roots of the equation $\mathcal{P}w=0$ for the orientation of the weight is $2\mu$: the layer condenses onto twice the multiplicity of its activation.

```quote
Proposition 1. Suppose that Assumption 1 and 2 holds. Consider the leading-order Taylor expansion of Eq. 9, as initialization towards zero. If either $p=1$ or $m_{k-1}=1$ holds, then the maximal number of roots for Eq. 9 is twice of the multiplicity of the activation function.
```

> [!notation]
> - $\mathcal{P}$ — the operator that removes the component of a vector along its own direction: $\mathcal{P}w = \dot w - u(\dot w \cdot u)$.
> - $\mu$ — the multiplicity of the activation function: the order of its first non-vanishing derivative at the origin.
> - $e_i$ — the residual $f_\theta(x_i) - y_i$ of example $i$, the difference from the label, as used in the source's Section 5.

## Proof

In the source, Proposition 1 is proved in two cases (Section 5). For $\mu=1$, the leading-order direction field is the component of $\dot w$ perpendicular to $u$, set to zero; solving it gives $u = \pm \bigl(\sum_i e_i x_i^{(k-1)}\bigr)/\lVert \sum_i e_i x_i^{(k-1)}\rVert$, two opposite directions, so exactly two roots. For a one-dimensional layer input, the ratio $\hat u = u_1/u_2$ of the two coordinates of $u$ satisfies the source's univariate equation

$$\sum_{i=1}^{n}\bigl(\hat u\,x^{(k-1)}_{i,1}+x^{(k-1)}_{i,2}\bigr)^{\mu-1}e_{i}\,x^{(k-1)}_{i,1}=\hat{u}\sum_{i=1}^{n}\bigl(\hat u\,x^{(k-1)}_{i,1}+x^{(k-1)}_{i,2}\bigr)^{\mu-1}e_{i}\,x^{(k-1)}_{i,2},$$

a $\mu$-th order equation in $\hat u$, so $\hat u$ has at most $\mu$ complex roots; since $u$ is a unit vector these give at most $\mu$ pairs of opposite directions, so at most $2\mu$ roots. Here $e_i$ is the residual $f_\theta(x_i) - y_i$ of example $i$ and $x^{(k-1)}_i$ its input to layer $k$.

## Remarks

- The proposition counts the **stable orientations of the direction field** of one layer, which is what [[Condensation of hidden weights]] says the weights converge to; it does not by itself say how many orientations a whole network actually reaches. That is the empirical statement in [[Networks with small initialization condense onto at most twice the multiplicity of their activation]].
- The source phrases the count as "the maximal number of roots for Eq. 9 is twice of the multiplicity": in the proved case $\mu=1$ it exhibits exactly the two directions $\pm\bigl(\sum_i e_i x_i\bigr)/\lVert\sum_i e_i x_i\rVert$, so the bound is attained.
- The result is at the **initial training stage**, under the leading-order expansion, and as the initialization goes to zero; it is not a statement about the whole run or about finite initialization.
- The two cases are $\mu=1$ with arbitrary-dimensional input and a one-dimensional input with arbitrary $\mu$. The general case, arbitrary $\mu$ with arbitrary-dimensional input, is left open and is the content of the conjecture above.
- The source's Assumption 1 — the pre-activation $W^{(k)}_j x^{(k-1)}$ of every unit of every layer is $o(1)$ — is a condition on the pre-activations, stronger than smallness of the weights alone; this wiki states the weight condition in [[Small initialization of the weights]].
- The source writes the layer input dimension as `m_{k-1}` and the activation as `\sigma`; this wiki writes the activation as $\varphi$ ([[Notation]]).