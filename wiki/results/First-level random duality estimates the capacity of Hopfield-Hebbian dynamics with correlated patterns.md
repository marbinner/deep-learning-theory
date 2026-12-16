---
type: result
summary: "The first level of Random Duality Theory gives an explicit capacity estimate for Hopfield-Hebbian dynamics whose patterns are correlated examples of hidden archetypes."
rigor: heuristic
provenance: published
source: "[[stojnic2026capacity]]"
locator: "Abstract, Sections 1.2 and 2.1, and Section 3.3"
assumes: ["[[Archetype-example correlated binary patterns]]", "[[Archetype retrieval with small error]]", "[[Sequential sign dynamics]]", "[[Proportional loading of archetypes]]"]
independent-of: [initialization, objective]
models: ["[[Hopfield network]]"]
architectures: ["[[Recurrent networks]]"]
review: draft
---

Consider a Hopfield network of $N$ units whose symmetric couplings are built as the sum of outer products of $M$ correlated example patterns for each of $A$ archetypes, with correlation parameter $r$, updated by the sequential sign dynamics, in the proportional loading regime $\alpha = \lim_{N \to \infty} A/N$, where retrieval of an archetype is accepted within a small fraction $\delta$ of errors. On the first lifting level of Random Duality Theory, the source defines an explicit estimate of the critical loading rate as a function of $M$ and $r$. It reports that simulations of the dynamics at $N = 1000$ in the full-rank regime $\alpha M = 2$ agree closely with this estimate over $r \in [0, 1]$ and all $M$, that the estimate approaches the spectral approximation of earlier work at low correlation $r$, and that at $r = 1$ it reduces analytically to the known independent-pattern value of about $0.1379$.

```quote
While such an idealized scenario is now well understood, more practical scenarios with correlated/noisy datasets remaining challenging even for classical statistical mechanics replica approaches. We consider precisely such practical settings where each archetype pattern is replaced with $M$ correlated examples with parameter $r$ governing the quality of correlation. We develop a powerful Random Duality Theory (RDT) based framework to analyze correlated data and already on the first level of RDT lifting obtain capacity characterizations that remarkably well match behavior exhibited through simulated dynamics. Moreover, characterizations explicitly feature correlation parameters $M$ and $r$, which allows to precisely determine their effects on phase-transitioning behavior of the underlying dynamics.
```

## Derivation

The source works in the archetype-example correlated ensemble of [[Archetype-example correlated binary patterns]] and replaces the binary example patterns by Gaussian variables with the same block correlation structure (Section 2 of the source). It writes the retrieval capacity as a large-deviation optimization over states at a small Hamming distance parameter $\delta$ from an archetype, casts it as a random primal-dual optimization, and evaluates the first lifting level of Random Duality Theory to obtain an explicit estimate of the critical loading rate (Sections 2.1 and 3 of the source). The source reduces the first-level estimate to a one-dimensional maximization (Eq. (69) of the source) and evaluates it analytically in the special case $r=1$ (Eqs. (70) to (77)); it compares the resulting estimate with direct simulations at $N = 1000$ and $\alpha M = 2$ (Section 3.3). Setting $r = 1$ with general $M$ reduces the optimization to the independent-pattern expression, giving analytically the value about $0.1379$ (Section 3.4 of the source).

## Remarks

- The first-level estimate is a Random Duality Theory characterization, not a rigorous proof of an exact critical capacity; the source notes that higher lifting levels are not implemented and argues that expected corrections are small because the first and second levels at $r = 1$ differ by about $0.01\%$.
- The source focuses on full-rank data with $\alpha M > 1$; it also notes that spectral predictions are good approximations at low correlation and deviate as correlation increases, while the first-level estimate tracks the simulations.
- The retrieval target is an archetype hidden inside its examples, not one of the stored example patterns, so the result differs from capacities for retrieving individual stored patterns.
