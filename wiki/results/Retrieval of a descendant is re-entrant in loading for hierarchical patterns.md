---
type: result
summary: "Retrieval of a descendant from an imperfect initial state is absent at low loading, restored at intermediate loading and lost again at higher loading for hierarchical patterns with nonmonotonic transfer."
rigor: heuristic
provenance: published
source: "[[callegaris2026dmft]]"
locator: "Abstract and Sections IV.1 and IV.3"
assumes: ["[[Hierarchically correlated binary patterns]]", "[[Parallel nonmonotonic transfer dynamics]]", "[[Thermodynamic limit at fixed loading]]", "[[Imperfect binary initial state]]", "[[Descendant retrieval by contrast criterion]]"]
independent-of: [objective]
models: ["[[Hopfield network]]"]
architectures: ["[[Recurrent networks]]"]
review: draft
---

Consider a block-correlated associative memory storing hierarchically correlated binary patterns with block size $s$ and correlation $\rho$, updated by parallel dynamics with a nonmonotonic transfer function in the thermodynamic limit at fixed loading $\alpha$, from an imperfect binary initial state with initial target overlap $M^0$. For hierarchical patterns with nonmonotonic transfer, increasing the loading can restore retrieval of a target descendant pattern from an imperfect initial state before further loading prevents it. In the tested case $s=3$, $\rho=0.61$, and small initial overlaps such as $M^0=0.20$, target retrieval occurs only within an intermediate interval of loading rates: below its lower boundary the dynamics reaches the symmetric mixed state, increasing loading first lets the target separate from that state, and further increasing loading causes the same initial state to lose access to target retrieval. The source's dynamical mean-field theory reproduces the retrieval trajectories and basin geometry found in direct simulations, and direct simulations near the lower boundary reveal stationary saddles with one unstable direction separating the mixed and target-retrieval states.

```quote
For hierarchically correlated
patterns with nonmonotonic transfer, increasing the loading can permit
retrieval from an imperfect initial state before further loading prevents it.
DMFT reproduces the retrieval trajectories and basin geometry found in direct
simulations. Near the lower boundary of this re-entrant region, direct
networks reveal stationary saddles separating coexisting mixed and
target-retrieval states.
```

## Derivation

The source derives generating-functional dynamical mean-field theory for blocks of correlated patterns by diagonalizing the block covariance and keeping its eigenvalues in the temporal resolvents of the cross-talk noise covariance and self-feedback coefficients (Sections III and IV of the source). It solves the resulting DMFT equations numerically at $N=16{,}000$, $s=3$ and $\rho=0.61$, with observation time `T=100` and $1.25 \times 10^5$ effective trajectories, and compares them with direct simulations using 16 disorder realizations per initial overlap (with boundary refinements using 64 disorder realizations with eight initial states per realization) of the $N=16{,}000$ networks (Section IV). A target pattern is counted as retrieved only when its readout overlap exceeds the largest other descendant overlap by the source's contrast criterion (Eq. (41)). Edge tracking with bisection of the basin identifies stationary saddles at $\rho=0.61$ and $M^0=0.20$ in three finite networks, and perturbing along the unstable direction switches the outcome between mixed and target retrieval (Section IV.3).

## Remarks

- The source marks the asymptotic dynamics near the upper boundary as unresolved: boundary trajectories remain time dependent over the measured interval, and the finite networks also show lower-overlap spurious states.
- The result is derived from the DMFT equations and simulations for a specific nonmonotonic transfer function and tested parameter values, not as a general theorem for all correlated patterns or all initial overlaps.
- The symmetric mixed state whose competition with target retrieval is analysed in the nonmonotonic dynamics is one of the two mixed states whose coexistence is analysed by [[Two symmetric mixed states coexist in a hierarchical Hopfield network]]; the source's two-state comparison is made under sign dynamics (Section IV.6).
