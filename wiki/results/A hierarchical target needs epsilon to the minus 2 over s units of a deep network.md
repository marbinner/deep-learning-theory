---
type: result
summary: A deep network with the binary-tree architecture of a hierarchically local compositional target reaches uniform error epsilon with O((d-1) epsilon^{-2/s}) units, without sharing weights between nodes.
rigor: proved
kind: theorem
provenance: published
source: "[[poggio2017why]]"
locator: "Theorem 2, Section 3.4"
assumes: ["[[Hierarchically local compositional function]]", "[[Smooth non-polynomial activation]]"]
independent-of: [data, initialization, objective, algorithm, regime]
quantity: ["[[Approximation error (definition)]]"]
about: ["[[Approximation rates]]", "[[Curse of dimensionality]]"]
review: draft
---

Let $f^\star$ be a [[Hierarchically local compositional function]] of $d$ variables, built as a binary tree of constituent functions of two variables that lie in the Sobolev space of order $s$, and let $\varepsilon \in (0,1)$. A deep network with the same binary-tree architecture and a [[Smooth non-polynomial activation|smooth non-polynomial activation]] reaches [[Approximation error (definition)|uniform error]] at most $\varepsilon$ with $O((d-1)\varepsilon^{-2/s})$ units, where $s$ is the order of smoothness of the constituent functions. Each of the $d-1$ non-leaf nodes approximates a function of its two inputs, and no weight sharing between nodes is assumed.

> [!notation]
> - $\varepsilon$ — the accuracy to which the network approximates the target.

```quote
#### Theorem 2 .

For $f\in W_{m}^{n,2}$ consider a deep network with the same
compositonal architecture and with an activation function
$\sigma:\R\to\R$ which is infinitely differentiable, and
not a polynomial. The complexity of the
network to provide approximation with
accuracy at least $\epsilon$ is

$$N=\mathcal{O}((n-1)\epsilon^{-2/m}).$$

(6)
```

## Proof

Theorem 2 of [[poggio2017why]], Section 3.4. The proof applies the shallow-network approximation bound of [[A smooth target needs epsilon to the minus d over s units of a shallow network|Theorem 1]] to each constituent function on its two inputs, obtaining error at most a constant multiple of $\varepsilon$ for each node when the node's units are chosen as a function of $\varepsilon$ and $s$; because the constituent functions are Lipschitz, composing the approximations through the $d-1$ non-leaf nodes multiplies the error only by a constant, and the same number of units is used at each node.

## Remarks

- The source writes the input dimension as `n`, the order of smoothness as `m`, the activation as `\sigma` and the total number of units as `N`; this note writes $d$, $s$, $\varepsilon$ and "units", because $n$ is the number of samples and $m$ the width in this wiki. The source's class is `W_m^{n,2}` with constituent functions `W_m^2`; this note's [[Hierarchically local compositional function]] is the same class with the source's notation translated.
- No weight sharing is assumed. The source's Figure 1 caption states that no invariance, that is weight sharing, is assumed here, and says that weight sharing would correspond to all constituent functions at one level being the same ($h_{11}=h_{12}$ etc.); the network of Theorem 2 has a separate set of units at each node.
- The result is about the existence of weights for a target and uniform approximation, not training or sample complexity. It is the analogue for a deep binary-tree network of [[A smooth target needs epsilon to the minus d over s units of a shallow network]]: the shallow network needs $O(\varepsilon^{-d/s})$ units on a general target of $d$ variables with $s$ bounded derivatives, whereas the deep network matched to the hierarchical composition needs $O((d-1)\varepsilon^{-2/s})$ units.
- The source's Section 8 also estimates a sample-complexity comparison from an empirical-risk generalization bound, but says those bounds do not apply to the overparameterized networks used today, since they assume fewer parameters than training examples, and that the estimate assumes training finds the optimum parameters (Section 8 of [[poggio2017why]]).
