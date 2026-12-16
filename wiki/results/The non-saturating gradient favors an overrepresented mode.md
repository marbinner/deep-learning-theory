---
type: result
summary: With two disjoint equiprobable modes and one overrepresented, the NS-GAN argument says the overrepresented mode's samples can dominate shared generator updates and erode the other mode.
rigor: heuristic
provenance: published
source: "[[eide2020sample]]"
locator: "Section 2.3 and Appendix B"
assumes: ["[[Generative adversarial network (definition)]]", "[[Generative adversarial game (definition)]]", "[[Two disjoint modes with one overrepresented]]"]
uses: ["[[The non-saturating objective reweights generated samples by discriminator odds]]"]
independent-of: [target, initialization, algorithm, regime]
about: ["[[Generative adversarial networks]]", "[[Mode loss during adversarial training]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

Consider a [[Generative adversarial network (definition)|generative adversarial network]] whose data have [[Two disjoint modes with one overrepresented|two disjoint equiprobable modes]], one overrepresented and one underrepresented among the generator's samples. In the argument of [[eide2020sample]], the generator's updates are parameter updates shared by samples from both modes: the minibatch contains more samples from the overrepresented mode, and for a strong discriminator those samples also receive larger weights $1-D_p$, so that the overrepresented mode has greater influence on the shared parameter update. The source argues that this dominance can gradually erode the parameter configuration needed to generate the underrepresented mode, and that the effect becomes stronger as that mode becomes rarer. It gives the same mechanism for a mode with near-zero generated density: there $1-D_p$ is near zero, so generated samples from that mode contribute little to the parameter update.

> [!notation]
> - $\mathbb{O}$ — the overrepresented mode in the source's argument.
> - $\mathbb{U}$ — the underrepresented mode in the source's argument.

```quote
In the general case, $\partial/\partial\theta(D(G(z,\theta)))$ is only locally informative and generated samples give rise to conflicting gradients. Using NS-GAN, $\mathbb{O}$’s dominance threatens to gradually erode the parameter configuration required for $G$ to generate samples from $\mathbb{U}$. As $\mathbb{U}$ becomes increasingly underrepresented, this effect grows more pronounced, making $G$’s distribution of modes unstable.

By the same argument, NS-GAN struggles to discover new modes: $g(x)\approx 0\Rightarrow 1-D_{p}(x)\approx 0$, such that generated samples from new modes have negligible effect on the parameter update.
```

## Remarks

- This is a heuristic argument, not a theorem: the source says the dominance "threatens" to erode the configuration and does not bound a rate, threshold, or parameter class.
- The argument uses two modes of equal data probability. It does not state how a low data probability itself enters the balance, and the source's empirical tests do not isolate a low-probability mode in a controlled shared-parameter model.
- The source's Appendix B gives a longer informal summary of the same mechanism, and Appendix P reports scaling-factor experiments.
