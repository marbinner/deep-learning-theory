---
type: result
summary: "For a two-layer bias-free ReLU network, deciding whether its Lipschitz constant is at most a given bound is NP-hard."
rigor: proved
kind: theorem
provenance: published
source: "[[scaman2018lipschitz]]"
locator: "Theorem 2"
assumes: ["[[Two-layer bias-free ReLU network]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
uses: ["[[Lipschitz constant]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

The decision problem LIP-CST takes as input matrices $W^{(1)} \in \mathbb{R}^{m\times d}$, $W^{(2)} \in \mathbb{R}^{c\times m}$, and a constant $\tau \ge 0$, and asks whether the [[Lipschitz constant]] of the two-layer bias-free ReLU network $f(x) = W^{(2)} \varphi(W^{(1)} x)$ ([[Two-layer bias-free ReLU network]]) is at most $\tau$. This problem is NP-hard.

```quote
Input: Two matrices $M_{1}\in{\mathbb{R}}^{l\times n}$ and $M_{2}\in{\mathbb{R}}^{m\times l}$, and a constant $\ell\geq 0$. [...] Question: Let $f=M_{2}\circ\rho\circ M_{1}$ where $\rho(x)=\max\{0,x\}$ is the ReLU activation function. Is the Lipschitz constant $L(f)\leq\ell$ ? [...] Theorem 2 . Problem 1 is $\mathbf{NP}$-hard.
```

> [!notation]
> - $\tau$ — the threshold in the decision problem: the question asks whether $\mathrm{Lip}(f) \le \tau$; the source writes it with the Greek letter ell, which the wiki reserves for the per-example loss.

## Proof

The source's Theorem 2, proved in Appendix A, reduces the decision problem to quadratic concave minimization on a hypercube by choosing the two weight matrices appropriately (Section 3 and Appendix A). The source states that the exact computation is not achievable in polynomial time assuming that P is not NP.

## Remarks

- The source writes the input dimension as `n`, the hidden width as `l`, the output dimension as `m`, the activation as `\rho`, the weight matrices as `M_1` and `M_2`, and the Lipschitz constant as `L(f)`; this note writes them $d$, $m$, $c$, $\varphi$, $W^{(1)},W^{(2)}$, and $\mathrm{Lip}(f)$.
- The result concerns exact computation of the Lipschitz constant; the source motivates approximation algorithms and does not claim that approximating the constant is NP-hard.
- The statement holds for the two-layer bias-free ReLU network of Problem 1; the source's Definition 2 allows more layers and biases, and the theorem is already true for the two-layer case.
