---
type: assumption
summary: The initial state is obtained by independently flipping each bit of a target pattern with a probability set by a mean initial target overlap that is strictly less than one.
axis: initialization
models: ["[[Hopfield network]]"]
source: "[[callegaris2026dmft]]"
locator: "Section II, Eq. (11)"
review: draft
---

The **imperfect binary initial state** for the retrieval of a target pattern $\xi^{1,1}$ is obtained by independently flipping each bit of that pattern with probability $(1 - M^0)/2$, so that

$$\mathbb{P}\bigl(\varepsilon_i^0 \mid \xi_i^{1,1}\bigr) = \frac{1 + M^0 \varepsilon_i^0 \xi_i^{1,1}}{2},$$

where $\varepsilon_i^0 \in \{-1, +1\}$ is the initial binary state of neuron $i$ and $M^0 \in [0, 1]$ is the expected initial target overlap. An imperfect initial state has $M^0 < 1$.

> [!notation]
> - $N$ — the number of neurons of the network.
> - $\tau$ — the discrete time step of the dynamics.
> - $\varepsilon_i(\tau)$ — the binary state of neuron $i$ of the network at time $\tau$; $\varepsilon_i^0 = \varepsilon_i(0)$ is the prescribed initial binary state.
> - $\xi^{1,1}$ — the target pattern, the first descendant of the first block; $\xi_i^{1,1}$ is its $i$th component.
> - $M^0$ — the mean initial target overlap between the initial state and the target pattern, $0 \le M^0 \le 1$.

```quote
We prepare the initial state by independently flipping each bit of the target pattern $\xi^{1,1}$ with probability $(1-M^{0})/2$, so that

$$P_{0}(\sigma_{i}^{0}\mid\bm{\xi}_{i}^{1})=\frac{1+M^{0}\sigma_{i}^{0}\xi_{i}^{1,1}}{2},$$ (11)

where $M^{0}=\mathbb{E}_{\bm{\sigma}^{0}}[M_{1}(0)]$ is the mean initial target overlap at fixed patterns.
```

## Remarks

- The source writes the initial binary state as `\sigma_i^0` and the initial-state probability as `P_0`; here the initial binary state is $\varepsilon_i^0$ and the probability is the wiki's $\mathbb{P}$.
- The initial state is therefore a binary configuration at an expected Hamming distance set by $M^0$ from the target pattern; $M^0 = 1$ is the target itself and $M^0 = 0$ is an unbiased random binary state.
- This initialization is specified separately from the dynamical update rule of [[Parallel nonmonotonic transfer dynamics]].
