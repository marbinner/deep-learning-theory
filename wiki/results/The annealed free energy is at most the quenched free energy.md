---
type: result
summary: "For any system with a partition function, the annealed free energy, which averages the partition function before the logarithm, is never larger than the quenched free energy."
rigor: proved
kind: theorem
provenance: published
source: "[[zdeborova2016statistical]]"
locator: "Section II.5.1, Eq. (54)"
assumes: []
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
shows: []
quantity: ["[[Quenched free energy]]"]
models: []
architectures: []
review: draft
---

For any system with a positive [[partition function]] $Z$, an inverse temperature $\beta>0$ and a distribution over the disorder, the [[annealed free energy]] is at most the [[quenched free energy]]:

$$\Phi_{\mathrm{a}}\le\Phi_{\mathrm{q}} .$$

The inequality holds at every number of parameters, before any limit is taken, and therefore also for the two limits that define the quantities.

```quote
One should not throw away the annealed computation right away, as we
shall see, it might be a good approximation in some cases. Moreover, it turns out to
be very convenient to prove theorems. Indeed, since the logarithm is a
concave function, the average of the logarithm is always smaller or
equal to the logarithm of the average, so that

$$f_{\textrm{annealed}}\leq f_{\textrm{quenched}}.$$

(54)

This is in fact a crucial property in the demonstrations of many
results in the physics of disordered systems, and in computer science
this is the inequality behind the “first moment method” [227].
```

## Proof

The logarithm is concave, so Jensen's inequality gives

$$\mathbb{E}\left[\log Z\right]\le\log\mathbb{E}\left[Z\right]$$

for a positive random variable $Z$. Dividing by the positive number $\beta p$ and multiplying by $-1$ reverses the inequality:

$$-\frac{1}{\beta p}\,\mathbb{E}\left[\log Z\right]\ge-\frac{1}{\beta p}\log\mathbb{E}\left[Z\right],$$

which is $\Phi_{\mathrm{q}}\ge\Phi_{\mathrm{a}}$ at every $p$. Taking the limit preserves it. This is the argument of the source, which states it in one sentence after Eq. (54).

## Remarks

- The inequality can be strict, and the source gives an example in which the partition function takes the value $\exp(-\beta p)$ with probability $1/p$ and $\exp(-2\beta p)$ with the remaining probability: the quenched density is then $2$ and the annealed one $1$ (Section II.5.1, the example below Eq. (53)).
- The inequality says which way the annealed free energy errs, and no more. It does not say that the two have the same limit, and the source stresses that there is no reason for them to be equal (Section II.5.1).
- The source notes that in computer science the same inequality is the inequality behind the first moment method (Section II.5.1).