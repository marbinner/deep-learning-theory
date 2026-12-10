---
type: result
summary: A deep ReLU network computes a function of the iterated tent map that every shallow network of at most M layers and bounded size stays at least 1/64 away from in L1 on the cube.
rigor: proved
kind: theorem
provenance: published
source: "[[mukerjee2026approximation]]"
locator: "Theorem 2.7, Theorem 1.1 of Telgarsky (2016)"
independent-of: [data, initialization, objective, algorithm, regime]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Approximation theory]]"]
review: draft
---

Fix integers $M \ge 1$ and $d \ge 1$. Let $\mathcal{C}$ be the collection of all feedforward networks $F:\mathbb{R}^{d}\to\mathbb{R}$ with $(T, A, P)$-semi-algebraic activations, at most $M$ layers and at most $2^M / (T A P)$ nodes. Then there is a ReLU network — with $2M^3 + 8$ layers, $3M^3 + 12$ total nodes and $d + 4$ distinct parameters — whose function $\widehat{f}$ every network $F \in \mathcal{C}$ stays away from:

$$\inf_{F \in \mathcal{C}} \int_{[0,1]^d} |F(x) - \widehat{f}(x)| \, \mathrm{d}x \geq \frac{1}{64}.$$

The separating function is essentially the $M^3 + 4$-fold composition of the tent function with itself, which depends on a single coordinate of the input and has $2^{M^3+4} + 1$ oscillations; a shallow network of the stated size computes a function with strictly fewer oscillations.

```quote
Fix integers $k\geq 1$ and $d\geq 1$. Let $\mathcal{C}$ be the collection of all feedforward neural networks $F:\mathbb{R}^{d}\to\mathbb{R}$ with $(t,\alpha,\beta)$-semi-algebraic activations, at most $k$ layers and at most $2^{k}/(t\alpha\beta)$ nodes. Then, there exists a ReLU neural network $f:\mathbb{R}^{d}\to\mathbb{R}$ with $2k^{3}+8$ layers, $3k^{3}+12$ total nodes, $d+4$ distinct parameters, such that

$$\inf_{F\in\mathcal{C}}\int_{[0,1]^{d}}|F(x)-f(x)|\,dx\geq\frac{1}{64}.$$
```

> [!notation]
> - $\mathcal{C}$ — the collection of shallow networks the theorem separates from: those with $(T, A, P)$-semi-algebraic activations, at most $M$ layers and at most $2^M / (T A P)$ nodes.
> - $F$ — a network of the collection $\mathcal{C}$, the shallow competitor of the deep one.
> - $\widehat{f}$ — the function of the deep ReLU network the theorem constructs, the target of the separation: essentially the $M^3 + 4$-fold composition of the tent function, of one coordinate of the input. The source writes it as `f`; the wiki reserves $f$ for the function a model computes, so this note writes it as $\widehat{f}$.
> - $T$, $A$, $P$ — the parameters of the semi-algebraic gate: $T$ polynomial inequalities of degree at most $A$ partition the input space, and on each piece the gate is a polynomial of degree at most $P$. The source writes them as `t`, `alpha`, `beta`; $P$ is written for `beta` here because $B$ is the batch size in this wiki.
> - $M$ — the layer bound of the shallow class: its networks have at most $M$ layers and at most $2^M / (T A P)$ nodes. The source writes it as `k`; the wiki uses $k$ as an index and $K$ for a kernel, so the statement writes it as $M$.
> - $\tau$ — the tent function, the source's $\tau$: it rises linearly from $0$ to $1$ on $[0, 1/2]$, falls back to $0$ on $(1/2, 1]$ and is $0$ elsewhere; $\tau^{[j]}$ is its $j$-fold composition.

## Proof

The survey states this as Theorem 2.7 and attributes it to Theorem 1.1 of Telgarsky (2016); the survey does not reproduce the proof. Its account is that the separating function is essentially $\tau^{[M^3+4]}$, the $M^3 + 4$-fold composition of the tent function, which a deep ReLU network computes exactly with $O(M^3)$ nodes and $d + 4$ distinct parameters, and that any function computed by a semi-algebraic network with at most $M$ layers and size at most $2^M / (T A P)$ has strictly fewer oscillations than $\tau^{[M^3+4]}$ has (the source's Lemma 3.2), which bounds its $L_1$ distance to $\widehat{f}$ from below.

## Remarks

- The source states the theorem for integers $k \ge 1$ and $d \ge 1$; the statement above writes its $k$ as $M$ for the reason in the notation block.
- The lower bound holds for every network in the class $\mathcal{C}$, so it covers any shallow architecture whose activation is a semi-algebraic gate — ReLU, Leaky-ReLU, max gates, indicators of half-spaces and piecewise polynomial activations among them — and not only ReLU. Remark 2.4 of the survey says the bound also holds when certain convolutional networks or boosted decision trees are included in the class.
- The separating function depends on a single coordinate of the input (the survey's footnote): the separation comes from hierarchical composition, not from high-dimensional geometry.
- This is a representation statement. It says that no shallow network of the stated size is close to $\widehat{f}$ in $L_1$; it says nothing about what training would find, and the deep network that computes $\widehat{f}$ exists with its weights chosen after the target.
- The survey states the theorem with the constant $1/64$ under the locator "Theorem 1.1 of Telgarsky (2016)"; the survey does not say whether its own constant differs from the source's.
