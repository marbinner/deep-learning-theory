---
type: result
summary: A network with one hidden layer and a continuous sigmoidal activation approximates every continuous function on the unit cube to any accuracy in the supremum norm.
rigor: proved
kind: theorem
provenance: published
source: "[[mukerjee2026approximation]]"
locator: "Theorem 2.3"
assumes: ["[[Two-layer network (definition)]]", "[[Continuous sigmoidal activation]]", "[[Continuous target on a compact set]]"]
independent-of: [data, initialization, objective, algorithm, regime]
shows: ["[[Universal approximation property]]"]
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let the network be a [[Two-layer network (definition)]] with $m$ hidden units, and let its activation $\varphi$ be [[Continuous sigmoidal activation|continuous and sigmoidal]]. Let the target $f^\star$ be [[Continuous target on a compact set|continuous on the compact set]] $\mathcal{K} = [0,1]^d$. Then for every accuracy $\varepsilon > 0$ there are a width $m$, weights $w_j \in \mathbb{R}^d$, offsets $b_j \in \mathbb{R}$ and output weights $a_j \in \mathbb{R}$ such that

$$f_m(x) = \sum_{j=1}^{m} a_j\,\varphi(w_j^\top x + b_j)$$

satisfies $\lvert f_m(x) - f^\star(x) \rvert \leq \varepsilon$ for every $x \in [0,1]^d$.

```quote
Theorem 2.3 ( Cybenko, (1989) , Theorem 2) . Let $\sigma:\mathbb{R}\to\mathbb{R}$ be a continuous sigmoidal function and $f:[0,1]^{d}\to\mathbb{R}$ be continuous. Then given any $\epsilon>0$, there exists a $1$-layer neural network $F$ such that

$$\|F-f\|_{\infty,\,[0,1]^{d}}\leq\epsilon.$$
```

> [!notation]
> - $\varepsilon$ — the accuracy of the approximation.
> - $\nu$ — the finite signed Borel measure that the proof's Hahn–Banach argument produces.

## Proof

The survey proves this as Theorem 2.3, following the original argument of Cybenko. If the one-layer networks were not dense, their closure would be a proper closed subspace of the continuous functions, and the Hahn–Banach theorem would give a nonzero bounded linear functional vanishing on it. The Riesz representation theorem turns that functional into a finite signed Borel measure $\nu$ with $\int \varphi(w^\top x + b) \, \mathrm{d}\nu(x) = 0$ for every $w$ and $b$. Because $\varphi$ is sigmoidal, scaling the argument to $\pm \infty$ shows that $\nu$ vanishes on every open and every closed half-space, and the Fourier transform of $\nu$ is then zero, so $\nu = 0$, a contradiction.

## Remarks

- The survey calls this a $1$-layer network and counts only hidden layers; this wiki calls the same object a [[Two-layer network (definition)|two-layer network]] because it counts the output layer as well.
- The theorem places no constraint on the number of hidden units or on the size of the weights, and it is an existence statement: the proof chooses them, and does not say how many are needed or whether training finds them.
- It is stated for the unit cube. [[A non-polynomial activation makes a single hidden layer a universal approximator]] replaces the sigmoidal condition by the exact condition that the activation is not a polynomial.
