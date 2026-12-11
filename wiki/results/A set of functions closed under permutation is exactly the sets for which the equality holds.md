---
type: result
summary: Two algorithms have the same number of functions of a subset on which they reach a given performance exactly when the subset is closed under permutation and the distribution on it is uniform.
rigor: proved
kind: theorem
provenance: published
source: "[[igel2003recent]]"
locator: "Theorem 2.2, proved in reference [8] of the source"
assumes: ["[[Uniform distribution over all functions of a finite search space]]"]
independent-of: [target, architecture, initialization, objective, algorithm, regime]
about: ["[[No free lunch theorems]]"]
uses: ["[[Observed-value sequence]]", "[[Performance measure (search)]]", "[[Function of a finite search space closed under permutation]]"]
review: draft
---

Let $\mathcal{X}$ be a finite search space, $\mathcal{Y}$ a finite set of cost values and $F$ a subset of all functions from $\mathcal{X}$ to $\mathcal{Y}$, with the distribution over the objective functions uniform on $F$. For any two [[Black-box search algorithm|search algorithms]] $A$ and $B_1$, any value $k$, any number of evaluations $m \le |\mathcal{X}|$ and any [[Performance measure (search)|performance measure]] $c$,

$$\sum_{f\in F}\delta\bigl(k, c(Y(f,m,A))\bigr) = \sum_{f\in F}\delta\bigl(k, c(Y(f,m,B_1))\bigr)$$

if and only if $F$ is [[Function of a finite search space closed under permutation|closed under permutation]]. Here $\delta$ is the Kronecker function, which is $1$ when its two arguments are equal and $0$ otherwise. The condition is necessary and sufficient for a distribution that is uniform on $F$: among such distributions it characterizes exactly the subsets over which the equality survives. For a distribution that is not uniform on all of $\mathcal{F}$ see Theorem 6.1 of the source.

> [!notation]
> - $\delta$ — the Kronecker function: $\delta(i,j) = 1$ if $i = j$ and $0$ otherwise.

```quote
For any two algorithms $a$ and $b$, any $k\in\mathbbm{R}$, any
$m\in\{1,\dots,|\mathcal{X}|\}$, and any performance measure $c$
$$\sum_{f\in F}\delta(k,c(Y(f,m,a)))=\sum_{f\in F}\delta(k,c(Y(f,m,b)))$$
iff $F$ is c.u.p.
```

## Remarks

- The two algorithms are written $A$ and $B_1$; the source writes `$a$` and `$b$`, and $B_1$ stands for its `b` because $B$ is the batch size in this wiki.
- The sum over $f \in F$ averages uniformly over $F$, so the theorem says that the equality holds on a subset exactly when the subset is closed under permutation and the distribution on it is uniform, which [[igel2003recent]] states as part of its condition (lines 59-63 and 263-268). [[Averaged over all functions of a finite search space, every algorithm has the same performance distribution]] is the case $F = \mathcal{F}$, which is closed under permutation.
- The characterization is in terms of the [[Function of a finite search space closed under permutation|permutation orbits]] of the functions: the source's Lemma 1 shows that a closed-under-permutation subset is uniquely a union of disjoint histogram classes, each a permutation orbit.
- [[igel2003recent]] shows that under a non-uniform distribution over all functions the equality holds exactly when the distribution is constant on each histogram class, a condition of measure zero among distributions (Theorem 6.1).