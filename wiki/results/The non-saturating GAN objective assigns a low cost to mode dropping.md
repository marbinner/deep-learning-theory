---
type: result
summary: "In the non-saturating GAN objective, the reversed Kullback-Leibler divergence assigns an extremely low cost to mode dropping, and the symmetric Jensen-Shannon term should not alter this behaviour."
rigor: heuristic
provenance: published
source: "[[arjovsky2017towards]]"
locator: "Section 2.2.2, discussion after Theorem 2.5"
assumes: ["[[Generative adversarial network (definition)]]", "[[Generative adversarial game (definition)]]", "[[The data and the generator have densities]]"]
uses: ["[[The non-saturating generator gradient is the reverse KL divergence minus twice the Jensen-Shannon divergence]]", "[[Kullback-Leibler divergence]]", "[[Jensen-Shannon divergence (definition)]]"]
independent-of: [target, initialization, algorithm, regime]
about: ["[[Mode collapse]]", "[[Generative adversarial networks]]", "[[Mode loss during adversarial training]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

With the discriminator at its optimum, the gradient of the [[Generative adversarial game (definition)|non-saturating generator objective]] is the gradient of the reversed Kullback–Leibler divergence minus twice the Jensen–Shannon divergence ([[The non-saturating generator gradient is the reverse KL divergence minus twice the Jensen-Shannon divergence]]). The source reads this identity as an explanation of mode dropping: the divergence that appears is $\operatorname{KL}(\mathcal{G}\Vert\mathcal{D})$, the reversed one, not the forward divergence equivalent to maximum likelihood. It assigns an extremely high cost to generating fake-looking samples and an extremely low cost to mode dropping, and the symmetric Jensen–Shannon term should not alter this behaviour. Thus the non-saturating objective can favour realistic samples while paying little for leaving out parts of the data distribution, which the source says explains the good-looking samples GANs (when stabilized) produce in practice and justifies the common conjecture that GANs suffer from extensive mode dropping.

```quote
This is the inverted KL minus two JSD. First of all, the JSDs are in the opposite
sign, which means they are pushing for the distributions to be different, which
seems like a fault in the update. Second, the KL appearing in the equation is
$KL(\mathbb{P}_{g}\|\mathbb{P}_{r})$, not the one equivalent to maximum likelihood. As
we know, this KL assigns an extremely high cost to generating fake looking samples,
and an extremely low cost on mode dropping; and the JSD is symetrical so it shouldn’t
alter this behaviour. This explains what we see in practice, that GANs (when
stabilized) create good looking samples, and justifies what is commonly conjectured, that
GANs suffer from an extensive amount of mode dropping.
```

## Derivation

The derivation is the identity of [[The non-saturating generator gradient is the reverse KL divergence minus twice the Jensen-Shannon divergence]] at the optimal discriminator. The source interprets the sign and asymmetry of the two divergences: the first term is the reversed Kullback–Leibler divergence, which penalizes placing generator mass where the data has little mass much more than the reverse, and the second is the symmetric Jensen–Shannon divergence, which the source reads as pushing for the distributions to be different and as too symmetric to alter this behaviour. This is a reading of the gradient identity and a conjecture about its consequence in practice; the source does not prove that a trained generator or its gradient flow leaves out modes.

## Remarks

- The source's phrase is "mode dropping", which the source defines as large regions where the data density is high but the generator's is small or zero (Section 1); this matches the absence of modes in [[Mode collapse (definition)]], though the identification is the wiki's: the papers use different formalizations and the source does not state that definition in its notation.
- On [[Mode loss during adversarial training]]: the source shows that for the non-saturating objective with the discriminator at its optimum, the generator's gradient is the gradient of the reversed Kullback–Leibler divergence $\operatorname{KL}(\mathcal{G}\Vert\mathcal{D})$ minus twice the Jensen–Shannon divergence, and reads the reversed divergence as assigning an extremely low cost to leaving out parts of the data: the note reads this as an objective-level reason the generator's update can pay little for dropping a mode, one of the parts the open problem's setting names, although the source says nothing about shared generator parameters or a discriminator's signal along the run.
- The identity and the heuristic are about the non-saturating objective $-\log D(g(z))$ with the discriminator fixed at the optimum. They do not say that the original saturating objective has the same property, nor do they quantify how much mode dropping an actual training run exhibits.
- The source's next result (Theorem 2.6) shows that when the supports satisfy the conditions of its Theorems 2.1 or 2.2 and the discriminator's error is white noise, an assumption the paper itself calls too strong, each coordinate of the gradient of this objective is a centered Cauchy distribution with infinite expectation and variance, so the same objective also suffers from instability; the mode-dropping heuristic and the instability are separate claims.
