---
type: result
summary: For the spherical spin glass, no critical value of index at least k lies below the level at which the expected number of such critical values vanishes, so the lowest critical values are ordered in layers by index.
rigor: proved
kind: theorem
provenance: published
source: "[[auffinger2013random]]"
locator: "Theorem 2.15"
assumes: ["[[Spherical spin-glass Hamiltonian]]", "[[The number of spins grows without bound]]"]
independent-of: [data, target, architecture, initialization, algorithm]
shows: ["[[Layered structure of critical values]]"]
review: draft
---

Let $\mathcal{L}_{\Lambda,D}$ be the [[Spherical spin-glass Hamiltonian]] of order $D\ge 3$ in $\Lambda$ spins, let [[The number of spins grows without bound|the number of spins grow without bound]], and for every integer $k\ge 0$ let $E_k$ be the level per spin at which the complexity of index $k$ vanishes, $\mathcal{G}_{k,D}(-E_k)=0$, where $\mathcal{G}_{k,D}$ is the rate function of [[The mean number of critical points of the spherical spin glass grows at an explicit exponential rate]]. The sequence $E_k$ is strictly decreasing and converges to the threshold $E_{\infty}=2\sqrt{(D-1)/D}$. For every $k\ge 0$ and every $\varepsilon>0$, the probability that the Hamiltonian has a critical value of [[Index of a critical point|index]] at least $k$ below the level $-\Lambda(E_k+\varepsilon)$ tends to zero exponentially in $\Lambda$:

$$\limsup_{\Lambda\to\infty}\frac{1}{\Lambda}\log\mathbb{P}\Bigl[\sum_{i\ge k}\mathrm{Crit}_{\Lambda,i}\bigl(-E_k-\varepsilon\bigr)>0\Bigr]<0 .$$

So the lowest critical values above the ground state are local minima up to $-\Lambda E_1$, only local minima and saddles of index $1$ lie in $(-\Lambda E_1,-\Lambda E_2)$, and so on: the critical values are ordered in layers by their index, and the barrier between the lowest local minima grows with $\Lambda$.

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
> - $E_k$ — the level per spin at which the expected number of critical values of index at least $k$ vanishes, for $k\ge 0$.

## Proof

In [[auffinger2013random]], Section 5.2. The probability that such a critical value exists is bounded by its mean number by Markov's inequality, and that mean is $\exp\{\Lambda\mathcal{G}_{k,D}(-E_k-\varepsilon)+o(\Lambda)\}$ by Theorem 2.5. The rate function of index $k$ is strictly increasing below the threshold and vanishes at $-E_k$, so its value at $-E_k-\varepsilon$ is negative, and the exponential tends to zero.

## Remarks

- The source writes the dimension `N` and the order `p`; this wiki writes them with the letters of [[Spherical spin-glass Hamiltonian]].
- The statement gives the layers and the diverging barrier as one picture, as the source does: the barrier between the ground state and the next local minimum is at least the difference between the first layer and the ground state, which grows with the dimension.
- The paper says that the same picture was predicted by physicists for local minima and for critical points of a finite index, and attributes it to the works it cites there; the theorem is its own.
- The statement is about the landscape of a random function. It names no data, target, architecture, initialization or algorithm, because the model has none of them.
