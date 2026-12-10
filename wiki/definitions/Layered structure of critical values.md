---
type: definition
kind: property
summary: The property of a random landscape that its critical values of an index that does not grow with the dimension lie in a band, ordered there in layers by their index.
source: "[[auffinger2013random]]"
locator: "Theorem 2.14, Theorem 2.15, and the paragraph that follows them"
review: draft
---

A random function on a sphere of growing dimension $\Lambda$ has a **layered structure of critical values** if there are levels $E_0>E_1>\dots>E_{\infty}$, per spin, with $E_k\to E_{\infty}$, such that with probability tending to one

- no critical value of an index that does not grow with $\Lambda$ lies above $-\Lambda E_{\infty}$, so that every critical value of an index that does not grow lies in the band $(-\Lambda E_0,-\Lambda E_{\infty})$; and
- no critical value of [[Index of a critical point|index]] at least $k$ lies below $-\Lambda E_k$, so that in the layer $(-\Lambda E_k,-\Lambda E_{k+1})$ there are only critical values of index at most $k$.

The lowest critical values above the ground state are therefore local minima up to $-\Lambda E_1$, then local minima and saddles of index $1$ up to $-\Lambda E_2$, and so on, and the lowest band of all contains only local minima.

```quote
Theorem 2.15 describes an interesting layered structure for the
lowest critical values of the Hamiltonian $H_{N,p}$. It says that the
lowest critical values above the ground state energy (asymptotically
$-NE_{0}(p)$) are (with an overwhelming probability again) only local
minima, this being true up to the value $-NE_{1}(p)$, and that in a layer
above, $(-NE_{1}(p),-NE_{2}(p))$, one finds only critical values with index 0
(local minima) or saddle point with index 1, and above this layer one
finds only critical values with index 0,1 or 2, etc.
This picture was already predicted by physicists for minima [CS95], [CLR03] and for
critical points of finite indices [KL96]. In particular, this says
that the energy barrier to cross when starting from the ground state in
order to reach another local minima diverges with $N$, since it is bounded
below by the energy difference between an index-one saddle point and the
ground state, i.e. by $N(E_{0}(p)-E_{1}(p))$.
```

> [!notation]
> - $\Lambda$ — the dimension of the sphere on which the random function is defined.
> - $E_k$ — the level per spin at which the expected number of critical values of index at least $k$ vanishes, for $k\ge 0$.
> - $E_{\infty}$ — the threshold energy per spin, the limit of $E_k$ as $k$ grows: above it every critical value has an index that grows with the dimension.

## Remarks

- The source writes the dimension `N` and the order `p`; this wiki writes them with the letters of [[Spherical spin-glass Hamiltonian]].
- The property is a statement about the probability of finding *any* critical value in a region, not about how many there are: it follows from the mean number by Markov's inequality, and the source says that it does not control the second moment ([[auffinger2013random]], Remark 2.16).
- The diverging barrier between the lowest minima is part of the property as the source states it: the level that separates a local minimum from the next one is bounded below by the difference between the first layer and the ground state, which grows with the dimension.
