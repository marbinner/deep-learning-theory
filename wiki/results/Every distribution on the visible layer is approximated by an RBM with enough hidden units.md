---
type: result
summary: "With d visible units, every distribution on {0,1}^d is approximated arbitrarily well by the restricted Boltzmann machine once its number of hidden units is large enough, at most the bound the source gives, which is below 2^(d-1)."
rigor: proved
kind: corollary
provenance: published
source: "[[montufar2018restricted]]"
locator: "Corollary 3"
assumes: ["[[Restricted Boltzmann machine (definition)]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
shows: ["[[Universal approximator of distributions]]"]
models: ["[[Restricted Boltzmann machine]]"]
review: draft
---

Let $d \geq 2$ and let the [[Restricted Boltzmann machine (definition)]] have $d$ visible units and $m$ hidden units. Then the model is a [[Universal approximator of distributions|universal approximator of distributions]] on $\{0,1\}^d$ whenever

$$m \geq \min\left\{2^{d-1}-1, \; \frac{2(\log(d-1)+1)}{d+1}\left(2^{d}-(d+1)-1\right)+1\right\},$$

and in particular whenever $m \geq 2^{d-1}-1$. The bound is the smaller of the two numbers in the minimum.

```quote
When all units are binary, this implies that an RBM with $2^{n-1}-1$ hidden units is a universal approximator of distributions on $\{0,1\}^{n}$. [...] Every distribution on $\{0,1\}^{n}$ can be approximated arbitrarily well by distributions from $\operatorname{RBM}_{n,m}$ whenever $$m\geq\min\Big\{2^{n-1}-1,\frac{2(\log(n-1)+1)}{n+1}(2^{n}-(n+1)-1)+1\Big\}.$$
```

## Proof

The survey states this as Corollary 3, which it attributes to Montúfar and Rauh (2017), Corollary 12, and derives it from its Theorem 6.2, which it attributes to Montúfar and Rauh (2017), Theorem 11. The proof counts the hierarchical models that $m$ hidden units can represent: each hidden unit can model the parameters of a hierarchical model that cover one monomial, and a covering count over the subsets of the visible units gives the bound ([[montufar2018restricted]], Section 6). The survey does not reproduce the proof.

## Remarks

- The bound is sufficient, not necessary. The survey's Proposition 1 gives the necessary condition $m \geq 2^{d}/(d+1)-1$ from parameter counting, since a universal approximator on $\{0,1\}^d$ has dimension $2^{d}-1$ and the model has $(d+1)(m+1)-1$ parameters; there is a logarithmic gap between the two bounds for large $d$ ([[montufar2018restricted]], Section 6).
- For $d=2$ one hidden unit suffices, for $d=3$ three hidden units suffice, and for $d=4$ the exact smallest number is only known to lie between $3$ and $6$ ([[montufar2018restricted]], Section 6).
- The result is about the distributions the model can represent with the best choice of its parameters. It says nothing about whether training by gradient methods or contrastive divergence finds those parameters.
- The source states the result for binary units; it also gives a version for visible and hidden units with finitely many states (Theorem 6.1 and Corollary 2 of [[montufar2018restricted]]).
- The source does not name a distance in which the approximation is taken; the statement above takes it in the total variation distance, the weakest of the usual choices (see [[Universal approximator of distributions]]).