---
type: result
summary: "A bounded (kappa,q)-regular set of diameter scale tau has covering number at most exp(log(2 kappa)) times (2 tau q N^{3/2}/epsilon)^q, giving a bound linear in q in the log covering number."
rigor: proved
kind: theorem
provenance: published
source: "[[zhang2025covering]]"
locator: "Theorem 2.6"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
quantity: ["[[Covering number of a set]]"]
uses: ["[[Regular set]]"]
review: draft
---

Let $V \subseteq \mathbb{R}^N$ be a bounded [[Regular set|$(\kappa,q)$-regular set]] with scale $[V]_N \le \tau$, where $[V]_N$ is the smallest radius such that a rigid motion of $V$ is contained in a cube of that radius. Then for every $\varepsilon \in (0,\operatorname{diam}(V)]$,

$$\log N(V,\varepsilon) \le q \log\left(\frac{2 \tau q N^{3/2}}{\varepsilon}\right) + \log(2\kappa),$$

where $N(V,\varepsilon)$ is the [[Covering number of a set|covering number]] of $V$ by Euclidean balls of radius $\varepsilon$. Equivalently, $\log N(V,\varepsilon) \le q\log(\tau/\varepsilon) + O(q\log N + \log\kappa)$.

```quote
#### Theorem 2.6 .

Let $V\subseteq\R^{N}$ be a $(K,n)$ regular set with $[V]_{N}\leqslant t$. Then for any $\varepsilon\in(0,\diam(V)]$,

$$\log\mathcal{N}(V,\varepsilon)\leqslant n\log\left(\frac{2tnN^{3/2}}{\varepsilon}\right)+\log 2K=n\log(t/\varepsilon)+\mathcal{O}\Bigl(n\log N+\log K\Bigr).$$
```

> [!notation]
> - $[V]_N$ — the smallest radius such that a rigid motion of $V$ lies in a cube of that radius.
> - $\tau$ — an upper bound on the scale $[V]_N$; the source writes it $t$.
> - $N(V,\varepsilon)$ — the covering number of $V$ by Euclidean balls of radius $\varepsilon$.
> - $\operatorname{diam}(V)$ — the diameter of $V$.
> - $\kappa$ — the slice-component bound of the regular set; the source writes it $K$.
> - $q$ — the dimension bound of the regular set; the source writes it $n$.

## Proof

The source proves the bound in Section 2.2 by a slicing argument: it intersects $V$ with generic affine subspaces of decreasing codimension, starting from codimension $q$ where the slice is a finite set of at most $\kappa$ points, and bounds the covering number inductively using an $\varepsilon$-regular system of hyperplanes. The regularity conditions of [[Regular set]] guarantee that almost every slice behaves as required, and the argument yields the displayed constant. The dependence on $\varepsilon$ is asymptotically tight as $\varepsilon\to0$: for a smooth $q$-dimensional variety the covering number is at least of order $\varepsilon^{-q}$ (Section 2.1 of the source).

## Remarks

- The bound is for covering numbers at scale $\varepsilon$ and is stated for any bounded regular set; the source applies it to algebraic varieties, images of polynomial maps, low-rank tensors, polynomial optimization and generalization bounds for rational and ReLU networks (Section 3).
- The exponents and constants are not claimed optimal in $N$ and $\kappa$; the source leaves open whether the $N^{3/2}$ dependence can be improved to $N$ for varieties with $q\ll N$ (Conjecture 2.8 and discussion after Theorem 2.6).
- In the survey [[marchetti2025algebra]] Section 4.1, the dimension and degree of a neuromanifold are used to bound its covering number and thereby relate expressivity to sample complexity; this theorem supplies the general covering bound behind that discussion.
