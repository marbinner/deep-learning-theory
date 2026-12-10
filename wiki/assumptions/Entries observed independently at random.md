---
type: assumption
summary: Each entry of a symmetric target is observed independently with the same probability, and the two entries of a symmetric pair are observed together.
axis: data
source: "[[ge2016matrix]]"
locator: "Section 1.1"
review: draft
---

For a symmetric target of side $D$, each entry is observed independently with probability $\rho$, and the entries $(i,j)$ and $(j,i)$ are observed together or not at all. The set of observed entries is $\mathcal{I} \subseteq [D] \times [D]$, and its size is about $\rho D^2$ with high probability.

```quote
Assume the target matrix $M$ is symmetric and each entry of $M$ is observed with probability $p$ independently [...] The entries $(i,j)$ and $(j,i)$ are the same. With probability $p$ we observe both entries and otherwise we observe neither.
```

> [!notation]
> - $\rho$ — the probability that an entry of the target is observed.
> - $\mathcal{I}$ — the set of observed entries of the target.
> - $D$ — the side length of the matrix being recovered.

## Remarks

- The condition says nothing about how large $\rho$ is. The theorem that uses it needs $\rho$ above a bound that grows with the incoherence and condition-number parameters, which is [[Observation probability at least a polynomial multiple of log squared over the dimension|a condition of its own]].
- The source writes the observation probability as `p`; this note writes $\rho$, because $p$ is the wiki's symbol for the number of parameters.
- The condition is on the observations alone. The theorem that uses it also needs the target to be incoherent, which is a condition on the target and a note of its own.
- The paper extends the conclusion to noisy observations, where the observed value is the entry plus noise; the condition here is the noiseless one.
