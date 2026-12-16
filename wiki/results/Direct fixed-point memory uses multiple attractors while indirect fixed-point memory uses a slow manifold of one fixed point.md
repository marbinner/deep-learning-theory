---
type: result
summary: Direct fixed-point encoding stores memories at several stable fixed points, while indirect fixed-point encoding keeps them along slow stable manifolds of a single shared fixed point.
rigor: empirical
provenance: published
source: "[[ghazizadeh2021slow]]"
locator: "Sections 0.2 and 0.3, Figures 3 and 4"
assumes: ["[[Recurrent network (definition)]]", "[[Sequential pattern matching task]]", "[[Temporally restricted FORCE training]]"]
architectures: ["[[Recurrent networks]]"]
uses: ["[[Fixed point]]", "[[Linear stability of a fixed point]]"]
review: draft
---

For the trained networks of [[ghazizadeh2021slow]], the two dominant memory mechanisms differ in their attractor landscape and in how the delay trajectory moves through it. In direct fixed-point encoding the network uses several stable [[Fixed point|fixed points]] associated with the memory representations, and the sequential stimuli move the trajectory between them. In indirect fixed-point encoding the landscape has a single fixed point that encodes neither the memory nor the output, and activity nevertheless carries the memory while flowing slowly along stable manifolds of that fixed point whose Jacobian eigenvalues lie near the imaginary axis ([[ghazizadeh2021slow]], Sections 0.2 and 0.3).

```quote
Most notably, the landscapes associated with direct fixed point encoding involve a greater number of fixed point attractors relative to indirect encoding.
[...]
In DFP encoding (Fig. 3c), the sequential stimuli move the trajectory between different fixed points (associated with memory representations), culminating in an output that is itself associated with a different fixed point (i.e., here a total of four fixed points are used in the service of the task). In contrast, the landscape for IFP encoding (Fig. 3c) involves a single fixed point that does not encode memories, nor does it encode the nominal output (though, it is approached asymptotically if networks are forward simulated autonomously after trial cessation).
[...]
Following from the above, IFP encoding appears to use the geometry of the stable manifolds of the single fixed point to maintain memory representations.
[...]
Fig. 4a illustrates the spectrum of the linearized dynamics about the fixed point in the previous IFP example encoding model, where we see many eigenvalues near the imaginary axis, indicating the presence of slow, stable manifolds along which activity flows in a relatively invariant fashion.
```

## Method

The source linearizes the trained dynamics at the origin and at the memory fixed points, and compares the spectra across its four mechanism categories (Figures 3 and 4). It also measures the fraction of neurons in the saturated range of the activation during delay periods: direct fixed-point networks have a much larger saturated fraction, while indirect fixed-point networks stay mostly in the linear range. In the indirect mechanism, neurons with similar peak activation times have stronger reciprocal coupling than in the direct mechanism ([[ghazizadeh2021slow]], Sections 0.2 and 0.3).

## Remarks

- The source measures the number of fixed-point attractors through lower bounds from the Jacobian spectrum at the origin, not by enumerating every fixed point of the high-dimensional flow.
- The single fixed point of the indirect mechanism is approached only asymptotically when the network is simulated autonomously after the trial; during the memory period the trajectory stays on a slow manifold rather than at the fixed point itself.
