---
type: result
summary: A ReLU architecture of depth logarithmic in the accuracy and of order epsilon to the minus d over s weights approximates every target in the unit ball of a Sobolev space of order s to uniform error epsilon.
rigor: proved
kind: theorem
provenance: published
source: "[[yarotsky2017error]]"
locator: "Theorem 1"
assumes: ["[[Target in the unit ball of a Sobolev space]]"]
independent-of: [data, initialization, objective, algorithm, regime]
quantity: ["[[Approximation error (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Approximation rates]]"]
review: draft
---

Let the target $f^\star$ lie in the [[Target in the unit ball of a Sobolev space|unit ball of the Sobolev space]] $\mathcal{W}^{s,\infty}([0,1]^d)$ of order $s$, and let $\varepsilon \in (0,1)$. Then there is a ReLU network architecture, one architecture for the whole ball and with only its weights depending on the target, such that

- some setting of its weights gives every target in the ball [[Approximation error (definition)|uniform error]] at most $\varepsilon$;
- its depth is at most $C(\log(1/\varepsilon)+1)$;
- it has at most $C\varepsilon^{-d/s}(\log(1/\varepsilon)+1)$ weights and computation units, that is, at most that many parameters $p$,

with a constant $C$ that depends on $d$ and $s$ and not on $\varepsilon$ or on the target.

```quote
For any $d,n$ and $\epsilon\in(0,1)$, there is a ReLU network architecture that is capable of expressing any function from $F_{d,n}$ with error $\epsilon$; has the depth at most $c(\log(1/\epsilon)+1)$ and at most $c\epsilon^{-d/n}(\log(1/\epsilon)+1)$ weights and computation units, with some constant $c=c(d,n)$.
```

> [!notation]
> - $\varepsilon$ — the accuracy to which the network approximates the target.
> - $C$ — the constant of the bound.
> - $N$ — the number of cells per coordinate of the grid in the proof.
> - $\delta$ — the accuracy of the approximate multiplication in the proof.

## Proof

Theorem 1 of [[yarotsky2017error]], proved in its Section 3.2. The target is approximated by local Taylor polynomials on a grid of $N^d$ cells, chosen so that the Taylor remainder is at most $\varepsilon/2$; the partition of unity and the polynomials are then written as sums of products of at most $d+s-1$ piecewise linear factors, each product is implemented by approximate multiplication built from a network that computes $x^2$ to accuracy $\delta$ with depth and size $O(\log(1/\delta))$, and the number of parallel sub-networks is counted: $d^s(N+1)^d$, with $N$ of order $\varepsilon^{-1/s}$, so that $(N+1)^d$ is of order $\varepsilon^{-d/s}$.

## Remarks

- The count is of weights and computation units, which the paper takes as its measure of complexity; in this wiki's terms it is the number of parameters $p$, up to the weights of the output layer.
- The source writes the order of smoothness as `n` and the number of weights as `W`; here they are $s$ and $p$.
- The architecture is fixed for the whole class and only the weights depend on the target. The paper separates this from the adaptive-architecture setting, where the architecture itself may depend on the target, in Section 3.3.
- The statement is about the existence of weights. It says nothing about whether training finds them, so it is not a learning result.
- The rate is the one classical approximation theory gives for smooth functions of $d$ variables: to halve the error one needs $2^{d/s}$ times as many parameters, which is the [[Curse of dimensionality]] in this setting.
