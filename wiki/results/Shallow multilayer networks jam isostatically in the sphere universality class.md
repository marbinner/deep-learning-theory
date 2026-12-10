---
type: result
summary: "For shallow multilayer networks learning random associations, whenever jamming is isostatic the sphere universality class is recovered, with the sphere exponents for the force and gap distributions."
rigor: empirical
provenance: published
source: "[[franz2019jamming]]"
locator: "Figures 1 and 2"
assumes: []
unreported: [target, algorithm]
shows: []
uses: []
models: ["[[Committee machine]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let the model be a shallow multilayer network, one hidden layer, learning random associations: a parity machine, a soft committee machine, or a rectified linear unit machine, with $N$ parameters and $P$ random examples at the load $\alpha$, trained to zero loss by minimizing the quadratic loss. **At the tested load $\alpha = 3$, in the parity and rectified linear unit machines, which jam isostatically at every tested load, and in the committee machine above the replica-symmetry-breaking transition at $\alpha_{\mathrm{RS}} \approx 1.75$, jamming is isostatic and the sphere universality class is recovered: at jamming, when the pressure vanishes, the contact number $z$ approaches the isostatic value $z = 1$, and the force and gap distributions follow the power laws $C_{\mathrm{f}} \sim \mathrm{f}^{1+\vartheta_{\mathrm{f}}}$ and $C_{\mathrm{h}} \sim \mathrm{g}^{1-\gamma}$ with the sphere exponents $\vartheta_{\mathrm{f}} \simeq 0.42$ and $\gamma \simeq 0.41$, where $\mathrm{f}$ is a force and $\mathrm{g}$ a gap.** Below the transition the committee machine is hypostatic, as the perceptron is at low load.

```quote
We find that at jamming, when the pressure vanishes, $z$ approaches the isostatic value $z=1$. Furthermore, the inset shows that as in spheres, $z-1\sim p^{1/2}$ close to unjamming [...] In Fig. 2, we have shown the CDF of the force $C_{f}$ and gap $C_{h}$ distributions as defined above for all models under study. We observe that the distributions follow a power-law behavior in the limit $f\rightarrow 0^{+}$ and $h\rightarrow 0^{+}$ that is $C_{f}\sim f^{\theta+1}$ and $C_{h}\sim h^{1-\gamma}$ with $\theta\simeq 0.42$ and $\gamma\simeq 0.41$. Surprisingly, these power-law exponents are shown to be universal for all tested models and coincide (within our numerical precision) with the ones obtained for hard spheres in infinite dimension [27].
```

> [!notation]
> - $N$ — the number of parameters of the network, or of its effective degrees of freedom when the two differ.
> - $P$ — the number of training examples.
> - $\alpha$ — the load: the number of constraints per weight.
> - $z$ — the contact number: the number of unsatisfied constraints per weight, which is isostatic at $z = 1$.
> - $C_{\mathrm{f}}$ — the cumulative distribution of the forces, the negative gaps scaled by their mean, in the unsatisfied phase close to jamming.
> - $C_{\mathrm{h}}$ — the cumulative distribution of the positive gaps at jamming.
> - $\mathrm{f}$ — a force: a negative gap scaled by its mean.
> - $\mathrm{g}$ — a gap: a positive gap.
> - $\vartheta_{\mathrm{f}}$ — the exponent of the power law of the force distribution.
> - $\gamma$ — the exponent of the power law of the gap distribution.
> - $\alpha_{\mathrm{RS}}$ — the load at which the replica-symmetry-breaking transition of the committee machine sits.

## Method

The source produces jammed configurations by a decompression algorithm, as for the jamming of spheres: it initializes the network in a highly under-parametrized unsatisfied regime, minimizes the quadratic loss, and reduces the strength of the fields until the loss reaches zero. It measures the contact number, the positive-gap distribution and the force distribution close to the transition, for several system sizes and loads.

## Remarks

The paper concentrates on the critical replica-symmetry-breaking case, where the committee machine is isostatic; below the transition it is hypostatic, as the perceptron is at low load. The exponents coincide with those of hard spheres in infinite dimension, which the source explains for its own shallow machines by a dimensional reduction mechanism that leads to a scaling regime identical to the one of infinite-dimensional spheres. The soft committee and rectified linear unit machines show a pre-asymptotic regime with a different exponent before the universal one.
