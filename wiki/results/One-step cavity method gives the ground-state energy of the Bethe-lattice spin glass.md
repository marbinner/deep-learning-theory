---
type: result
summary: "The full one-step replica-symmetry-breaking cavity equations predict a ground-state energy density of about -1.2717 for the three-coordinated ±J Bethe-lattice Ising spin glass."
rigor: heuristic
provenance: published
source: "[[mezard2003cavity]]"
locator: "Section IV.6.2"
assumes: ["[[Bethe-lattice spin glass with connectivity three]]", "[[One-step replica symmetry breaking postulates]]"]
independent-of: [target, initialization, algorithm]
shows: []
quantity: ["[[Ground state energy density]]"]
uses: ["[[Ground state energy density]]"]
models: []
architectures: []
review: draft
---

For the [[Bethe-lattice spin glass with connectivity three|three-coordinated Bethe-lattice Ising spin glass]] with independent $\pm1$ couplings, under the [[One-step replica symmetry breaking postulates|one-step replica-symmetry-breaking postulates]], iterating the full 1RSB cavity equations with a population of local cavity-field distributions gives a maximum of the zero-temperature free energy at $\mu\simeq0.7$ and predicts the [[Ground state energy density|ground-state energy density]]

$$U\simeq -1.2717.$$

The replica-symmetric approximation gives $U\simeq-1.2777$, and a factorized 1RSB ansatz gives $U\simeq-1.2723$; the source notes that these values are close and expects higher-order replica-symmetry-breaking corrections to the ground-state energy density to be small for this model.

```quote
The energy shifts $\Delta E^{(1)}$ and $\Delta E^{(2)}$ obtained
when adding one site or one link are computed as before,
and they are then averaged over many iterations. This allows to compute,
for any $\mu$,
the zero $T$ free energy $\Phi(\mu)$ using (29), which is
shown in fig. 4. It has a maximum
at a value $\mu\sim.7$, and predicts a GGS energy density $U\simeq-1.2717$.
One should notice that in this problem the quantitative effect of RSB on the
GGS energy density are rather small. The full 1RSB result $U\simeq-1.2717$
differs from the RS result $U\simeq-1.2777$ by $5.10^{-3}$, and the
factorized solution gives a very good approximation $U\simeq-1.2723$,
precise at $5.10^{-4}$. Therefore one can expect that the quantitative effects of
higher order RSB on the GGS energy will be tiny.
```

> [!notation]
> - $U$ — the ground-state energy density of the model, as in [[Ground state energy density]].
> - $\mu$ — the parameter weighting local ground states in the 1RSB cavity distribution.
> - $\Phi$ — the zero-temperature free energy per site as a function of the 1RSB parameter $\mu$.

## Derivation

The source iterates the 1RSB cavity equation (57) by population dynamics on a population of local probability distributions over integer cavity fields, averages the energy shifts for adding a site or a link, and obtains the zero-temperature free energy $\Phi(\mu)$ (Section IV.6.2). Its maximum is at $\mu\simeq0.7$ and gives the quoted value $U\simeq-1.2717$. The calculation uses the 1RSB postulates of Section IV.1 and is not a rigorous proof; the source notes that higher-order RSB is expected in spin glasses and that the closeness of the RS, factorized and 1RSB energies suggests only that its numerical effect on $U$ is small.

## Remarks

- The result is a numerical population-dynamics prediction under the 1RSB hypotheses, not a theorem about the ground state; the source's earlier replica-symmetric value is given as `-23/18` in Section III.2, which agrees with the published RS value $U\simeq-1.2777$ quoted in the passage.
- The model has no learning target or algorithm: the objective is the energy of the spin configuration, whose minimum defines the ground state, and the statement is independent of a target, initialization or algorithm.
