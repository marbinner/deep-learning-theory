---
type: result
summary: "Two symmetric mixed states are both stable over a region of the retrieval phase of a Hopfield network storing two-stage hierarchical binary patterns."
rigor: heuristic
provenance: published
source: "[[toya2000bistability]]"
locator: "Abstract and Section IV"
assumes: ["[[Hierarchically correlated binary patterns]]", "[[Synchronous sign updates]]", "[[Thermodynamic limit at fixed loading]]"]
independent-of: [target, initialization, objective]
models: ["[[Hopfield network]]"]
architectures: ["[[Recurrent networks]]"]
review: draft
---

Consider a Hopfield network of $N$ neurons updated by synchronous sign updates with Hebbian couplings of the stored patterns, storing hierarchically correlated binary patterns with $\alpha N$ clusters of $s$ descendants each and correlation strength $\rho$, in the thermodynamic limit at fixed loading $\alpha$ and block size $s$. In the retrieval phase there is a region of loading rates and correlations in which two symmetric mixed states, each having equal overlaps with all descendants of a single cluster, are both stable equilibrium states of the network. The source's order-parameter analysis shows that this bistable region forms a triangular coexistence region for $s=3$ and $s=5$ and deduces that it exists for arbitrary $s$, and direct simulations at finite $N$ confirm the coexistence through hysteresis. The source interprets the coexistence as a first-order transition between the two mixed states in the ferromagnetic phase.

```quote
We will show that symmetric mixed states
(hereafter, mixed states) are bi-stable on the associative
memory model storing the hierarchical patterns in a region of the ferromagnetic
phase. This means that the first-order transition occurs in this
ferromagnetic phase. We treat these contents with a statistical
mechanical method (SCSNA) and by computer simulation.
```

## Derivation

The source extends the self-consistent signal-to-noise analysis to structured patterns (its Section III) and writes the order-parameter equations for the overlaps of a condensed cluster with its $s$ descendants (Eqs. (42) to (45) of the source). It solves these equations numerically for $s=3$ and $s=5$, finds the region where two symmetric mixed states, one of them close to the majority pattern of the cluster and the other a new mixed state, both satisfy the equations, and compares their free energies under the equilibrium statistical mechanics of the energy function (Section IV of the source). In the bistable region the free energies cross at a threshold, so the transition between the two mixed states is first order. Direct simulations at $N=10{,}000$ follow the two branches under increasing and decreasing loading and show hysteresis, confirming the coexistence in the sampled parameter region; simulations at $N=40{,}000$ vary the initial overlap and converge to the two mixed states and the retrieval pattern in order of increasing initial overlap.

## Remarks

- The source's analysis assumes the stability of equilibrium states and applies the Maxwell rule to omit the response terms of its order-parameter equations; the conclusion is a heuristic statistical-mechanical derivation supported by simulations, not a rigorous theorem.
- The source also finds bistability in a model where only the condensed cluster is stored hierarchically and the remaining patterns are independent, but not in a spin-glass-type model where the uncondensed patterns contribute random couplings (Section V of the source).
- This result concerns the coexistence of mixed states in the retrieval phase; it does not determine how an initial state selects a single descendant pattern, a question taken up by [[Retrieval of a descendant is re-entrant in loading for hierarchical patterns]].
