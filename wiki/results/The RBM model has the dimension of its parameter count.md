---
type: result
summary: "For every number of visible and hidden units, the restricted Boltzmann machine has dimension the smaller of one less than two to the visible units and one less than its number of parameters."
rigor: proved
kind: theorem
provenance: published
source: "[[montufar2018restricted]]"
locator: "Theorem 5.1"
assumes: ["[[Restricted Boltzmann machine (definition)]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
quantity: ["[[Dimension of a probability model]]"]
models: ["[[Restricted Boltzmann machine]]"]
review: draft
---

For every $d, m \geq 1$, the set $\mathcal{R}_{d,m}$ of distributions of the [[Restricted Boltzmann machine (definition)]] with $d$ visible and $m$ hidden binary units has [[Dimension of a probability model|dimension]]

$$\min\left\{2^{d}-1,\ (d+1)(m+1)-1\right\}$$

in the simplex of distributions on $\{0,1\}^d$. The second number is the number of parameters of the model, and the first is the dimension of the whole simplex, so the model has the dimension its parameters allow unless it fills the simplex first.

```quote
For any $n,m\in\mathbb{N}$ the model $\operatorname{RBM}_{n,m}$, with $n$ visible and $m$ hidden binary units, has dimension $\min\{2^{n}-1,(n+1)(m+1)-1\}$.
```

## Proof

Theorem 5.1 of [[montufar2018restricted]], which the survey attributes to Montúfar and Morton (2017), Corollary 26. The survey's argument (Section 5) is that the rank of the Jacobian of the parametrization of the model is at least the rank of the Jacobian of a mixture of $m+1$ product distributions, and mixture models of binary product distributions have the expected dimension; a tropical argument gives lower bounds in the same way, and the number of parameters gives the dimension from above.

## Remarks

- The source states the consequence: unless the number of parameters exceeds $2^{d}-1$, almost every distribution in the model can be represented only by finitely many choices of the parameters, since the model does not collapse to a lower-dimensional set ([[montufar2018restricted]], Section 5).
- The dimension is full for the model with three visible and two hidden units, since $(3+1)(2+1)-1 = 11 > 2^{3}-1 = 7$, although that model is not the whole simplex and is not a universal approximator ([[The RBM with three visible and two hidden units is not a universal approximator]]). A model of full dimension can be a proper subset of the simplex.
- The number of parameters is $(d+1)(m+1)-1$, so the dimension bound implies that a universal approximator on $\{0,1\}^d$, which must have dimension $2^{d}-1$, needs $m \geq 2^{d}/(d+1)-1$ hidden units; this is the parameter-counting lower bound of the source's Proposition 1.