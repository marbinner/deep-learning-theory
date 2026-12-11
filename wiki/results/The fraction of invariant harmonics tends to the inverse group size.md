---
type: result
summary: "The fraction of degree-k spherical harmonics invariant under a permutation group tends to the inverse group size as k grows, so the asymptotic sample-complexity gain of an invariant kernel is the group size."
rigor: proved
kind: proposition
provenance: published
source: "[[bietti2021sample]]"
locator: "Section 4 and Corollary 8"
assumes: ["[[Group-invariant target]]"]
independent-of: [initialization]
about: ["[[Sample complexity of invariance]]"]
models: ["[[Kernel ridge regression]]"]
review: draft
---

Let $G$ be a subgroup of the permutations of $d$ coordinates acting on the sphere $\mathbb{S}^{d-1}$, and $\gamma_d(k)$ the fraction of degree-$k$ spherical harmonics that are $G$-invariant. For every $\tau \neq \mathrm{Id}$ in $G$, the coefficient $\gamma_{d,\tau}(k) = \mathbb{E}_x[P_{d,k}(\langle \tau \cdot x, x \rangle)]$ decays as $k \to \infty$ at a rate governed by the cycle structure and the eigenvalues of the matrix of $\tau$ (Proposition 6, Corollary 7 of the source), and hence

$$\gamma_d(k) \to \frac{1}{|G|},$$

with an explicit upper bound $\gamma_d(k) \leq \frac{\zeta(G,s)}{|G|} + O(k^{-d + \max\{s,\, d/2+6\}})$ for every $s \in [d-1]$, where $\zeta(G,s)$ counts the elements of $G$ with more than $s$ cycles (Corollary 8). The asymptotic gain of an invariant kernel is therefore the group size, $\nu_0 = 1/|G|$, and the rate at which it is reached is set by the spectral properties of the permutations in $G$. Examples: the cyclic translation group on $d$ points gains $d$; a block-cyclic group with blocks of size $s$ in $d = sr$ points (with $r,s\geq 5$) gains $s^r$, which can be exponential in $d$ when $s$ is small, but converges slowly at the rate $\beta = s/2 - 1$; the full symmetric group gains up to $d!$.

> [!notation]
> - $G$ — the group of transformations: a subgroup of the permutations of the $d$ coordinates of the sphere.
> - $\gamma_d(k)$ — the fraction of degree-$k$ spherical harmonics that are $G$-invariant; the same fraction computed for one transformation $\tau$ decays as $k \to \infty$ for every $\tau \neq \mathrm{Id}$.
> - $\zeta(G,s)$ — the number of elements of $G$ with more than $s$ cycles.
> - $s$ — the cycle-count threshold of the upper bound, $s \in [d-1]$.
> - $\nu_0$ — the asymptotic value of $\gamma_d(k)$: $1/|G|$.
> - $\nu_d(\ell)$ — the tail of the invariant fractions: $\nu_d(\ell) = \sup_{k \geq \ell} \gamma_d(k)$.
> - $P_{d,k}$ — the Legendre polynomial of degree $k$ in $d$ dimensions, normalized by $P_{d,k}(1)=1$.
> - $\tau$ — a permutation of the coordinates of the sphere.
> - $\mathrm{Id}$ — the identity permutation.
> - $r$ — the block count of a block-cyclic group: $d = sr$ coordinates in blocks of size $s$.
> - $\beta$ — the rate at which $\gamma_d(k)$ approaches its limit $1/|G|$.
> - $c(\tau)$ — the number of cycles of the permutation $\tau$.

```quote
Denoting $\gamma_{d,\sigma}(k):=\mathbb{E}_{x}\left[P_{d,k}(\langle\sigma\cdot x,x\rangle)\right]$, we will show that $\gamma_{d,\sigma}(k)$ vanishes for large $k$ for any $\sigma$ that is not the identity. This implies that $\gamma_{d}(k)$ converges to $1/|G|$, since we trivially have $\gamma_{d,Id}(k)=P_{d,k}(1)=1$. [...] Let $G$ be a subset of ${\mathcal{S}}_{d}$ and define $\zeta(G,s):=\left|\{\sigma\in G\;:\;c(\sigma)>s\}\right|$ for $s\in[d-1]$. Then, for any $s$, we have [...] $$\gamma_{d}(k)\leq\frac{\zeta(G,s)}{|G|}+O\left(k^{-d+\max\{s,\;d/2+6\}}\right)~,$$ [...] Overall, these examples show that the size of the group determines the best possible improvement in sample complexity, while the spectral properties of its permutations dictate how quickly we may achieve these gains.
```

## Remarks

- The proposition is about a set $G$ of permutations of the $d$ coordinates of the sphere, not a general group; the source treats the general case of a smooth compact Lie group acting on a manifold separately, and [[tahmasebi2023exact]] gives its exact dimension count for that case.
- The decay rate of $\gamma_{d,\tau}$ depends on the multiplicity of the eigenvalues $\pm 1$ of the permutation matrix and on the number of cycles $c(\tau)$; the full symmetric group is the slow-converging case: its bound at $s=d-1$ of Example 11, where the permutations with fewest fixed points dominate, converges at the rate $\beta=-1$ of Corollary 8.
- The result is the mechanism behind [[An invariant kernel acts on more samples than its training set]]: the factor $\nu_d(\ell_n)$ of that theorem converges to $1/|G|$, and the size of the group sets the best possible gain while the spectrum sets how fast it arrives.
- [[Exact invariance in distribution]] and [[Group-invariant target]] are conditions of different kinds; this proposition is a computation about the representation of the permutation group on the sphere, not an assumption on a learning problem.