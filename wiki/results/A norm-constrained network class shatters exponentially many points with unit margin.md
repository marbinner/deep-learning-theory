---
type: result
summary: The $2^d$ points of the hypercube can be shattered with unit margin by a ReLU network of any depth at least two whose layer-wise group norm is at most a bound of order the number of points to a power below one.
rigor: proved
kind: theorem
provenance: published
source: "[[neyshabur2015norm]]"
locator: "Theorem 3"
architectures: ["[[Multilayer perceptron]]"]
assumes: ["[[Binary labels in plus or minus one]]"]
independent-of: [initialization, algorithm, regime]
uses: ["[[Rademacher complexity (definition)]]"]
about: ["[[Margin theory]]"]
review: draft
---

Let the points of the hypercube $\{\pm 1\}^d$ be the input set, and let $n = 2^d$ be their number. Fix a depth $L \ge 2$, a width $m$, exponents $1 \le \mathsf{p}, \mathsf{q}$ with $1/\mathsf{p}^\star + 1/\mathsf{p} = 1$, and a bound $C$ on the layer-wise group norm $\varpi_{\mathsf{p},\mathsf{q}}$ of the weights. Then every labelling of the $n$ points by $\pm 1$ is computed by a ReLU network of that depth and width at most whose layer-wise group norm is at most

$$C \le d^{1/\mathsf{p}} n^{1/\mathsf{p} + 1/\mathsf{q}} m^{-(L-2)[1/\mathsf{p}^\star - 1/\mathsf{q}]_+}$$

with unit margin: the product of the label of an input and the network's output on it is at least one for all $n$ of them. A set of points is realized with unit margin by a class when every one of its labellings is computed by one of the class's functions with all these products at least one.

```quote
For any $p,q\geq 1$ (and $1/p^{*}+1/p=1$) and any depth $d\geq 2$, the $m=2^{D}$ points $\{\pm 1\}^{D}$ can be shattered with unit margin by $\mathcal{N}^{d,H}_{\gamma_{p,q}\leq\gamma}$ with: [...] In particular, we see that in this regime we can shatter an arbitrarily large number of points with arbitrarily low $\gamma$ by using enough hidden units, and so the capacity of $\mathcal{N}^{d}_{p,q}$ is indeed infinite and it cannot ensure any generalization.
```

> [!notation]
> - $\varpi_{\mathsf{p},\mathsf{q}}$ — the layer-wise group norm of the weights of a layered network: the product over the layers of the $(\mathsf{p},\mathsf{q})$-norm of each layer's weight matrix. The source writes this norm with the letter `$\gamma$` for its bound too, which this wiki uses for a margin threshold, so this note writes the bound $C$.
> - $C$ — the upper bound on the layer-wise group norm of the network.
> - $\mathsf{p}$, $\mathsf{q}$ — the exponents of the two norms of these group norms. The source writes them as upright `p` and `q`; this note writes them upright, and distinct from the wiki's $p$, the number of trainable parameters.
> - $[a]_+$ — the positive part of $a$: $\max(a, 0)$.
> - $\mathsf{p}^\star$ — the conjugate exponent of $\mathsf{p}$: $1/\mathsf{p}^\star + 1/\mathsf{p} = 1$.

## Proof

In the source, the construction takes one first-layer unit per point, each with a weight vector of $\pm 1$ entries that is positive on that point and negative on the others, and one output unit whose weights are the signs of the labelling. Its layer-wise group norm is at most $d^{1/\mathsf{p}} n^{1/\mathsf{p} + 1/\mathsf{q}}$; for a depth larger than two, the source adds layers with one unit each, joined by a weight one, which change neither the function nor the norm. For $1/\mathsf{p} + 1/\mathsf{q} < 1$ the source replaces the output unit by $m$ copies of it with an averaging unit on top, which reduces the norm by a factor $m^{1/\mathsf{q} - 1/\mathsf{p}^\star}$ per extra depth.

## Remarks

- The theorem says what the class can do, and nothing about what an algorithm finds: it exhibits one network per labelling and does not say that training reaches one.
- With the layer-wise group norm the norm bound needed grows like $\sqrt{n}$, up to logarithmic factors: the sample complexity of the class is at least $\tilde\Omega(\sqrt{C})$ for every depth and every $\mathsf{p}, \mathsf{q}$, a polynomial dependence on the norm bound (Section 3.2 of the source). With the overall group norm, the $\ell_{\mathsf{q}}$ norm over the units of the $\ell_{\mathsf{p}}$ norm of the weights entering each unit, the same construction gives a sample complexity of at least $\Omega(C^{L/2}/\log C)$, which depends exponentially on the depth.
- When $1/\mathsf{p} + 1/\mathsf{q} < 1$ and $L \ge 3$ the source reads the theorem as saying that the capacity of the class is infinite: an arbitrarily large number of points can be shattered with arbitrarily low $C$ by using enough hidden units. This is the case in which the width factor of [[A group-norm bound controls the Rademacher complexity of a ReLU network class]] does not disappear.
- The points shattered have norm $\sqrt d$, so they are not in the unit ball: the source states the theorem for the hypercube and not for inputs of norm at most one. The input set is the hypercube $\{\pm 1\}^d$, which the wiki states no condition for; the data part is therefore left unrecorded, as is the objective, which the source leaves as the loss of binary classification with a margin.
- The source writes the bound with `d` for the depth, `D` for the input dimension, `H` for the width and `m` for the number of examples; this note writes $L$ for the depth, $n$ for the number of points shattered and $m$ for the width, the wiki's symbol for it.