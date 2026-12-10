---
type: definition
kind: object
axis: [architecture, algorithm]
summary: A recurrent network of binary units whose state descends the energy of a Hopfield Hamiltonian built from stored memory patterns, so that a partial cue settles into a stored pattern.
source: "[[krotov2016dense]]"
locator: "Section 2, Eq. (1)"
implies: ["[[Dense associative memory]]"]
review: draft
---

A **Hopfield network** is a recurrent network of $d$ units whose state is a vector $s \in \{-1,+1\}^d$, together with $P$ stored memory patterns $\xi_\mu \in \{-1,+1\}^d$ and the energy

$$E(s) = -\frac{1}{2}\, s^\top T s, \qquad T = \sum_{\mu=1}^{P} \xi_\mu \xi_\mu^\top .$$

The weight matrix $T$ is the sum of the outer products of the memories, so that each memory adds its own contribution to the energy of a configuration. A configuration is updated asynchronously, one unit at a time, and the update gives the unit the value that lowers the energy of the whole configuration. A query that resembles one of the stored patterns is then driven towards it, which is what makes the network an associative memory.

```quote
The standard model of associative memory [1] uses a system of $N$ binary neurons, with values $\pm 1$. A configuration of all the neurons is denoted by a vector $\sigma_{i}$. The model stores $K$ memories, denoted by $\xi^{\mu}_{i}$, which for the moment are also assumed to be binary. The model is defined by an energy function, which is given by [...] and a dynamical update rule that decreases the energy at every update.
```

> [!notation]
> - $s$ — the state of the network: the vector of the values of all its units.
> - $T$ — the weight matrix of the network: the sum of the outer products of the stored memory patterns.
> - $\xi_\mu$ — a stored memory pattern: a vector in $\{-1,+1\}^d$ that the network is to retrieve.
> - $P$ — the number of stored memory patterns.
> - $E$ — the energy of a configuration of the network.
> - $\mu$ — an index over the stored patterns.

## Remarks

- The source writes `N` for the number of units, `σ_i` for the state, `ξ^μ_i` for a memory and `K` for the number of memories; this note writes $d$, $s$, $\xi_\mu$ and $P$, using the wiki's $d$ for the input dimension, which here is also the number of units, and avoiding $\sigma$, which is a standard deviation throughout the wiki, and $K$, which is a kernel.
- The source states the update through the difference of the energies of the two values of the unit, Eq. (4) of [[krotov2016dense]]; the source notes that this energy-based rule differs from the rule based on the local field by the self-coupling terms. The energy decreases at every update, and the state space is finite, so the dynamics ends at a configuration that no update lowers, and the network computes by descent on $E$.
- The quadratic energy above is the case of a dense associative memory in which the interaction function is the square, with the same state and memories.
- The network is given, not trained: the memories are its weights and the definition fixes them. How many random memories it can hold before they interfere is the [[Storage capacity of an associative memory]].
